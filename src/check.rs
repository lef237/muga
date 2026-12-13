//! Name resolution and type checking. The result is the typed IR.
//!
//! A local's type is inferred from the whole function body (D-30). An
//! expression is checked in source order. When its meaning depends on a type
//! that is not known yet, as in `x.name` where `x` comes out of a list that
//! is still empty, the check waits in `pending` and is settled once the rest
//! of the body has determined the type.

use std::collections::HashMap;
use std::rc::Rc;

use crate::ast;
use crate::builtins;
use crate::diagnostic::{Code, Diagnostic};
use crate::ir::{self, BinaryOp, ExprKind as K, Method, UnaryOp};
use crate::source::{Source, Span};
use crate::types::{Cap, Type, Unifier};

/// How deeply expressions may nest. The parser allows long chains, so this
/// is checked again here.
const MAX_DEPTH: usize = 500;

/// Checks a module. Returns the program when the module has no errors.
pub fn check(
    module: &ast::Module,
    source: &Source,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<ir::Program> {
    let reported_before = diagnostics.len();
    let mut checker = Checker {
        source,
        diagnostics,
        records: Vec::new(),
        record_ids: HashMap::new(),
        enums: Vec::new(),
        enum_ids: HashMap::new(),
        variants: HashMap::new(),
        functions: Vec::new(),
        globals: HashMap::new(),
        unifier: Unifier::default(),
        vars: Vec::new(),
        first_var: 0,
        pending: Vec::new(),
        field_sites: Vec::new(),
        method_sites: Vec::new(),
        contexts: Vec::new(),
        in_test: false,
        depth: 0,
        too_deep_reported: false,
    };
    for name in builtins::FUNCTIONS {
        checker
            .globals
            .insert(name.to_string(), Global::Builtin(name));
    }
    for name in builtins::STANDARD_MODULES {
        checker
            .globals
            .insert(name.to_string(), Global::Module(name));
    }
    checker.declare_enums(module);
    checker.declare_records(module);
    checker.declare_functions(module);
    let main = checker.main(module);

    let mut functions = Vec::new();
    let declarations = module.items.iter().filter_map(|item| match item {
        ast::Item::Fn(function) => Some(function),
        ast::Item::Record(_) | ast::Item::Enum(_) | ast::Item::Test(_) => None,
    });
    for (id, function) in declarations.enumerate() {
        functions.push(checker.function(function, id));
    }
    // The body of a test is a function after those of the file. Nothing
    // names it, so no call reaches it.
    let mut tests: Vec<ir::Test> = Vec::new();
    for item in &module.items {
        let ast::Item::Test(test) = item else {
            continue;
        };
        if let Some(earlier) = tests.iter().find(|earlier| earlier.name == test.name.name) {
            let line = checker.line_of(earlier.span);
            checker.report(
                Diagnostic::new(
                    Code::Duplicate,
                    test.name.span,
                    format!(
                        "the test \"{}\" is already declared on line {line}",
                        test.name.name
                    ),
                )
                .with_fix("give each test of a file its own name, which says what it checks"),
            );
        }
        tests.push(ir::Test {
            name: test.name.name.clone(),
            span: test.name.span,
            function: functions.len(),
        });
        functions.push(checker.test(test));
    }

    if checker.diagnostics.len() > reported_before {
        return None;
    }
    let field_sites: Option<Vec<usize>> = checker.field_sites.iter().copied().collect();
    let method_sites: Option<Vec<Method>> = checker.method_sites.iter().copied().collect();
    let (Some(field_sites), Some(method_sites)) = (field_sites, method_sites) else {
        // Every member that stays unresolved has a diagnostic, so this is a
        // defect in the checker. Say so instead of running the program.
        checker.error(
            Code::UndeterminedType,
            Span::new(0, 0),
            "muga could not work out a field or a method in this file; please report this",
        );
        return None;
    };
    let records = checker
        .records
        .iter()
        .map(|record| record.fields.iter().map(|(name, _)| name.clone()).collect())
        .collect();
    Some(ir::Program {
        functions,
        records,
        field_sites,
        method_sites,
        main,
        tests,
    })
}

struct RecordInfo {
    name: String,
    span: Span,
    fields: Vec<(String, Type)>,
}

struct EnumInfo {
    name: String,
    span: Span,
    /// The names of the variants, in the order of the declaration.
    variants: Vec<String>,
}

/// What the subject of a `match` is, which decides the variants that its
/// arms name.
enum Family {
    /// An `Option` of this type.
    Option(Type),
    /// A `Result` of this type.
    Result(Type),
    /// An enum that the program declares.
    Enum(usize),
    /// The subject has a mistake that is reported.
    Unknown,
}

/// What the arms of one `match` have named so far.
struct Coverage {
    /// The variants of the subject, and whether an arm names each.
    variants: Vec<(String, bool)>,
    /// Whether an arm for `_` came.
    any: bool,
}

struct FunctionInfo {
    span: Span,
    params: Vec<Type>,
    ret: Type,
}

/// What a lowercase name means outside every function (D-32).
#[derive(Clone, Copy)]
enum Global {
    Function(usize),
    Builtin(&'static str),
    Module(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LocalKind {
    Let,
    LetMut,
    Param,
    LoopVar,
    LambdaParam,
    /// The name that a pattern gives the value of a variant.
    Pattern,
    /// A value that an anonymous function copied from the function around
    /// it.
    Capture,
}

struct Local {
    name: String,
    ty: Type,
    span: Span,
    kind: LocalKind,
    used: bool,
    reassigned: bool,
}

/// The state of one function body. An anonymous function has its own.
struct Context {
    /// Every local of the body. The index is the slot.
    locals: Vec<Local>,
    /// The slots that are visible, grouped by block.
    scopes: Vec<Vec<usize>>,
    /// The return type. `None` inside an anonymous function, where `?` and
    /// `return` are errors (D-34).
    ret: Option<Type>,
    captures: Vec<ir::Capture>,
    /// How many loops of this body are around the code being checked.
    /// `break` and `continue` act on the innermost one (D-45).
    loops: usize,
}

/// Where a type variable came from, for the message when nothing determines
/// it.
#[derive(Clone, PartialEq)]
enum Origin {
    EmptyList,
    EmptyMap,
    NoneValue,
    ErrValue,
    LambdaParam(String),
    /// A type that depends on another undetermined type.
    Inferred,
    /// The type that an expression without a value stands for.
    NoValue,
}

struct VarInfo {
    span: Span,
    origin: Origin,
}

/// A check that waits for a type.
enum Pending {
    Field {
        recv: Type,
        name: ast::Ident,
        result: Type,
        site: usize,
    },
    Method {
        recv: Type,
        name: ast::Ident,
        args: Vec<(Type, Span)>,
        result: Type,
        site: usize,
        span: Span,
    },
    Loop {
        values: Type,
        element: Type,
        span: Span,
    },
    Compare {
        ty: Type,
        op: BinaryOp,
        span: Span,
    },
    Interpolate {
        ty: Type,
        span: Span,
    },
    Discard {
        ty: Type,
        span: Span,
        update: Option<Update>,
    },
    MapKey {
        ty: Type,
        span: Span,
    },
    Json {
        ty: Type,
        span: Span,
    },
    /// `assert_eq(actual, expected)`. `of_eq` is set for `assert(a == b)`,
    /// which is answered as the `assert_eq` that it stands for: it holds
    /// the condition and the right side.
    AssertEq {
        ty: Type,
        span: Span,
        actual: Span,
        of_eq: Option<(Span, Span)>,
    },
    /// The argument of `fake.printed`.
    Printed {
        ty: Type,
        span: Span,
    },
}

/// A fix for a discarded value that says more than the general one.
///
/// - A discarded `v.push(x)`: the fix `v = v.push(x)` applies when the call
///   returns the type of `v`, which is `variable_type`.
/// - A discarded `commands.run(...)`: the fix names a use for the output. It
///   applies to every type, so `variable_type` is `None`.
struct Update {
    variable_type: Option<Type>,
    fix: String,
}

struct Checker<'a> {
    source: &'a Source,
    diagnostics: &'a mut Vec<Diagnostic>,
    records: Vec<RecordInfo>,
    record_ids: HashMap<String, usize>,
    enums: Vec<EnumInfo>,
    enum_ids: HashMap<String, usize>,
    /// The enum and the position of each variant that the program declares.
    /// A variant name means one thing in a file (D-29).
    variants: HashMap<String, (usize, usize)>,
    functions: Vec<FunctionInfo>,
    globals: HashMap<String, Global>,
    unifier: Unifier,
    /// One entry for each type variable of the unifier.
    vars: Vec<VarInfo>,
    /// The first type variable of the function being checked.
    first_var: usize,
    pending: Vec<Pending>,
    field_sites: Vec<Option<usize>>,
    method_sites: Vec<Option<Method>>,
    contexts: Vec<Context>,
    /// Whether the code being checked stands inside a `test` block, also
    /// inside an anonymous function of one. `assert`, `assert_eq`, and the
    /// module `fake` are allowed only there (section 11).
    in_test: bool,
    depth: usize,
    too_deep_reported: bool,
}

impl Checker<'_> {
    // ----- helpers -----

    fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    fn error(&mut self, code: Code, span: Span, message: impl Into<String>) {
        self.report(Diagnostic::new(code, span, message));
    }

    fn fresh(&mut self, span: Span, origin: Origin) -> Type {
        self.vars.push(VarInfo { span, origin });
        self.unifier.fresh()
    }

    fn resolve(&self, ty: &Type) -> Type {
        self.unifier.resolve(ty)
    }

    fn line_of(&self, span: Span) -> usize {
        self.source.position(span.start).0
    }

    /// The source text of a span, or `...` when it is too long to quote in
    /// a fix.
    fn snippet(&self, span: Span) -> String {
        let text = self.source.slice(span);
        if text.contains('\n') || text.chars().count() > 60 {
            "...".to_string()
        } else {
            text.to_string()
        }
    }

    /// How a message names a type.
    fn show(&self, ty: &Type) -> String {
        match self.resolve(ty) {
            Type::Int => "Int".to_string(),
            Type::Bool => "Bool".to_string(),
            Type::String => "String".to_string(),
            Type::Unit => "Unit".to_string(),
            Type::Error => "Error".to_string(),
            Type::Json => "Json".to_string(),
            Type::List(element) => format!("List[{}]", self.show(&element)),
            Type::Map(key, value) => format!("Map[{}, {}]", self.show(&key), self.show(&value)),
            Type::Option(value) => format!("Option[{}]", self.show(&value)),
            Type::Result(value) => format!("Result[{}]", self.show(&value)),
            Type::Entry(key, value) => {
                format!("Entry[{}, {}]", self.show(&key), self.show(&value))
            }
            Type::Record(id) => self.records[id].name.clone(),
            Type::Enum(id) => self.enums[id].name.clone(),
            Type::Fn(params, ret) => {
                let params: Vec<String> = params.iter().map(|param| self.show(param)).collect();
                format!("fn({}): {}", params.join(", "), self.show(&ret))
            }
            Type::Cap(cap) => cap.name().to_string(),
            Type::Var(_) | Type::Never | Type::Unknown => "_".to_string(),
        }
    }

    fn context(&mut self) -> &mut Context {
        // A function body is only checked while its context is on the
        // stack, so the fallback never runs. It keeps this free of panics.
        if self.contexts.is_empty() {
            self.contexts.push(Context::new(None));
        }
        let last = self.contexts.len() - 1;
        &mut self.contexts[last]
    }

    // ----- declarations -----

    fn declare_enums(&mut self, module: &ast::Module) {
        let declarations: Vec<&ast::EnumDecl> = module
            .items
            .iter()
            .filter_map(|item| match item {
                ast::Item::Enum(declaration) => Some(declaration),
                ast::Item::Fn(_) | ast::Item::Record(_) | ast::Item::Test(_) => None,
            })
            .collect();
        for declaration in &declarations {
            let name = &declaration.name;
            let id = self.enums.len();
            if is_builtin_type_name(&name.name) {
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "`{}` is a built-in name, and an enum cannot take it",
                        name.name
                    ),
                );
            } else if let Some(&earlier) = self.enum_ids.get(&name.name) {
                let line = self.line_of(self.enums[earlier].span);
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "the enum `{}` is already declared on line {line}",
                        name.name
                    ),
                );
            } else {
                self.enum_ids.insert(name.name.clone(), id);
            }
            let mut variants: Vec<String> = Vec::new();
            for variant in &declaration.variants {
                let taken = if is_builtin_type_name(&variant.name) {
                    Some(format!(
                        "`{}` is a built-in name, and a variant cannot take it",
                        variant.name
                    ))
                } else if variants.contains(&variant.name) {
                    Some(format!(
                        "the enum `{}` already has a variant `{}`",
                        name.name, variant.name
                    ))
                } else {
                    // A variant is written without the name of its enum, so
                    // its name means one thing in a file (D-29).
                    self.variants.get(&variant.name).map(|&(owner, _)| {
                        format!(
                            "`{}` is already a variant of the enum `{}`, and the name of a variant means one thing in a file",
                            variant.name, self.enums[owner].name
                        )
                    })
                };
                if let Some(message) = taken {
                    self.error(Code::Duplicate, variant.span, message);
                    continue;
                }
                self.variants
                    .insert(variant.name.clone(), (id, variants.len()));
                variants.push(variant.name.clone());
            }
            // A duplicate still gets an entry, so that indexes line up with
            // the declarations.
            self.enums.push(EnumInfo {
                name: name.name.clone(),
                span: name.span,
                variants,
            });
        }
        // A type and a variant with one name would be told apart only by
        // what follows the name.
        for declaration in &declarations {
            for variant in &declaration.variants {
                if self.enum_ids.contains_key(&variant.name) {
                    self.error(
                        Code::Duplicate,
                        variant.span,
                        format!(
                            "`{}` is the name of an enum, and a variant cannot take it",
                            variant.name
                        ),
                    );
                }
            }
        }
    }

    fn declare_records(&mut self, module: &ast::Module) {
        let declarations: Vec<&ast::RecordDecl> = module
            .items
            .iter()
            .filter_map(|item| match item {
                ast::Item::Record(record) => Some(record),
                ast::Item::Fn(_) | ast::Item::Enum(_) | ast::Item::Test(_) => None,
            })
            .collect();
        for record in &declarations {
            let name = &record.name;
            if is_builtin_type_name(&name.name) {
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "`{}` is a built-in name, and a record cannot take it",
                        name.name
                    ),
                );
            } else if let Some(&earlier) = self.enum_ids.get(&name.name) {
                let line = self.line_of(self.enums[earlier].span);
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!("`{}` is also declared as an enum on line {line}", name.name),
                );
            } else if let Some(&(owner, _)) = self.variants.get(&name.name) {
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "`{}` is a variant of the enum `{}`, and a record cannot take its name",
                        name.name, self.enums[owner].name
                    ),
                );
            } else if let Some(&earlier) = self.record_ids.get(&name.name) {
                let line = self.line_of(self.records[earlier].span);
                self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "the record `{}` is already declared on line {line}",
                        name.name
                    ),
                );
            } else {
                self.record_ids
                    .insert(name.name.clone(), self.records.len());
            }
            // A duplicate still gets an entry, so that indexes line up with
            // the declarations.
            self.records.push(RecordInfo {
                name: name.name.clone(),
                span: name.span,
                fields: Vec::new(),
            });
        }
        for (id, record) in declarations.iter().enumerate() {
            let mut fields: Vec<(String, Type)> = Vec::new();
            for field in &record.fields {
                if fields.iter().any(|(name, _)| name == &field.name.name) {
                    self.error(
                        Code::Duplicate,
                        field.name.span,
                        format!(
                            "the record `{}` already has a field `{}`",
                            record.name.name, field.name.name
                        ),
                    );
                    continue;
                }
                let ty = self.type_expr(&field.ty);
                self.check_field_holds_no_capability(record, field, &ty);
                fields.push((field.name.name.clone(), ty));
            }
            self.records[id].fields = fields;
        }
        for (id, record) in declarations.iter().enumerate() {
            for (field, (_, ty)) in record.fields.iter().zip(self.records[id].fields.clone()) {
                if self.type_reaches(&ty, id, &mut vec![false; self.records.len()]) {
                    self.error(
                        Code::RecursiveRecord,
                        field.name.span,
                        format!(
                            "the record `{}` contains itself through the field `{}`, which this version of muga does not support yet",
                            record.name.name, field.name.name
                        ),
                    );
                }
            }
        }
    }

    /// Reports a field whose type names a capability (D-72). A function
    /// that takes the record would be able to use the capability, and its
    /// signature would name the record only (promise 2).
    ///
    /// The field keeps its type, so that a use of it is not reported as a
    /// second mistake.
    fn check_field_holds_no_capability(
        &mut self,
        record: &ast::RecordDecl,
        field: &ast::Param,
        ty: &Type,
    ) {
        let Some(cap) = capability_in(ty) else {
            return;
        };
        let shown = self.show(ty);
        let reason = if *ty == Type::Cap(cap) {
            "which is a capability".to_string()
        } else {
            format!("which holds the capability `{}`", cap.name())
        };
        // The marker stands under the name of the capability.
        let span = capability_named_in(&field.ty).map_or(field.ty.span, |named| named.span);
        self.report(
            Diagnostic::new(
                Code::CapabilityInRecord,
                span,
                format!(
                    "the field `{}` of the record `{}` has the type `{shown}`, {reason}, and a record field cannot hold a capability",
                    field.name.name, record.name.name
                ),
            )
            .with_fix(format!(
                "a capability is passed as a parameter: remove the field, and give each function that uses it a parameter `{}: {shown}`",
                field.name.name
            )),
        );
    }

    /// Whether a value of type `ty` can hold a value of the record `target`.
    fn type_reaches(&self, ty: &Type, target: usize, seen: &mut Vec<bool>) -> bool {
        match ty {
            Type::Record(id) if *id == target => true,
            Type::Record(id) => {
                if std::mem::replace(&mut seen[*id], true) {
                    return false;
                }
                let fields = &self.records[*id].fields;
                fields
                    .iter()
                    .any(|(_, field)| self.type_reaches(field, target, seen))
            }
            Type::List(a) | Type::Option(a) | Type::Result(a) => self.type_reaches(a, target, seen),
            Type::Map(a, b) | Type::Entry(a, b) => {
                self.type_reaches(a, target, seen) || self.type_reaches(b, target, seen)
            }
            Type::Fn(params, ret) => {
                params
                    .iter()
                    .any(|param| self.type_reaches(param, target, seen))
                    || self.type_reaches(ret, target, seen)
            }
            _ => false,
        }
    }

    fn declare_functions(&mut self, module: &ast::Module) {
        for item in &module.items {
            let ast::Item::Fn(function) = item else {
                continue;
            };
            let name = &function.name;
            match self.globals.get(&name.name).copied() {
                Some(Global::Function(earlier)) => {
                    let line = self.line_of(self.functions[earlier].span);
                    self.error(
                        Code::Duplicate,
                        name.span,
                        format!(
                            "the function `{}` is already declared on line {line}",
                            name.name
                        ),
                    );
                }
                Some(Global::Builtin(_)) => self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "`{}` is a built-in function, and a function cannot take its name",
                        name.name
                    ),
                ),
                Some(Global::Module(_)) => self.error(
                    Code::Duplicate,
                    name.span,
                    format!(
                        "`{}` is a standard module, and a function cannot take its name",
                        name.name
                    ),
                ),
                None => {
                    self.globals
                        .insert(name.name.clone(), Global::Function(self.functions.len()));
                }
            }
            let params = function
                .params
                .iter()
                .map(|param| self.type_expr(&param.ty))
                .collect();
            let ret = self.type_expr(&function.ret);
            self.functions.push(FunctionInfo {
                span: name.span,
                params,
                ret,
            });
        }
    }

    /// Checks the signature of `main` (D-35, D-36).
    fn main(&mut self, module: &ast::Module) -> Option<ir::Main> {
        let Some(Global::Function(id)) = self.globals.get("main").copied() else {
            return None;
        };
        let span = self.functions[id].span;
        // Functions are numbered in the order of their declarations.
        let mut declarations = module.items.iter().filter_map(|item| match item {
            ast::Item::Fn(function) => Some(function),
            ast::Item::Record(_) | ast::Item::Enum(_) | ast::Item::Test(_) => None,
        });
        let names: Vec<&str> = match declarations.nth(id) {
            Some(function) => function
                .params
                .iter()
                .map(|param| param.name.name.as_str())
                .collect(),
            None => Vec::new(),
        };
        let mut params: Vec<ir::MainParam> = Vec::new();
        for (index, ty) in self.functions[id].params.clone().iter().enumerate() {
            match ty {
                Type::Cap(cap) if params.iter().any(|param| param.cap == *cap) => self.error(
                    Code::MainSignature,
                    span,
                    format!("`main` takes `{}` more than once", cap.name()),
                ),
                Type::Cap(cap) => params.push(ir::MainParam {
                    name: names.get(index).copied().unwrap_or_default().to_string(),
                    cap: *cap,
                }),
                Type::Unknown => {}
                other => {
                    let shown = self.show(other);
                    self.report(
                        Diagnostic::new(
                            Code::MainSignature,
                            span,
                            format!(
                                "parameter {} of `main` has the type `{shown}`, which is not a capability",
                                index + 1
                            ),
                        )
                        .with_fix("`main` takes capabilities only, such as `args: Args` and `out: Stdout`; read the program's arguments from `args.list()`"),
                    );
                }
            }
        }
        let ret = self.functions[id].ret.clone();
        if !matches!(&ret, Type::Result(ok) if **ok == Type::Unit) && ret != Type::Unknown {
            let shown = self.show(&ret);
            self.report(
                Diagnostic::new(
                    Code::MainSignature,
                    span,
                    format!("`main` returns `{shown}`, but it always returns `Result[Unit]`"),
                )
                .with_fix("write `): Result[Unit]`, and end `main` with `Ok(unit)`"),
            );
        }
        Some(ir::Main {
            function: id,
            params,
        })
    }

    /// The type that a type expression names.
    fn type_expr(&mut self, expr: &ast::TypeExpr) -> Type {
        let name = expr.name.name.as_str();
        let args: Vec<Type> = expr.args.iter().map(|arg| self.type_expr(arg)).collect();
        let arity = match name {
            "Int" | "Bool" | "String" | "Unit" | "Error" | "Json" => 0,
            "List" | "Option" | "Result" => 1,
            "Map" => 2,
            _ => {
                if let Some(cap) = Cap::ALL.into_iter().find(|cap| cap.name() == name) {
                    return self.type_without_args(expr, Type::Cap(cap));
                }
                if let Some(&id) = self.record_ids.get(name) {
                    return self.type_without_args(expr, Type::Record(id));
                }
                if let Some(&id) = self.enum_ids.get(name) {
                    return self.type_without_args(expr, Type::Enum(id));
                }
                self.unknown_type(expr);
                return Type::Unknown;
            }
        };
        if args.len() != arity {
            let diagnostic = if name == "Result" && args.len() == 2 {
                Diagnostic::new(
                    Code::UnknownType,
                    expr.span,
                    "`Result` takes one type: a failure is always an `Error`",
                )
                .with_fix(format!(
                    "write `Result[{}]`",
                    self.snippet(expr.args[0].span)
                ))
            } else {
                let expected = match arity {
                    0 => "no type arguments".to_string(),
                    1 => "one type argument".to_string(),
                    n => format!("{n} type arguments"),
                };
                Diagnostic::new(
                    Code::UnknownType,
                    expr.span,
                    format!("`{name}` takes {expected}, found {}", args.len()),
                )
            };
            self.report(diagnostic);
            return Type::Unknown;
        }
        let mut args = args.into_iter();
        let mut next = || args.next().unwrap_or(Type::Unknown);
        match name {
            "Int" => Type::Int,
            "Bool" => Type::Bool,
            "String" => Type::String,
            "Unit" => Type::Unit,
            "Error" => Type::Error,
            "Json" => Type::Json,
            "List" => Type::list(next()),
            "Option" => Type::option(next()),
            "Result" => Type::result(next()),
            _ => {
                let key = next();
                if !self.map_key_is_valid(&key, expr.args[0].span) {
                    return Type::Unknown;
                }
                Type::map(key, next())
            }
        }
    }

    fn type_without_args(&mut self, expr: &ast::TypeExpr, ty: Type) -> Type {
        if expr.args.is_empty() {
            return ty;
        }
        self.error(
            Code::UnknownType,
            expr.span,
            format!("`{}` takes no type arguments", expr.name.name),
        );
        Type::Unknown
    }

    fn unknown_type(&mut self, expr: &ast::TypeExpr) {
        let name = expr.name.name.as_str();
        if builtins::TYPES_NOT_SUPPORTED_YET.contains(&name) {
            self.error(
                Code::NotSupportedYet,
                expr.name.span,
                format!("this version of muga does not support `{name}` yet"),
            );
            return;
        }
        let known = match name {
            "Vec" | "Array" | "ArrayList" | "Slice" => Some("List"),
            "HashMap" | "BTreeMap" | "Dict" | "Dictionary" | "Object" => Some("Map"),
            "Str" | "Text" | "Char" => Some("String"),
            "Integer" | "Number" | "I64" | "I32" | "Long" => Some("Int"),
            "Boolean" => Some("Bool"),
            "Void" | "Nil" | "Null" | "None" => Some("Unit"),
            "Maybe" | "Optional" => Some("Option"),
            _ => None,
        };
        let diagnostic = Diagnostic::new(
            Code::UnknownType,
            expr.name.span,
            format!("`{name}` is not a type"),
        );
        self.report(match known {
            Some(known) => diagnostic.with_fix(format!("write `{known}`")),
            None => diagnostic,
        });
    }

    // ----- functions -----

    fn function(&mut self, function: &ast::FnDecl, id: usize) -> ir::Function {
        let params = self.functions[id].params.clone();
        let ret = self.functions[id].ret.clone();
        self.first_var = self.unifier.count();
        self.pending.clear();
        self.contexts.clear();
        self.depth = 0;
        self.contexts.push(Context::new(Some(ret.clone())));
        for (param, ty) in function.params.iter().zip(params) {
            self.declare(&param.name, ty, LocalKind::Param);
        }
        let (body, ty) = self.block(&function.body, Some(&ret));
        self.function_value(&function.body, &ty, &ret);
        self.settle_pending();
        self.report_undetermined();
        let context = self.contexts.pop().unwrap_or_else(|| Context::new(None));
        self.report_unused(&context);
        ir::Function {
            name: function.name.name.clone(),
            slots: context.locals.len(),
            body,
        }
    }

    /// Checks a `test` block (section 11). Its body becomes a function that
    /// takes nothing and gives `Ok(unit)` when the body reaches its end, so
    /// `?` passes a failure out of the test.
    fn test(&mut self, test: &ast::TestDecl) -> ir::Function {
        self.first_var = self.unifier.count();
        self.pending.clear();
        self.contexts.clear();
        self.depth = 0;
        self.in_test = true;
        self.contexts
            .push(Context::new(Some(Type::result(Type::Unit))));
        let (mut body, ty) = self.block(&test.body, None);
        if let Some(ast::Stmt::Expr(tail)) = test.body.stmts.last() {
            let ok_unit = matches!(
                &tail.kind,
                ast::ExprKind::Variant { name, args: Some(args) }
                    if name.name == "Ok" && matches!(args.as_slice(), [value] if matches!(value.kind, ast::ExprKind::Unit))
            );
            if ok_unit {
                self.report(
                    Diagnostic::new(Code::TestForm, tail.span, "a test gives no value").with_fix(
                        "remove the `Ok(unit)`: a test passes when it reaches the end of its block",
                    ),
                );
            } else {
                self.discard(&ty, tail);
            }
        }
        self.settle_pending();
        self.report_undetermined();
        let context = self.contexts.pop().unwrap_or_else(|| Context::new(None));
        self.report_unused(&context);
        self.in_test = false;
        if let Some(tail) = body.tail.take() {
            body.stmts.push(ir::Stmt::Expr(*tail));
        }
        let close = Span::new(test.body.span.end.saturating_sub(1), test.body.span.end);
        let unit = ir::Expr {
            kind: K::Unit,
            span: close,
        };
        body.tail = Some(Box::new(ir::Expr {
            kind: K::Ok(Box::new(unit)),
            span: close,
        }));
        ir::Function {
            name: format!("test \"{}\"", test.name.name),
            slots: context.locals.len(),
            body,
        }
    }

    /// Checks that the value of a function body is the return type.
    fn function_value(&mut self, body: &ast::Block, ty: &Type, ret: &Type) {
        let returns_unit_result =
            matches!(self.unifier.zonk(ret), Type::Result(ok) if *ok == Type::Unit);
        let tail = match body.stmts.last() {
            Some(ast::Stmt::Expr(tail)) => Some(tail),
            _ => None,
        };
        // A body that ends with a `Unit` value, where `Ok(unit)` belongs,
        // gets the same answer as a body that ends without a value.
        let ends_without_value = tail.is_none() || self.resolve(ty) == Type::Unit;
        if let Some(tail) = tail
            && !(ends_without_value && returns_unit_result)
        {
            self.require(ty, ret, tail.span);
            return;
        }
        if self.resolve(ty) == Type::Never || self.unifier.unify(ty, ret) {
            return;
        }
        let close = Span::new(body.span.end.saturating_sub(1), body.span.end);
        let shown = self.show(ret);
        let diagnostic = Diagnostic::new(
            Code::TypeMismatch,
            close,
            format!(
                "the function returns `{shown}`, but its body ends without a value of that type"
            ),
        );
        self.report(if returns_unit_result {
            diagnostic.with_fix("add `Ok(unit)` as the last line of the function")
        } else {
            diagnostic.with_fix(format!("end the function with a value of type `{shown}`"))
        });
    }

    fn report_unused(&mut self, context: &Context) {
        for local in &context.locals {
            let name = &local.name;
            let diagnostic = match local.kind {
                LocalKind::Let | LocalKind::LetMut if !local.used => Diagnostic::new(
                    Code::UnusedBinding,
                    local.span,
                    format!("`{name}` is never used"),
                )
                .with_fix("remove it, or use its value"),
                LocalKind::LetMut if !local.reassigned => Diagnostic::new(
                    Code::NeverReassigned,
                    local.span,
                    format!("`{name}` is declared with `let mut`, but it is never reassigned"),
                )
                .with_fix(format!("declare it with `let {name} = ...`")),
                LocalKind::Param if !local.used => Diagnostic::new(
                    Code::UnusedBinding,
                    local.span,
                    format!("the parameter `{name}` is never used"),
                )
                .with_fix("remove the parameter"),
                LocalKind::Pattern if !local.used => Diagnostic::new(
                    Code::UnusedBinding,
                    local.span,
                    format!("`{name}` is never used"),
                )
                .with_fix(format!(
                    "write `_` in place of `{name}` when the arm does not need the value"
                )),
                _ => continue,
            };
            self.diagnostics.push(diagnostic);
        }
    }

    /// Reports each type that the function body never determined (D-30).
    fn report_undetermined(&mut self) {
        // One report for each group of variables that were unified with each
        // other, at the variable with the most telling origin.
        let mut groups: Vec<(usize, usize)> = Vec::new();
        for var in self.first_var..self.unifier.count() {
            let Type::Var(root) = self.resolve(&Type::Var(var)) else {
                continue;
            };
            match groups.iter_mut().find(|(group, _)| *group == root) {
                Some((_, best)) => {
                    if self.vars[*best].origin == Origin::Inferred
                        || self.vars[var].origin == Origin::NoValue
                    {
                        *best = var;
                    }
                }
                None => groups.push((root, var)),
            }
        }
        let any_direct = groups
            .iter()
            .any(|(_, var)| self.vars[*var].origin != Origin::Inferred);
        let mut reported: Vec<Span> = Vec::new();
        for (_, var) in groups {
            let VarInfo { span, origin } = &self.vars[var];
            if any_direct && *origin == Origin::Inferred {
                continue;
            }
            if reported.contains(span) {
                continue;
            }
            reported.push(*span);
            let message = match origin {
                Origin::EmptyList => {
                    "the element type of this list is never determined".to_string()
                }
                Origin::EmptyMap => {
                    "the key and value types of this map are never determined".to_string()
                }
                Origin::NoneValue => {
                    "the type of the value that this `None` stands for is never determined"
                        .to_string()
                }
                Origin::ErrValue => {
                    "the type of the value that this `Err` stands for is never determined"
                        .to_string()
                }
                Origin::LambdaParam(name) => {
                    format!("the type of the parameter `{name}` is never determined")
                }
                Origin::Inferred => "the type of this expression is never determined".to_string(),
                Origin::NoValue => {
                    "this expression leaves the function or the loop, so it gives no value to use here"
                        .to_string()
                }
            };
            let fix = match origin {
                Origin::NoValue => {
                    "write the `return`, `break`, or `continue` on a line of its own, or as the end of an `if` branch"
                }
                _ => {
                    "the function must use the value in a way that fixes its type, such as adding an element or passing it on"
                }
            };
            let diagnostic = Diagnostic::new(Code::UndeterminedType, *span, message).with_fix(fix);
            self.diagnostics.push(diagnostic);
        }
    }

    // ----- names -----

    /// The slot of a visible local. Inside an anonymous function, a local
    /// of the function around it is captured on first use.
    fn find(&mut self, name: &str) -> Option<usize> {
        let innermost = self.contexts.len().checked_sub(1)?;
        self.find_in(innermost, name)
    }

    fn find_in(&mut self, index: usize, name: &str) -> Option<usize> {
        let context = &self.contexts[index];
        let mut visible = context.scopes.iter().flatten().rev();
        if let Some(&slot) = visible.find(|&&slot| context.locals[slot].name == name) {
            return Some(slot);
        }
        // Only an anonymous function sees the locals of another body.
        if context.ret.is_some() || index == 0 {
            return None;
        }
        let outer = self.find_in(index - 1, name)?;
        let outer_local = &mut self.contexts[index - 1].locals[outer];
        outer_local.used = true;
        let (ty, span) = (outer_local.ty.clone(), outer_local.span);
        let context = &mut self.contexts[index];
        let inner = context.locals.len();
        context.locals.push(Local {
            name: name.to_string(),
            ty,
            span,
            kind: LocalKind::Capture,
            used: true,
            reassigned: false,
        });
        context.captures.push(ir::Capture { outer, inner });
        match context.scopes.first_mut() {
            Some(outermost) => outermost.push(inner),
            None => context.scopes.push(vec![inner]),
        }
        Some(inner)
    }

    /// Reads a local: its slot and its type.
    fn read(&mut self, name: &str) -> Option<(usize, Type)> {
        let slot = self.find(name)?;
        let local = &mut self.context().locals[slot];
        local.used = true;
        Some((slot, local.ty.clone()))
    }

    /// Declares a local in the innermost block. A name means one thing
    /// within its scope, so a visible name cannot be declared again (D-17,
    /// D-32).
    fn declare(&mut self, name: &ast::Ident, ty: Type, kind: LocalKind) -> usize {
        let reported_before = self.diagnostics.len();
        if let Some(earlier) = self.find(&name.name) {
            let earlier_span = self.context().locals[earlier].span;
            let line = self.line_of(earlier_span);
            self.report(
                Diagnostic::new(
                    Code::AlreadyDeclared,
                    name.span,
                    format!(
                        "`{}` is already declared on line {line}, and a name cannot be declared again while it is visible",
                        name.name
                    ),
                )
                .with_fix("choose another name"),
            );
        } else if let Some(global) = self.globals.get(&name.name).copied() {
            let what = match global {
                Global::Function(_) => "a function of this file",
                Global::Builtin(_) => "a built-in function",
                Global::Module(_) => "a standard module",
            };
            self.report(
                Diagnostic::new(
                    Code::AlreadyDeclared,
                    name.span,
                    format!(
                        "`{}` is {what}, and a variable cannot take its name",
                        name.name
                    ),
                )
                .with_fix("choose another name"),
            );
        }
        // A declaration that already has a diagnostic gets no second one
        // about how it is used.
        let rejected = self.diagnostics.len() > reported_before;
        let context = self.context();
        let slot = context.locals.len();
        context.locals.push(Local {
            name: name.name.clone(),
            ty,
            span: name.span,
            kind,
            used: rejected,
            reassigned: rejected,
        });
        match context.scopes.last_mut() {
            Some(innermost) => innermost.push(slot),
            None => context.scopes.push(vec![slot]),
        }
        slot
    }

    // ----- blocks and statements -----

    fn block(&mut self, block: &ast::Block, hint: Option<&Type>) -> (ir::Block, Type) {
        self.context().scopes.push(Vec::new());
        let mut stmts = Vec::new();
        let mut tail = None;
        let mut ty = Type::Unit;
        let last = block.stmts.len().saturating_sub(1);
        for (index, stmt) in block.stmts.iter().enumerate() {
            match stmt {
                ast::Stmt::Expr(expr) if index == last => {
                    let (expr, expr_ty) = self.expr(expr, hint);
                    tail = Some(Box::new(expr));
                    ty = expr_ty;
                }
                _ => stmts.push(self.stmt(stmt)),
            }
        }
        self.context().scopes.pop();
        (ir::Block { stmts, tail }, ty)
    }

    /// The body of a loop: a block whose value must be `Unit`. `break` and
    /// `continue` are allowed inside it, and not in the header of the loop.
    fn loop_body(&mut self, block: &ast::Block) -> ir::Block {
        self.context().loops += 1;
        let (body, ty) = self.block(block, None);
        self.context().loops -= 1;
        if let Some(ast::Stmt::Expr(tail)) = block.stmts.last() {
            self.discard(&ty, tail);
        }
        body
    }

    fn stmt(&mut self, stmt: &ast::Stmt) -> ir::Stmt {
        match stmt {
            ast::Stmt::Let {
                mutable,
                name,
                value,
            } => {
                let kind = if *mutable {
                    LocalKind::LetMut
                } else {
                    LocalKind::Let
                };
                if matches!(value.kind, ast::ExprKind::Lambda { .. }) {
                    self.error(
                        Code::NotSupportedYet,
                        value.span,
                        "this version of muga does not support an anonymous function in a variable yet; pass it straight to the call that uses it",
                    );
                    let slot = self.declare(name, Type::Unknown, kind);
                    self.context().locals[slot].used = true;
                    self.context().locals[slot].reassigned = true;
                    let value = ir::Expr {
                        kind: K::Unit,
                        span: value.span,
                    };
                    return ir::Stmt::Set { slot, value };
                }
                let (value, ty) = self.value(value, None);
                let slot = self.declare(name, ty, kind);
                ir::Stmt::Set { slot, value }
            }
            ast::Stmt::Assign { name, value } => self.assign(name, value),
            ast::Stmt::For { var, iter, body } => {
                let (iter, element) = match iter {
                    ast::ForIter::Range(start, end) => {
                        let start = self.expect(start, &Type::Int);
                        let end = self.expect(end, &Type::Int);
                        (ir::Iter::Range(start, end), Type::Int)
                    }
                    ast::ForIter::Values(values) => {
                        let (values_ir, ty) = self.value(values, None);
                        let element = self.fresh(values.span, Origin::Inferred);
                        if !self.loop_element(&ty, &element, values.span) {
                            self.pending.push(Pending::Loop {
                                values: ty,
                                element: element.clone(),
                                span: values.span,
                            });
                        }
                        (ir::Iter::Values(values_ir), element)
                    }
                };
                self.context().scopes.push(Vec::new());
                let slot = self.declare(var, element, LocalKind::LoopVar);
                let body = self.loop_body(body);
                self.context().scopes.pop();
                ir::Stmt::For { slot, iter, body }
            }
            ast::Stmt::While { cond, body } => {
                let cond = self.expect(cond, &Type::Bool);
                let body = self.loop_body(body);
                ir::Stmt::While { cond, body }
            }
            ast::Stmt::Expr(expr) => {
                let (value, ty) = self.expr(expr, None);
                self.discard(&ty, expr);
                ir::Stmt::Expr(value)
            }
        }
    }

    fn assign(&mut self, name: &ast::Ident, value: &ast::Expr) -> ir::Stmt {
        let Some(slot) = self.find(&name.name) else {
            let diagnostic = match self.globals.get(&name.name) {
                Some(_) => Diagnostic::new(
                    Code::NotAssignable,
                    name.span,
                    format!(
                        "`{}` is not a variable, so it cannot be assigned",
                        name.name
                    ),
                ),
                None => Diagnostic::new(
                    Code::UnknownName,
                    name.span,
                    format!("`{}` is not declared", name.name),
                )
                .with_fix(format!(
                    "declare it first with `let mut {} = ...`",
                    name.name
                )),
            };
            self.report(diagnostic);
            let (value, _) = self.value(value, None);
            return ir::Stmt::Expr(value);
        };
        let local = &self.context().locals[slot];
        let (kind, ty, declared) = (local.kind, local.ty.clone(), local.span);
        let name_text = &name.name;
        let problem = match kind {
            LocalKind::LetMut => None,
            LocalKind::Let => {
                let line = self.line_of(declared);
                let declaration = self.source.line_text(line).trim();
                let fix = match declaration.strip_prefix("let ") {
                    Some(rest) if declaration.chars().count() <= 60 => {
                        format!("declare it as `let mut {rest}` on line {line}")
                    }
                    _ => format!("declare it with `let mut` on line {line}"),
                };
                Some(
                    Diagnostic::new(
                        Code::ReassignedLet,
                        name.span,
                        format!("`{name_text}` is reassigned, but it was declared with `let`"),
                    )
                    .with_fix(fix),
                )
            }
            LocalKind::Param | LocalKind::LambdaParam => Some(
                Diagnostic::new(
                    Code::NotAssignable,
                    name.span,
                    format!("`{name_text}` is a parameter, and a parameter cannot be reassigned"),
                )
                .with_fix(format!(
                    "copy it into a variable first, as in `let mut current = {name_text}`"
                )),
            ),
            LocalKind::LoopVar => Some(Diagnostic::new(
                Code::NotAssignable,
                name.span,
                format!("`{name_text}` is a loop variable, and it cannot be reassigned"),
            )),
            LocalKind::Pattern => Some(
                Diagnostic::new(
                    Code::NotAssignable,
                    name.span,
                    format!(
                        "`{name_text}` is named by a pattern, and such a name cannot be reassigned"
                    ),
                )
                .with_fix(format!(
                    "copy it into a variable first, as in `let mut current = {name_text}`"
                )),
            ),
            LocalKind::Capture => Some(
                Diagnostic::new(
                    Code::NotAssignable,
                    name.span,
                    format!(
                        "`{name_text}` belongs to the function around this anonymous function, which cannot reassign it"
                    ),
                )
                .with_fix("use a `for` loop in the function itself"),
            ),
        };
        if let Some(problem) = problem {
            self.report(problem);
        }
        self.context().locals[slot].reassigned = true;
        let mut value = self.expect(value, &ty);
        update_in_place(slot, &mut value);
        ir::Stmt::Set { slot, value }
    }

    /// Checks that a value is not thrown away (D-17). Returns `false` when
    /// the type is not known yet.
    fn check_discard(&mut self, ty: &Type, span: Span, update: &Option<Update>) -> bool {
        let resolved = self.resolve(ty);
        let shown = self.show(ty);
        let diagnostic = Diagnostic::new(
            Code::DiscardedValue,
            span,
            format!("this value of type `{shown}` is not used"),
        );
        let diagnostic = match (&resolved, update) {
            (Type::Var(_), _) => return false,
            (Type::Unit | Type::Never | Type::Unknown, _) => return true,
            (_, Some(update))
                if update.variable_type.as_ref().is_none_or(|variable_type| {
                    self.unifier.zonk(variable_type) == self.unifier.zonk(ty)
                }) =>
            {
                diagnostic.with_fix(update.fix.clone())
            }
            (Type::Result(ok), _) => {
                let text = self.snippet(span);
                if self.resolve(ok) == Type::Unit {
                    diagnostic.with_fix(format!("add `?` to pass a failure on: `{text}?`"))
                } else {
                    diagnostic.with_fix(format!(
                        "use its value, and pass a failure on with `?`, as in `let value = {text}?`"
                    ))
                }
            }
            _ => diagnostic.with_fix("bind it with `let`, or remove the expression"),
        };
        self.report(diagnostic);
        true
    }

    fn discard(&mut self, ty: &Type, expr: &ast::Expr) {
        // `v.push(x)` on its own line: the habit of updating in place.
        let mut update = None;
        if let ast::ExprKind::MethodCall { recv, .. } = &expr.kind
            && let ast::ExprKind::Name(variable) = &recv.kind
            && let Some(slot) = self.find(variable)
        {
            let text = self.snippet(expr.span);
            let local = &self.context().locals[slot];
            let fix = match local.kind {
                LocalKind::Let | LocalKind::LetMut => format!("write `{variable} = {text}`"),
                // These cannot be reassigned.
                _ => format!(
                    "`{variable}` does not change: the call gives a new value, so bind it, as in `let updated = {text}`"
                ),
            };
            update = Some(Update {
                variable_type: Some(local.ty.clone()),
                fix,
            });
        }
        // `commands.run(...)` on its own line: the program is run for what
        // it does. A value cannot be thrown away (D-62), so the fix names a
        // use for what the program printed.
        if self.runs_a_command(expr) {
            let text = self.snippet(expr.span);
            let mark = if matches!(expr.kind, ast::ExprKind::Try(_)) {
                ""
            } else {
                "?"
            };
            update = Some(Update {
                variable_type: None,
                fix: format!(
                    "`run` gives what the program printed: bind it, as in `let output = {text}{mark}`, and use `output`, for example print it when it is not empty"
                ),
            });
        }
        if !self.check_discard(ty, expr.span, &update) {
            self.pending.push(Pending::Discard {
                ty: ty.clone(),
                span: expr.span,
                update,
            });
        }
    }

    /// Whether `expr` is `commands.run(...)` on a `Command` that has a name,
    /// also with `.context(...)` or `?` after the call.
    fn runs_a_command(&mut self, expr: &ast::Expr) -> bool {
        let mut inner = expr;
        loop {
            match &inner.kind {
                ast::ExprKind::Try(value) => inner = value,
                ast::ExprKind::MethodCall { recv, name, .. } if name.name == "context" => {
                    inner = recv;
                }
                ast::ExprKind::MethodCall { recv, name, .. } if name.name == "run" => {
                    let ast::ExprKind::Name(variable) = &recv.kind else {
                        return false;
                    };
                    let Some(slot) = self.find(variable) else {
                        return false;
                    };
                    let ty = self.context().locals[slot].ty.clone();
                    return self.resolve(&ty) == Type::Cap(Cap::Command);
                }
                _ => return false,
            }
        }
    }

    /// Gives `element` the type that a loop over `values` yields. Returns
    /// `false` when the type of `values` is not known yet.
    fn loop_element(&mut self, values: &Type, element: &Type, span: Span) -> bool {
        let yielded = match self.resolve(values) {
            Type::Var(_) => return false,
            Type::List(item) => *item,
            Type::Map(key, value) => Type::Entry(key, value),
            Type::Unknown => Type::Unknown,
            other => {
                let shown = self.show(&other);
                let diagnostic = Diagnostic::new(
                    Code::WrongOperation,
                    span,
                    format!("a `for` loop cannot go over a value of type `{shown}`"),
                );
                let text = self.snippet(span);
                self.report(match other {
                    Type::String => diagnostic.with_fix(format!(
                        "split the text first, as in `{text}.chars()`, `{text}.lines()`, or `{text}.words()`"
                    )),
                    Type::Int => diagnostic.with_fix(format!("count with a range, as in `0..{text}`")),
                    Type::Json => diagnostic.with_fix(format!(
                        "take the value as a list first, with `{text}.as_list()`, which gives an `Option[List[Json]]`"
                    )),
                    _ => diagnostic.with_fix("a `for` loop goes over a list, a map, or a range"),
                });
                Type::Unknown
            }
        };
        if yielded == Type::Unknown {
            self.unifier.give_up(element);
        } else if !self.unifier.unify(element, &yielded) {
            // The body was checked before the type of the values was known,
            // and it uses the loop variable as another type.
            let used = self.show(element);
            let given = self.show(&yielded);
            self.report(
                Diagnostic::new(
                    Code::TypeMismatch,
                    span,
                    format!(
                        "this loop goes over values of type `{given}`, but its body uses them as `{used}`"
                    ),
                ),
            );
        }
        true
    }

    // ----- expressions -----

    /// Checks an expression. `hint` is the type the place expects, when
    /// there is one. The caller still compares the result with it.
    fn expr(&mut self, expr: &ast::Expr, hint: Option<&Type>) -> (ir::Expr, Type) {
        self.depth += 1;
        let (kind, ty) = if self.depth > MAX_DEPTH {
            if !std::mem::replace(&mut self.too_deep_reported, true) {
                self.report(
                    Diagnostic::new(Code::TooDeep, expr.span, "this code is nested too deeply")
                        .with_fix("move part of it into a variable or a function"),
                );
            }
            (K::Unit, Type::Unknown)
        } else {
            self.expr_kind(expr, hint)
        };
        self.depth -= 1;
        // The unknown type stands for a mistake that was reported, and it
        // fits every other type so that the mistake is reported once. If
        // nothing was reported, the checker itself is wrong, and the
        // program must not run.
        if ty == Type::Unknown && self.diagnostics.is_empty() {
            self.error(
                Code::Internal,
                expr.span,
                "muga could not check this expression; please report this",
            );
        }
        let expr = ir::Expr {
            kind,
            span: expr.span,
        };
        (expr, ty)
    }

    /// Checks an expression that must have the type `want`.
    fn expect(&mut self, expr: &ast::Expr, want: &Type) -> ir::Expr {
        let (value, got) = self.expr(expr, Some(want));
        self.require(&got, want, expr.span);
        value
    }

    /// Checks an expression whose value goes on into something else: a
    /// variable, a larger value, or an operation.
    ///
    /// An expression that gives no value, such as `return` or `break`, then
    /// stands for a value of one type, which the rest of the function
    /// determines like every other inferred type. The type `Never` so never
    /// becomes part of another type and is never the type of a variable. If
    /// it did, one variable could be used as two types.
    fn value(&mut self, expr: &ast::Expr, hint: Option<&Type>) -> (ir::Expr, Type) {
        let (value, ty) = self.expr(expr, hint);
        if self.resolve(&ty) == Type::Never {
            let ty = self.fresh(expr.span, Origin::NoValue);
            return (value, ty);
        }
        (value, ty)
    }

    /// Checks an argument of a call. This is the one place where an
    /// anonymous function can be written.
    fn argument(&mut self, arg: &ast::Expr, hint: Option<&Type>) -> (ir::Expr, Type) {
        let ast::ExprKind::Lambda { params, body } = &arg.kind else {
            return self.value(arg, hint);
        };
        let (kind, ty) = self.lambda(params, body, arg.span, hint);
        let value = ir::Expr {
            kind,
            span: arg.span,
        };
        (value, ty)
    }

    fn expect_argument(&mut self, arg: &ast::Expr, want: &Type) -> ir::Expr {
        let (value, got) = self.argument(arg, Some(want));
        self.require(&got, want, arg.span);
        value
    }

    /// Requires a value of type `want`. An expression that gives no value
    /// fits every type (D-36).
    fn require(&mut self, got: &Type, want: &Type, span: Span) {
        if self.resolve(got) == Type::Never {
            return;
        }
        if !self.unifier.unify(got, want) {
            self.mismatch(span, want, got);
        }
    }

    fn mismatch(&mut self, span: Span, want: &Type, got: &Type) {
        let want_type = self.unifier.zonk(want);
        let got_type = self.unifier.zonk(got);
        let text = self.snippet(span);
        let fits = |a: &Type, b: &Type| self.unifier.clone().unify(a, b);
        let fix = match (&want_type, &got_type) {
            (Type::Result(ok), _) if fits(ok, &got_type) => {
                Some(format!("wrap the value: `Ok({text})`"))
            }
            (Type::Option(value), _) if fits(value, &got_type) => {
                Some(format!("wrap the value: `Some({text})`"))
            }
            (Type::Error, Type::String) => Some(format!("write `error({text})`")),
            (Type::String, Type::Int | Type::Bool) => Some(format!("write `\"${{{text}}}\"`")),
            (_, Type::Result(ok)) if fits(&want_type, ok) => {
                Some(format!("add `?` to pass a failure on: `{text}?`"))
            }
            (_, Type::Option(value)) if fits(&want_type, value) => Some(format!(
                "an `Option` may be `None`: write `{text}.or(default)` or `{text}.or_err(\"message\")?`"
            )),
            (Type::Bool, Type::Int) => Some(format!("write a comparison, as in `{text} != 0`")),
            (_, Type::Json) => {
                let operation = match &want_type {
                    Type::String => Some("as_string"),
                    Type::Int => Some("as_int"),
                    Type::Bool => Some("as_bool"),
                    Type::List(_) => Some("as_list"),
                    Type::Map(..) => Some("as_object"),
                    _ => None,
                };
                operation.map(|operation| {
                    format!(
                        "ask the `Json` for that kind with `{text}.{operation}()`, which gives an `Option`"
                    )
                })
            }
            _ => None,
        };
        let diagnostic = Diagnostic::new(
            Code::TypeMismatch,
            span,
            format!(
                "expected `{}`, found `{}`",
                self.show(&want_type),
                self.show(&got_type)
            ),
        );
        self.report(match fix {
            Some(fix) => diagnostic.with_fix(fix),
            None => diagnostic,
        });
    }

    fn expr_kind(&mut self, expr: &ast::Expr, hint: Option<&Type>) -> (K, Type) {
        let span = expr.span;
        match &expr.kind {
            ast::ExprKind::Int(value) => (K::Int(*value), Type::Int),
            ast::ExprKind::Bool(value) => (K::Bool(*value), Type::Bool),
            ast::ExprKind::Unit => (K::Unit, Type::Unit),
            ast::ExprKind::Str(parts) => self.string(parts),
            ast::ExprKind::Name(name) => self.name(name, span),
            ast::ExprKind::Variant { name, args } => {
                self.variant(name, args.as_deref(), span, hint)
            }
            ast::ExprKind::List(items) => {
                let element = match hint.map(|hint| self.resolve(hint)) {
                    Some(Type::List(element)) => *element,
                    _ => self.fresh(span, Origin::EmptyList),
                };
                let items = items
                    .iter()
                    .map(|item| self.expect(item, &element))
                    .collect();
                (K::List(items), Type::list(element))
            }
            ast::ExprKind::Map(entries) => self.map(entries, span, hint),
            ast::ExprKind::Record { name, fields } => self.record(name, fields, span),
            ast::ExprKind::Unary(op, operand) => {
                let ty = match op {
                    UnaryOp::Not => Type::Bool,
                    UnaryOp::Neg => Type::Int,
                };
                let operand = self.expect(operand, &ty);
                (K::Unary(*op, Box::new(operand)), ty)
            }
            ast::ExprKind::Binary(op, left, right) => self.binary(*op, left, right, span),
            ast::ExprKind::Call { name, args } => self.call(name, args, span),
            ast::ExprKind::MethodCall { recv, name, args } => {
                self.method_call(recv, name, args, span)
            }
            ast::ExprKind::Field { recv, name } => self.field(recv, name),
            ast::ExprKind::Index { recv, index } => self.index(recv, index),
            ast::ExprKind::Try(inner) => self.try_operator(inner, span),
            ast::ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.if_expr(cond, then, otherwise.as_ref(), span, hint),
            ast::ExprKind::Return(value) => {
                let Some(ret) = self.context().ret.clone() else {
                    self.report(
                        Diagnostic::new(
                            Code::FlowInAnonymousFunction,
                            span,
                            "`return` cannot be used inside an anonymous function",
                        )
                        .with_fix("use a `for` loop that builds the result, so that `return` leaves the function"),
                    );
                    self.value(value, None);
                    return (K::Unit, Type::Unknown);
                };
                if self.in_test {
                    let fails = matches!(
                        &value.kind,
                        ast::ExprKind::Variant { name, .. } if name.name == "Err"
                    );
                    let fix = if fails {
                        "to fail the test at this place, write `assert(false)`; a failure of a function that the test calls is passed on with `?`"
                    } else {
                        "a test ends where its block ends: put the code that follows inside an `if`"
                    };
                    self.report(
                        Diagnostic::new(
                            Code::TestForm,
                            span,
                            "`return` cannot be used in a `test` block",
                        )
                        .with_fix(fix),
                    );
                    // The value is read as what the body of a test may
                    // pass on, so that an `Err` needs no report about the
                    // type that it stands for.
                    self.value(value, Some(&ret));
                    return (K::Unit, Type::Unknown);
                }
                let value = self.expect(value, &ret);
                (K::Return(Box::new(value)), Type::Never)
            }
            ast::ExprKind::Match { subject, arms } => self.match_expr(subject, arms, span, hint),
            ast::ExprKind::Break => self.loop_exit("break", K::Break, span),
            ast::ExprKind::Continue => self.loop_exit("continue", K::Continue, span),
            ast::ExprKind::Lambda { params, body } => {
                self.error(
                    Code::NotSupportedYet,
                    span,
                    "this version of muga supports an anonymous function only as an argument of a call; pass it straight to the call that uses it",
                );
                // The body is still checked, so that what it uses counts as
                // used.
                if let (_, Type::Fn(params, ret)) = self.lambda(params, body, span, None) {
                    for ty in params.iter().chain([&*ret]) {
                        self.unifier.give_up(ty);
                    }
                }
                (K::Unit, Type::Unknown)
            }
        }
    }

    /// `break` or `continue`, which need a loop of the same function around
    /// them (D-45).
    fn loop_exit(&mut self, word: &str, kind: K, span: Span) -> (K, Type) {
        if self.context().loops > 0 {
            return (kind, Type::Never);
        }
        let diagnostic = if self.context().ret.is_none() {
            Diagnostic::new(
                Code::OutsideLoop,
                span,
                format!("`{word}` cannot leave an anonymous function"),
            )
            .with_fix(format!(
                "use a `for` loop in the function itself, so that `{word}` acts on that loop"
            ))
        } else {
            let fix = if word == "break" {
                "`break` leaves a `for` or `while` loop; to leave the function, write `return value`"
            } else {
                "`continue` goes on with the next round of a `for` or `while` loop"
            };
            Diagnostic::new(
                Code::OutsideLoop,
                span,
                format!("this `{word}` is not inside a loop"),
            )
            .with_fix(fix)
        };
        self.report(diagnostic);
        (K::Unit, Type::Unknown)
    }

    fn string(&mut self, parts: &[ast::StrPart]) -> (K, Type) {
        let mut pieces = Vec::new();
        for part in parts {
            match part {
                ast::StrPart::Text(text) => pieces.push(ir::Part::Text(text.clone())),
                ast::StrPart::Expr(expr) => {
                    let (value, ty) = self.value(expr, None);
                    if !self.check_interpolation(&ty, expr.span) {
                        self.pending.push(Pending::Interpolate {
                            ty,
                            span: expr.span,
                        });
                    }
                    pieces.push(ir::Part::Expr(value));
                }
            }
        }
        let kind = match pieces.as_slice() {
            [] => K::Str(Rc::new(String::new())),
            [ir::Part::Text(text)] => K::Str(Rc::new(text.clone())),
            _ => K::Interp(pieces),
        };
        (kind, Type::String)
    }

    /// Interpolation takes `Int`, `Bool`, and `String` (D-36). Returns
    /// `false` when the type is not known yet.
    fn check_interpolation(&mut self, ty: &Type, span: Span) -> bool {
        match self.resolve(ty) {
            Type::Var(_) => return false,
            Type::Int | Type::Bool | Type::String | Type::Unknown => {}
            other => {
                let shown = self.show(&other);
                let text = self.snippet(span);
                let diagnostic = Diagnostic::new(
                    Code::Interpolation,
                    span,
                    format!(
                        "`${{...}}` takes an `Int`, a `Bool`, or a `String`, and this has the type `{shown}`"
                    ),
                );
                self.report(match other {
                    Type::Option(_) => diagnostic.with_fix(format!(
                        "give it a value for `None` first, as in `{text}.or(default)`"
                    )),
                    Type::Result(_) => {
                        diagnostic.with_fix(format!("add `?` to pass a failure on: `{text}?`"))
                    }
                    Type::Error => diagnostic.with_fix(format!("write `{text}.message()`")),
                    Type::Json => diagnostic.with_fix(builtins::JSON_OPERATIONS),
                    Type::Enum(_) => diagnostic.with_fix(
                        "write a function that gives the text of each variant, with `match`",
                    ),
                    _ => diagnostic.with_fix("convert the value to text first"),
                });
            }
        }
        true
    }

    fn name(&mut self, name: &str, span: Span) -> (K, Type) {
        if let Some((slot, ty)) = self.read(name) {
            return (K::Local(slot), ty);
        }
        let diagnostic = match self.globals.get(name) {
            Some(Global::Function(_) | Global::Builtin(_)) => Diagnostic::new(
                Code::WrongOperation,
                span,
                format!("`{name}` is a function, and a function can only be called"),
            )
            .with_fix(format!("call it, as in `{name}(...)`")),
            Some(Global::Module(_)) => Diagnostic::new(
                Code::WrongOperation,
                span,
                format!("`{name}` is a standard module, and it is not a value"),
            )
            .with_fix(format!(
                "call one of its functions, as in `{}`",
                module_example(name)
            )),
            None => Diagnostic::new(Code::UnknownName, span, format!("`{name}` is not declared")),
        };
        self.report(diagnostic);
        (K::Unit, Type::Unknown)
    }

    fn variant(
        &mut self,
        name: &ast::Ident,
        args: Option<&[ast::Expr]>,
        span: Span,
        hint: Option<&Type>,
    ) -> (K, Type) {
        let hint = hint.map(|hint| self.resolve(hint));
        match (name.name.as_str(), args) {
            ("Ok", Some([value])) => {
                let inner = match &hint {
                    Some(Type::Result(ok)) => Some(&**ok),
                    _ => None,
                };
                let (value, ty) = self.value(value, inner);
                (K::Ok(Box::new(value)), Type::result(ty))
            }
            ("Some", Some([value])) => {
                let inner = match &hint {
                    Some(Type::Option(inner)) => Some(&**inner),
                    _ => None,
                };
                let (value, ty) = self.value(value, inner);
                (K::Some(Box::new(value)), Type::option(ty))
            }
            ("Err", Some([value])) => {
                let value = self.error_value(value);
                let ok = match hint {
                    Some(Type::Result(ok)) => *ok,
                    _ => self.fresh(span, Origin::ErrValue),
                };
                (K::Err(Box::new(value)), Type::result(ok))
            }
            ("None", None) => {
                let inner = match hint {
                    Some(Type::Option(inner)) => *inner,
                    _ => self.fresh(span, Origin::NoneValue),
                };
                (K::None, Type::option(inner))
            }
            (variant @ ("Ok" | "Some" | "Err"), args) => {
                let diagnostic = Diagnostic::new(
                    Code::ArgumentCount,
                    span,
                    format!("`{variant}` takes one value"),
                );
                self.report(match (variant, args) {
                    ("Ok", Some([])) => diagnostic.with_fix("write `Ok(unit)`"),
                    ("Err", _) => diagnostic.with_fix("write `Err(error(\"message\"))`"),
                    _ => diagnostic.with_fix(format!("write `{variant}(value)`")),
                });
                self.check_all(args.unwrap_or_default());
                (K::Unit, Type::Unknown)
            }
            ("None", Some(args)) => {
                self.report(
                    Diagnostic::new(Code::ArgumentCount, span, "`None` takes no value")
                        .with_fix("write `None`"),
                );
                self.check_all(args);
                (K::Unit, Type::Unknown)
            }
            (other, args) => {
                if let Some(&(enumeration, variant)) = self.variants.get(other) {
                    let Some(args) = args else {
                        return (K::Variant(variant), Type::Enum(enumeration));
                    };
                    self.report(
                        Diagnostic::new(
                            Code::ArgumentCount,
                            span,
                            format!("the variant `{other}` holds no value"),
                        )
                        .with_fix(format!("write `{other}`")),
                    );
                    self.check_all(args);
                    return (K::Unit, Type::Unknown);
                }
                let diagnostic = if let Some(&id) = self.enum_ids.get(other) {
                    let diagnostic = Diagnostic::new(
                        Code::WrongOperation,
                        span,
                        format!("`{other}` is an enum, and a value of it is one of its variants"),
                    );
                    match self.enums[id].variants.first() {
                        Some(first) => {
                            diagnostic.with_fix(format!("write a variant alone, as in `{first}`"))
                        }
                        None => diagnostic,
                    }
                } else if self.record_ids.contains_key(other) {
                    Diagnostic::new(
                        Code::WrongOperation,
                        span,
                        format!("`{other}` is a record, and a record is built with braces"),
                    )
                    .with_fix(format!("write `{other} {{ field: value }}`"))
                } else if let "True" | "False" = other {
                    let lower = other.to_ascii_lowercase();
                    Diagnostic::new(
                        Code::VariantSpelling,
                        span,
                        format!("`{other}` is written `{lower}`"),
                    )
                    .with_fix(format!("write `{lower}`"))
                } else if other == "Json" {
                    Diagnostic::new(
                        Code::WrongOperation,
                        span,
                        "`Json` is a type, and a value of it comes from a JSON text",
                    )
                    .with_fix("write `json.parse(text)`, which gives a `Result[Json]`")
                } else {
                    self.unknown_variant(name)
                };
                self.report(diagnostic);
                self.check_all(args.unwrap_or_default());
                (K::Unit, Type::Unknown)
            }
        }
    }

    fn unknown_variant(&self, name: &ast::Ident) -> Diagnostic {
        let declared = if self.variants.is_empty() {
            ""
        } else {
            ", and those of the enums in this file"
        };
        Diagnostic::new(
            Code::UnknownName,
            name.span,
            format!(
                "`{}` is not a variant: the variants are `Ok`, `Err`, `Some`, and `None`{declared}",
                name.name
            ),
        )
    }

    /// The value inside `Err(...)`, which must be an `Error` (D-29).
    fn error_value(&mut self, value: &ast::Expr) -> ir::Expr {
        let (value_ir, ty) = self.value(value, Some(&Type::Error));
        if self.resolve(&ty) == Type::String {
            let text = self.snippet(value.span);
            self.report(
                Diagnostic::new(
                    Code::VariantSpelling,
                    value.span,
                    "`Err` holds an `Error`, and this is a `String`",
                )
                .with_fix(format!("write `Err(error({text}))`")),
            );
        } else {
            self.require(&ty, &Type::Error, value.span);
        }
        value_ir
    }

    /// Checks expressions whose values go nowhere, to report what is wrong
    /// inside them.
    /// Checks the arguments of a call that has already been reported.
    fn check_all(&mut self, args: &[ast::Expr]) {
        for arg in args {
            self.argument(arg, None);
        }
    }

    fn map(
        &mut self,
        entries: &[(ast::Expr, ast::Expr)],
        span: Span,
        hint: Option<&Type>,
    ) -> (K, Type) {
        let (key, value) = match hint.map(|hint| self.resolve(hint)) {
            Some(Type::Map(key, value)) => (*key, *value),
            _ => (
                self.fresh(span, Origin::EmptyMap),
                self.fresh(span, Origin::EmptyMap),
            ),
        };
        let entries = entries
            .iter()
            .map(|(k, v)| (self.expect(k, &key), self.expect(v, &value)))
            .collect();
        if !self.check_map_key(&key, span) {
            self.pending.push(Pending::MapKey {
                ty: key.clone(),
                span,
            });
        }
        (K::Map(entries), Type::map(key, value))
    }

    /// Map keys are `String` or `Int` (D-30). Returns `false` when the type
    /// is not known yet.
    fn check_map_key(&mut self, ty: &Type, span: Span) -> bool {
        if let Type::Var(_) = self.resolve(ty) {
            return false;
        }
        self.map_key_is_valid(ty, span);
        true
    }

    fn map_key_is_valid(&mut self, ty: &Type, span: Span) -> bool {
        match self.resolve(ty) {
            Type::String | Type::Int | Type::Unknown | Type::Var(_) => true,
            other => {
                let shown = self.show(&other);
                self.error(
                    Code::MapKeyType,
                    span,
                    format!("the keys of a map are `String` or `Int`, and these are `{shown}`"),
                );
                false
            }
        }
    }

    fn record(
        &mut self,
        name: &ast::Ident,
        fields: &[(ast::Ident, ast::Expr)],
        span: Span,
    ) -> (K, Type) {
        let Some(&id) = self.record_ids.get(&name.name) else {
            self.error(
                Code::UnknownType,
                name.span,
                format!("`{}` is not a record", name.name),
            );
            for (_, value) in fields {
                self.value(value, None);
            }
            return (K::Unit, Type::Unknown);
        };
        let declared = self.records[id].fields.clone();
        let mut given = vec![false; declared.len()];
        let mut values = Vec::new();
        for (field, value) in fields {
            let Some(index) = declared.iter().position(|(name, _)| name == &field.name) else {
                self.error(
                    Code::RecordFields,
                    field.span,
                    format!(
                        "the record `{}` has no field `{}`{}",
                        name.name,
                        field.name,
                        listed(
                            "; its fields are ",
                            declared.iter().map(|(name, _)| name.as_str())
                        )
                    ),
                );
                self.value(value, None);
                continue;
            };
            if std::mem::replace(&mut given[index], true) {
                self.error(
                    Code::RecordFields,
                    field.span,
                    format!("the field `{}` is given twice", field.name),
                );
            }
            let value = self.expect(value, &declared[index].1);
            values.push((index, value));
        }
        let missing = declared
            .iter()
            .zip(&given)
            .filter(|(_, given)| !**given)
            .map(|((name, _), _)| name.as_str());
        let missing = listed("", missing);
        if !missing.is_empty() {
            self.report(
                Diagnostic::new(
                    Code::RecordFields,
                    span,
                    format!("this `{}` does not give a value for {missing}", name.name),
                )
                .with_fix("a record literal lists every field"),
            );
        }
        let kind = K::Record {
            record: id,
            size: declared.len(),
            fields: values,
        };
        (kind, Type::Record(id))
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
        span: Span,
    ) -> (K, Type) {
        let pair = |left, right| K::Binary(op, Box::new(left), Box::new(right));
        match op {
            BinaryOp::And | BinaryOp::Or => {
                let left = self.expect(left, &Type::Bool);
                let right = self.expect(right, &Type::Bool);
                (pair(left, right), Type::Bool)
            }
            BinaryOp::Add => {
                let (left_ir, left_ty) = self.value(left, None);
                let (right_ir, right_ty) = self.value(right, None);
                let types = (self.resolve(&left_ty), self.resolve(&right_ty));
                if matches!(types, (Type::Unknown, _) | (_, Type::Unknown)) {
                    return (K::Unit, Type::Unknown);
                }
                if matches!(types, (Type::String, _) | (_, Type::String)) {
                    let fix = format!(
                        "write `\"{}{}\"`",
                        self.interpolated(left),
                        self.interpolated(right)
                    );
                    self.report(
                        Diagnostic::new(
                            Code::StringPlus,
                            span,
                            "`+` adds numbers, and it does not join strings",
                        )
                        .with_fix(fix),
                    );
                    return (K::Unit, Type::Unknown);
                }
                self.require(&left_ty, &Type::Int, left.span);
                self.require(&right_ty, &Type::Int, right.span);
                (pair(left_ir, right_ir), Type::Int)
            }
            BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                let left = self.expect(left, &Type::Int);
                let right = self.expect(right, &Type::Int);
                (pair(left, right), Type::Int)
            }
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => {
                let (left_ir, left_ty) = self.value(left, None);
                let (right_ir, right_ty) = self.value(right, Some(&left_ty));
                if !self.unifier.unify(&left_ty, &right_ty) {
                    self.error(
                        Code::Comparison,
                        span,
                        format!(
                            "`{}` compares two values of the same type, and these are `{}` and `{}`",
                            op.symbol(),
                            self.show(&left_ty),
                            self.show(&right_ty)
                        ),
                    );
                } else if !self.check_comparison(&left_ty, op, span) {
                    self.pending.push(Pending::Compare {
                        ty: left_ty,
                        op,
                        span,
                    });
                }
                (pair(left_ir, right_ir), Type::Bool)
            }
        }
    }

    /// How an operand of `+` is written inside a string.
    fn interpolated(&self, expr: &ast::Expr) -> String {
        let text = self.snippet(expr.span);
        match &expr.kind {
            // A long literal is shown as `...`, which has no quotes to drop.
            ast::ExprKind::Str(_) if text == "..." => text,
            ast::ExprKind::Str(_) if text.len() >= 2 => text[1..text.len() - 1].to_string(),
            _ => format!("${{{text}}}"),
        }
    }

    /// Checks that values of a type can be compared with `op`. Returns
    /// `false` when the type is not known yet.
    fn check_comparison(&mut self, ty: &Type, op: BinaryOp, span: Span) -> bool {
        let ordered = !matches!(op, BinaryOp::Eq | BinaryOp::Ne);
        match self.resolve(ty) {
            Type::Var(_) => return false,
            Type::Int | Type::String | Type::Unknown => {}
            Type::Bool if !ordered => {}
            other => {
                let shown = self.show(&other);
                let accepted = if ordered {
                    "`Int` and `String`"
                } else {
                    "`Int`, `Bool`, and `String`"
                };
                let diagnostic = Diagnostic::new(
                    Code::Comparison,
                    span,
                    format!(
                        "`{}` compares values of the types {accepted}, and these are `{shown}`",
                        op.symbol()
                    ),
                );
                self.report(match other {
                    Type::Enum(_) | Type::Option(_) | Type::Result(_) => {
                        diagnostic.with_fix("use `match` to tell the variants apart")
                    }
                    Type::Json => diagnostic.with_fix(builtins::JSON_OPERATIONS),
                    _ => diagnostic,
                });
            }
        }
        true
    }

    fn call(&mut self, name: &ast::Ident, args: &[ast::Expr], span: Span) -> (K, Type) {
        if self.read(&name.name).is_some() {
            self.error(
                Code::WrongOperation,
                name.span,
                format!(
                    "`{}` is a variable, and only a function can be called",
                    name.name
                ),
            );
            self.check_all(args);
            return (K::Unit, Type::Unknown);
        }
        match self.globals.get(&name.name).copied() {
            Some(Global::Function(function)) => {
                let params = self.functions[function].params.clone();
                let ret = self.functions[function].ret.clone();
                match self.arguments(&name.name, args, &params, span) {
                    Some(args) => (K::Call { function, args }, ret),
                    None => (K::Unit, ret),
                }
            }
            Some(Global::Builtin("error")) => {
                let message = self
                    .arguments("error", args, &[Type::String], span)
                    .and_then(|mut args| args.pop());
                match message {
                    Some(message) => (K::NewError(Box::new(message)), Type::Error),
                    None => (K::Unit, Type::Error),
                }
            }
            Some(Global::Builtin(_)) => self.assertion(name, args, span),
            Some(Global::Module(module)) => {
                self.report(
                    Diagnostic::new(
                        Code::WrongOperation,
                        name.span,
                        format!("`{module}` is a standard module, and it cannot be called"),
                    )
                    .with_fix(format!(
                        "call one of its functions, as in `{}`",
                        module_example(module)
                    )),
                );
                self.check_all(args);
                (K::Unit, Type::Unknown)
            }
            None => {
                let diagnostic = self.unknown_function(name, args);
                self.report(diagnostic);
                self.check_all(args);
                (K::Unit, Type::Unknown)
            }
        }
    }

    fn unknown_function(&self, name: &ast::Ident, args: &[ast::Expr]) -> Diagnostic {
        let text = name.name.as_str();
        let prints = matches!(text, "print" | "println" | "puts" | "echo" | "printf");
        if let Some((first, rest)) = args.split_first()
            && builtins::is_method_name(text)
            && !prints
        {
            let rest: Vec<String> = rest.iter().map(|arg| self.snippet(arg.span)).collect();
            return Diagnostic::new(
                Code::CallStyle,
                name.span,
                format!("`{text}` is called with a dot, on the value it works on"),
            )
            .with_fix(format!(
                "write `{}.{text}({})`",
                self.snippet(first.span),
                rest.join(", ")
            ));
        }
        // The assertions of other languages. A name that a program may give
        // a function of its own, such as `check`, is read as one only
        // inside a test.
        let key = text.to_ascii_lowercase().replace('_', "");
        if key.starts_with("assert") || self.in_test {
            let written: Vec<String> = args.iter().map(|arg| self.snippet(arg.span)).collect();
            let fix = match (key.as_str(), written.as_slice()) {
                (
                    "assertequal" | "assertequals" | "asserteql" | "expecteq" | "expectequal"
                    | "checkeq",
                    values,
                ) => Some(match values {
                    [actual, expected, ..] => format!("write `assert_eq({actual}, {expected})`"),
                    _ => "write `assert_eq(actual, expected)`".to_string(),
                }),
                (
                    "assertne" | "assertneq" | "assertnotequal" | "assertnotequals",
                    [actual, expected, ..],
                ) => Some(format!("write `assert({actual} != {expected})`")),
                (
                    "asserttrue" | "assertthat" | "expect" | "expecttrue" | "check" | "ensure",
                    [condition, ..],
                ) => Some(match args.first().map(|arg| &arg.kind) {
                    // `assert(a == b)` is not the form either.
                    Some(ast::ExprKind::Binary(BinaryOp::Eq, left, right)) => format!(
                        "write `assert_eq({}, {})`",
                        self.snippet(left.span),
                        self.snippet(right.span)
                    ),
                    _ => format!(
                        "write `assert({condition})`; to compare two values, write `assert_eq(actual, expected)`"
                    ),
                }),
                ("assertfalse" | "expectfalse", [condition, ..]) => {
                    Some(match args.first().map(|arg| &arg.kind) {
                        Some(ast::ExprKind::Binary(BinaryOp::Eq, left, right)) => format!(
                            "write `assert({} != {})`",
                            self.snippet(left.span),
                            self.snippet(right.span)
                        ),
                        Some(ast::ExprKind::Binary(..)) => {
                            format!("write `assert(!({condition}))`")
                        }
                        _ => format!("write `assert(!{condition})`"),
                    })
                }
                ("fail" | "panic" | "unreachable", _) => {
                    Some("write `assert(false)` where the test must not come".to_string())
                }
                _ => None,
            };
            if let Some(fix) = fix {
                return Diagnostic::new(
                    Code::TestForm,
                    name.span,
                    format!("Muga has no `{text}`: a test checks with `assert` and `assert_eq`"),
                )
                .with_fix(fix);
            }
        }
        match text {
            "print" | "println" | "puts" | "echo" | "printf" => Diagnostic::new(
                Code::UnknownName,
                name.span,
                format!("Muga has no `{text}`: output goes through a `Stdout` capability"),
            )
            .with_fix("give `main` the parameter `out: Stdout`, pass it to the function that prints, and call `out.println(text)`"),
            "str" | "string" | "to_string" | "format" => Diagnostic::new(
                Code::UnknownName,
                name.span,
                format!("Muga has no `{text}`: text is built with interpolation"),
            )
            .with_fix("write `\"${value}\"`"),
            _ => Diagnostic::new(
                Code::UnknownName,
                name.span,
                format!("the function `{text}` is not declared"),
            ),
        }
    }

    /// Checks the arguments of a call against the parameter types. Returns
    /// `None` when the number of arguments is wrong.
    fn arguments(
        &mut self,
        name: &str,
        args: &[ast::Expr],
        params: &[Type],
        span: Span,
    ) -> Option<Vec<ir::Expr>> {
        if args.len() != params.len() {
            let expected = match params.len() {
                0 => "no arguments".to_string(),
                1 => "one argument".to_string(),
                n => format!("{n} arguments"),
            };
            self.error(
                Code::ArgumentCount,
                span,
                format!("`{name}` takes {expected}, found {}", args.len()),
            );
            self.check_all(args);
            return None;
        }
        let values = args
            .iter()
            .zip(params)
            .map(|(arg, param)| self.expect_argument(arg, param))
            .collect();
        Some(values)
    }

    fn method_call(
        &mut self,
        recv: &ast::Expr,
        name: &ast::Ident,
        args: &[ast::Expr],
        span: Span,
    ) -> (K, Type) {
        if let Some(module) = self.module_named(recv) {
            return self.module_call(module, name, args, span);
        }
        let (recv_ir, recv_ty) = self.value(recv, None);
        let recv_type = self.resolve(&recv_ty);
        let method = |site, recv, args| K::Method {
            site,
            recv: Box::new(recv),
            args,
        };
        match &recv_type {
            Type::Unknown => {
                self.check_all(args);
                (K::Unit, Type::Unknown)
            }
            Type::Var(_) => {
                // The receiver's type is not known yet. Check the arguments
                // on their own, and settle the call later.
                let mut values = Vec::new();
                let mut types = Vec::new();
                for arg in args {
                    let (value, ty) = self.argument(arg, None);
                    values.push(value);
                    types.push((ty, arg.span));
                }
                let result = self.fresh(span, Origin::Inferred);
                let site = self.method_sites.len();
                self.method_sites.push(None);
                self.pending.push(Pending::Method {
                    recv: recv_ty,
                    name: name.clone(),
                    args: types,
                    result: result.clone(),
                    site,
                    span,
                });
                (method(site, recv_ir, values), result)
            }
            _ => match builtins::method(&recv_type, &name.name) {
                Some(signature) => {
                    let Some(values) = self.arguments(&name.name, args, &signature.params, span)
                    else {
                        return (K::Unit, signature.ret);
                    };
                    let site = self.method_sites.len();
                    self.method_sites.push(Some(signature.method));
                    (method(site, recv_ir, values), signature.ret)
                }
                None => {
                    let diagnostic = self.no_method(&recv_type, name, Some((recv, args)));
                    self.report(diagnostic);
                    self.check_all(args);
                    (K::Unit, Type::Unknown)
                }
            },
        }
    }

    /// The standard module that an expression names, if it names one.
    fn module_named(&mut self, expr: &ast::Expr) -> Option<&'static str> {
        let ast::ExprKind::Name(name) = &expr.kind else {
            return None;
        };
        if self.find(name).is_some() {
            return None;
        }
        match self.globals.get(name) {
            Some(Global::Module(module)) => Some(module),
            _ => None,
        }
    }

    /// `assert(condition)` or `assert_eq(actual, expected)` (section 11).
    fn assertion(&mut self, name: &ast::Ident, args: &[ast::Expr], span: Span) -> (K, Type) {
        let function = name.name.as_str();
        if !self.in_test {
            self.report(
                Diagnostic::new(
                    Code::TestForm,
                    name.span,
                    format!("`{function}` is used only inside a `test` block"),
                )
                .with_fix("a function reports what is wrong with `return Err(error(\"message\"))`; a check of the code goes into a `test \"what it checks\" { ... }` block at the top level"),
            );
            self.check_all(args);
            return (K::Unit, Type::Unknown);
        }
        let written: Vec<String> = args.iter().map(|arg| self.snippet(arg.span)).collect();
        match (function, args) {
            ("assert", [condition]) => {
                // `assert(a == b)` is answered as the `assert_eq(a, b)`
                // that it stands for. So two lists get the fix for two
                // lists, and not a form that `assert_eq` refuses as well.
                if let ast::ExprKind::Binary(BinaryOp::Eq, left, right) = &condition.kind {
                    let (_, left_ty) = self.value(left, None);
                    let (_, right_ty) = self.value(right, Some(&left_ty));
                    let of_eq = Some((condition.span, right.span));
                    if !self.unifier.unify(&left_ty, &right_ty) {
                        self.mismatch(right.span, &left_ty, &right_ty);
                        self.assert_of_eq(condition.span, left.span, right.span);
                    } else if !self.check_assert_eq(&left_ty, span, left.span, of_eq) {
                        self.pending.push(Pending::AssertEq {
                            ty: left_ty,
                            span,
                            actual: left.span,
                            of_eq,
                        });
                    }
                    return (K::Unit, Type::Unit);
                }
                let condition = self.expect(condition, &Type::Bool);
                (K::Assert(Box::new(condition)), Type::Unit)
            }
            ("assert_eq", [actual, expected]) => {
                let (actual_ir, actual_ty) = self.value(actual, None);
                let (expected_ir, expected_ty) = self.value(expected, Some(&actual_ty));
                if !self.unifier.unify(&actual_ty, &expected_ty) {
                    // `load()` where `load()?` is meant: the mistake is in
                    // the first value.
                    let holds_it = match self.resolve(&actual_ty) {
                        Type::Result(inner) | Type::Option(inner) => {
                            self.unifier.clone().unify(&inner, &expected_ty)
                        }
                        _ => false,
                    };
                    if holds_it {
                        self.mismatch(actual.span, &expected_ty, &actual_ty);
                    } else {
                        self.mismatch(expected.span, &actual_ty, &expected_ty);
                    }
                } else if !self.check_assert_eq(&actual_ty, span, actual.span, None) {
                    self.pending.push(Pending::AssertEq {
                        ty: actual_ty,
                        span,
                        actual: actual.span,
                        of_eq: None,
                    });
                }
                (
                    K::AssertEq(Box::new(actual_ir), Box::new(expected_ir)),
                    Type::Unit,
                )
            }
            _ => {
                let (takes, form) = if function == "assert" {
                    ("one argument, the condition", "assert(condition)")
                } else {
                    (
                        "two arguments, the actual value and the expected one",
                        "assert_eq(actual, expected)",
                    )
                };
                let diagnostic = Diagnostic::new(
                    Code::ArgumentCount,
                    span,
                    format!("`{function}` takes {takes}, found {}", args.len()),
                );
                let message_last =
                    matches!(args.last(), Some(last) if matches!(last.kind, ast::ExprKind::Str(_)));
                self.report(match (function, written.as_slice()) {
                    // A message, as other languages take one.
                    ("assert", [condition, _]) if message_last => diagnostic.with_fix(format!(
                        "write `assert({condition})`: the report of a failed test shows the line of the assertion"
                    )),
                    ("assert_eq", [actual, expected, _]) if message_last => diagnostic.with_fix(format!(
                        "write `assert_eq({actual}, {expected})`: the report of a failed test shows the line and both values"
                    )),
                    ("assert", [actual, expected]) => diagnostic.with_fix(format!(
                        "to compare two values, write `assert_eq({actual}, {expected})`"
                    )),
                    _ => diagnostic.with_fix(format!("write `{form}`")),
                });
                self.check_all(args);
                (K::Unit, Type::Unit)
            }
        }
    }

    /// The answer to `assert(a == b)` for two values that `assert_eq`
    /// takes.
    fn assert_of_eq(&mut self, condition: Span, left: Span, right: Span) {
        self.report(
            Diagnostic::new(
                Code::Assertion,
                condition,
                "an `assert` of `==` reports only that the condition is false",
            )
            .with_fix(format!(
                "write `assert_eq({}, {})`, which reports both values",
                self.snippet(left),
                self.snippet(right)
            )),
        );
    }

    /// `assert_eq` compares what `==` compares (D-41). Returns `false` when
    /// the type is not known yet. `of_eq` is set for `assert(a == b)`.
    fn check_assert_eq(
        &mut self,
        ty: &Type,
        span: Span,
        actual: Span,
        of_eq: Option<(Span, Span)>,
    ) -> bool {
        let other = match self.resolve(ty) {
            Type::Var(_) => return false,
            Type::Int | Type::Bool | Type::String | Type::Unknown => {
                if let Some((condition, expected)) = of_eq {
                    self.assert_of_eq(condition, actual, expected);
                }
                return true;
            }
            other => other,
        };
        let shown = self.show(&other);
        let text = self.snippet(actual);
        let compares = if of_eq.is_some() {
            "`==` and `assert_eq` compare"
        } else {
            "`assert_eq` compares"
        };
        let diagnostic = Diagnostic::new(
            Code::Assertion,
            span,
            format!(
                "{compares} values of the types `Int`, `Bool`, and `String`, and these are `{shown}`"
            ),
        );
        let fix = match &other {
            Type::List(_) => format!(
                "compare the length and the elements, as in `assert_eq({text}.len(), 2)` and `assert_eq({text}[0], ...)`"
            ),
            Type::Map(..) => format!(
                "compare the values that it holds, as in `assert_eq({text}.get(key).or(default), ...)`"
            ),
            Type::Option(_) => format!(
                "give `None` a value first, as in `assert_eq({text}.or(default), ...)`, or tell the two apart with `match`"
            ),
            Type::Result(_) => format!(
                "take the value out with `?`, as in `assert_eq({text}?, ...)`; for a failure that is expected, use `match` and compare `e.message()`"
            ),
            Type::Error => format!("compare its message, as in `assert_eq({text}.message(), ...)`"),
            Type::Record(id) => match self.records[*id].fields.first() {
                Some((field, _)) => format!(
                    "compare its fields one by one, as in `assert_eq({text}.{field}, ...)`"
                ),
                None => "compare what the test can read from it".to_string(),
            },
            Type::Enum(_) => {
                "use `match` to tell the variants apart, with `assert(false)` in the arms that must not run"
                    .to_string()
            }
            Type::Json => builtins::JSON_OPERATIONS.to_string(),
            _ => "compare an `Int`, a `Bool`, or a `String` that the test reads from it".to_string(),
        };
        self.report(diagnostic.with_fix(fix));
        true
    }

    /// A call of a function of the module `fake` (section 11).
    fn fake_call(&mut self, name: &ast::Ident, args: &[ast::Expr], span: Span) -> (K, Type) {
        let function = name.name.as_str();
        if !self.in_test {
            self.report(
                Diagnostic::new(
                    Code::TestForm,
                    span,
                    "the module `fake` is used only inside a `test` block",
                )
                .with_fix("a function takes a capability as a parameter, and `main` gets it from the run; a `test` block makes a fake and passes it to the function"),
            );
            // The arguments are checked against the function all the same,
            // so that an empty map in them needs no second report.
            // `printed` takes one of two types, so it is left out here.
            match builtins::fake_function(function) {
                Some(signature)
                    if signature.fake != ir::Fake::Printed
                        && signature.params.len() == args.len() =>
                {
                    for (arg, param) in args.iter().zip(&signature.params) {
                        self.expect_argument(arg, param);
                    }
                }
                _ => self.check_all(args),
            }
            return (K::Unit, Type::Unknown);
        }
        let written: Vec<String> = args.iter().map(|arg| self.snippet(arg.span)).collect();
        let Some(signature) = builtins::fake_function(function) else {
            let diagnostic = Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!(
                    "the module `fake` has no function `{function}`{}",
                    listed(
                        "; its functions are ",
                        builtins::FAKE_FUNCTIONS.iter().copied()
                    )
                ),
            );
            let similar = builtins::similar_fake_function(function)
                .and_then(|similar| Some((similar, builtins::fake_function(similar)?)));
            let types: Vec<Type> = args.iter().map(|arg| self.argument(arg, None).1).collect();
            // The fix keeps what was written only where the function that
            // it names takes it.
            let fits = similar.as_ref().is_some_and(|(_, signature)| {
                signature.params.len() == types.len()
                    && types.iter().zip(&signature.params).all(|(ty, param)| {
                        if signature.fake == ir::Fake::Printed {
                            matches!(self.resolve(ty), Type::Cap(Cap::Stdout | Cap::Stderr))
                        } else {
                            self.unifier.clone().unify(ty, param)
                        }
                    })
            });
            // An empty map gets its types from the function that the fix
            // names, so that it needs no report of its own.
            if let Some((_, signature)) = similar.as_ref().filter(|_| fits) {
                for (ty, param) in types.iter().zip(&signature.params) {
                    if signature.fake != ir::Fake::Printed {
                        self.unifier.unify(ty, param);
                    }
                }
            }
            self.report(match similar {
                Some((similar, _)) if fits => {
                    diagnostic.with_fix(format!("write `fake.{similar}({})`", written.join(", ")))
                }
                Some((similar, _)) => {
                    diagnostic.with_fix(format!("write `{}`", fake_example(similar)))
                }
                None => diagnostic,
            });
            return (K::Unit, Type::Unknown);
        };
        if args.len() != signature.params.len() {
            let expected = match signature.params.len() {
                0 => "no arguments",
                _ => "one argument",
            };
            self.report(
                Diagnostic::new(
                    Code::ArgumentCount,
                    span,
                    format!("`fake.{function}` takes {expected}, found {}", args.len()),
                )
                .with_fix(format!("write `{}`", fake_example(function))),
            );
            self.check_all(args);
            return (K::Unit, signature.ret);
        }
        if signature.fake == ir::Fake::Printed
            && let [stream] = args
        {
            let (value, ty) = self.value(stream, None);
            if !self.check_printed(&ty, stream.span) {
                self.pending.push(Pending::Printed {
                    ty,
                    span: stream.span,
                });
            }
            return (K::Fake(signature.fake, vec![value]), signature.ret);
        }
        let values = args
            .iter()
            .zip(&signature.params)
            .map(|(arg, param)| self.expect_argument(arg, param))
            .collect();
        (K::Fake(signature.fake, values), signature.ret)
    }

    /// `fake.printed` takes a `Stdout` or a `Stderr`. Returns `false` when
    /// the type is not known yet.
    fn check_printed(&mut self, ty: &Type, span: Span) -> bool {
        let other = match self.resolve(ty) {
            Type::Var(_) => return false,
            Type::Cap(Cap::Stdout | Cap::Stderr) | Type::Unknown | Type::Never => return true,
            other => other,
        };
        let shown = self.show(&other);
        self.report(
            Diagnostic::new(
                Code::TypeMismatch,
                span,
                format!("`fake.printed` takes a fake `Stdout` or `Stderr`, found `{shown}`"),
            )
            .with_fix("make the fake first, as in `let out = fake.stdout()`, pass `out` to the code that prints, and then read `fake.printed(out)`"),
        );
        true
    }

    /// A call of a function of a standard module. The functions of `json`
    /// are `encode` and `parse` (section 14.5).
    fn module_call(
        &mut self,
        module: &str,
        name: &ast::Ident,
        args: &[ast::Expr],
        span: Span,
    ) -> (K, Type) {
        if module == "fake" {
            return self.fake_call(name, args, span);
        }
        let function = name.name.as_str();
        if !builtins::JSON_FUNCTIONS.contains(&function) {
            let diagnostic = Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!(
                    "the module `{module}` has no function `{function}`{}",
                    listed(
                        "; its functions are ",
                        builtins::JSON_FUNCTIONS.iter().copied()
                    )
                ),
            );
            self.report(match (builtins::similar_json_function(function), args) {
                (Some(similar), [value]) => diagnostic.with_fix(format!(
                    "write `{module}.{similar}({})`",
                    self.snippet(value.span)
                )),
                _ => diagnostic,
            });
            self.check_all(args);
            return (K::Unit, Type::Unknown);
        }
        let gives = if function == "parse" {
            Type::result(Type::Json)
        } else {
            Type::String
        };
        let [value] = args else {
            self.error(
                Code::ArgumentCount,
                span,
                format!(
                    "`{module}.{function}` takes one argument, found {}",
                    args.len()
                ),
            );
            self.check_all(args);
            return (K::Unit, gives);
        };
        if function == "parse" {
            let text = self.expect(value, &Type::String);
            return (K::JsonParse(Box::new(text)), gives);
        }
        let (value_ir, ty) = self.value(value, None);
        if !self.check_json(&ty, value.span) {
            self.pending.push(Pending::Json {
                ty,
                span: value.span,
            });
        }
        (K::JsonEncode(Box::new(value_ir)), Type::String)
    }

    /// Checks that `json.encode` takes a value of this type. Returns `false`
    /// when the type is not known yet.
    fn check_json(&mut self, ty: &Type, span: Span) -> bool {
        let mut seen = Vec::new();
        let Some(culprit) = self.json_culprit(ty, &mut seen) else {
            return true;
        };
        let Some(culprit) = culprit else {
            return false;
        };
        let whole = self.unifier.zonk(ty);
        let shown = self.show(&whole);
        let part = self.show(&culprit);
        let message = if whole == culprit {
            format!("`json.encode` cannot encode a value of type `{shown}`")
        } else {
            format!(
                "`json.encode` cannot encode a value of type `{shown}`, because it holds a `{part}`"
            )
        };
        let fix = match culprit {
            Type::Map(..) => "use a map with `String` keys",
            Type::Result(_) => "take the value out of the `Result` first, with `?`",
            Type::Json => {
                "nothing writes a `Json` back as JSON text: encode the values that you took out of it"
            }
            _ => {
                "`json.encode` takes a `String`, an `Int`, a `Bool`, a `List`, a `Map` with `String` keys, an `Option`, or a record"
            }
        };
        self.report(Diagnostic::new(Code::JsonValue, span, message).with_fix(fix));
        true
    }

    /// The part of a type that has no JSON form: `None` when every part has
    /// one, and `Some(None)` when a part is not known yet.
    fn json_culprit(&self, ty: &Type, seen: &mut Vec<usize>) -> Option<Option<Type>> {
        match self.resolve(ty) {
            Type::Var(_) => Some(None),
            Type::String | Type::Int | Type::Bool | Type::Unknown => None,
            Type::List(element) | Type::Option(element) => self.json_culprit(&element, seen),
            Type::Map(key, value) => match self.resolve(&key) {
                Type::Var(_) => Some(None),
                Type::String | Type::Unknown => self.json_culprit(&value, seen),
                _ => Some(Some(self.unifier.zonk(ty))),
            },
            Type::Record(id) => {
                // A record that is being checked already is not checked
                // again inside itself.
                if seen.contains(&id) {
                    return None;
                }
                seen.push(id);
                let fields = &self.records.get(id)?.fields;
                fields
                    .iter()
                    .find_map(|(_, field)| self.json_culprit(field, seen))
            }
            other => Some(Some(other)),
        }
    }

    /// The diagnostic for `recv.name(...)` when the type has no such
    /// method. `call` holds the receiver and the arguments when the source
    /// is at hand.
    fn no_method(
        &self,
        recv: &Type,
        name: &ast::Ident,
        call: Option<(&ast::Expr, &[ast::Expr])>,
    ) -> Diagnostic {
        let shown = self.show(recv);
        let text = name.name.as_str();
        if let Type::Record(id) = recv
            && self.records[*id]
                .fields
                .iter()
                .any(|(field, _)| field == text)
        {
            return Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!(
                    "`{text}` is a field of `{shown}`, and a field is read without parentheses"
                ),
            )
            .with_fix(format!("write `.{text}`"));
        }
        if let Some(Global::Function(_)) = self.globals.get(text) {
            let diagnostic = Diagnostic::new(
                Code::CallStyle,
                name.span,
                format!("`{text}` is an ordinary function, and it is called without a dot"),
            );
            return match call {
                Some((recv, args)) => {
                    let mut all = vec![self.snippet(recv.span)];
                    all.extend(args.iter().map(|arg| self.snippet(arg.span)));
                    diagnostic.with_fix(format!("write `{text}({})`", all.join(", ")))
                }
                None => diagnostic.with_fix(format!("write `{text}(value, ...)`")),
            };
        }
        let methods = builtins::methods_of(recv);
        let diagnostic = Diagnostic::new(
            Code::UnknownMember,
            name.span,
            format!(
                "`{shown}` has no method `{text}`{}",
                listed("; its methods are ", methods.iter().copied())
            ),
        );
        let Some(similar) = builtins::similar_method(recv, text) else {
            let written = call
                .map(|(recv, _)| self.snippet(recv.span))
                .filter(|written| written != "...");
            return match builtins::habit_fix(recv, text, written.as_deref()) {
                Some(fix) => diagnostic.with_fix(fix),
                None => diagnostic,
            };
        };
        let takes = builtins::method(recv, similar).map_or(0, |signature| signature.params.len());
        match call {
            Some((recv, args)) if args.len() == takes => {
                let args: Vec<String> = args.iter().map(|arg| self.snippet(arg.span)).collect();
                diagnostic.with_fix(format!(
                    "write `{}.{similar}({})`",
                    self.snippet(recv.span),
                    args.join(", ")
                ))
            }
            _ => {
                let takes = match takes {
                    0 => "no arguments".to_string(),
                    1 => "one argument".to_string(),
                    n => format!("{n} arguments"),
                };
                diagnostic.with_fix(format!(
                    "the closest method is `{similar}`, which takes {takes}"
                ))
            }
        }
    }

    fn field(&mut self, recv: &ast::Expr, name: &ast::Ident) -> (K, Type) {
        if let Some(module) = self.module_named(recv) {
            self.report(
                Diagnostic::new(
                    Code::WrongOperation,
                    name.span,
                    format!("`{module}.{}` is not a value", name.name),
                )
                .with_fix(format!("call it, as in `{module}.{}(...)`", name.name)),
            );
            return (K::Unit, Type::Unknown);
        }
        let (recv_ir, recv_ty) = self.value(recv, None);
        let site = self.field_sites.len();
        let (position, ty) = match self.resolve(&recv_ty) {
            Type::Var(_) => {
                let result = self.fresh(name.span, Origin::Inferred);
                self.pending.push(Pending::Field {
                    recv: recv_ty,
                    name: name.clone(),
                    result: result.clone(),
                    site,
                });
                (None, result)
            }
            recv_type => match self.field_of(&recv_type, name) {
                Some((position, ty)) => (Some(position), ty),
                None => return (K::Unit, Type::Unknown),
            },
        };
        self.field_sites.push(position);
        let kind = K::Field {
            recv: Box::new(recv_ir),
            site,
        };
        (kind, ty)
    }

    /// The position and the type of the field `name` in a value of type
    /// `recv`. Reports the field that does not exist.
    fn field_of(&mut self, recv: &Type, name: &ast::Ident) -> Option<(usize, Type)> {
        let text = name.name.as_str();
        let shown = self.show(recv);
        let diagnostic = match recv {
            Type::Unknown => return None,
            Type::Record(id) => {
                let fields = &self.records[*id].fields;
                if let Some(position) = fields.iter().position(|(field, _)| field == text) {
                    return Some((position, fields[position].1.clone()));
                }
                Diagnostic::new(
                    Code::UnknownMember,
                    name.span,
                    format!(
                        "the record `{shown}` has no field `{text}`{}",
                        listed(
                            "; its fields are ",
                            fields.iter().map(|(field, _)| field.as_str())
                        )
                    ),
                )
            }
            Type::Entry(key, value) => match text {
                "key" => return Some((0, (**key).clone())),
                "value" => return Some((1, (**value).clone())),
                _ => Diagnostic::new(
                    Code::UnknownMember,
                    name.span,
                    format!(
                        "an entry of a map has no field `{text}`; its fields are `key` and `value`"
                    ),
                ),
            },
            _ if builtins::method(recv, text).is_some() => Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!(
                    "`{text}` is a method of `{shown}`, and a method is called with parentheses"
                ),
            )
            .with_fix(format!("write `.{text}(...)`")),
            Type::Json => Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!("`{shown}` has no field `{text}`"),
            )
            .with_fix(format!(
                "take the value as an object first, with `.as_object()`, and read the key with `.get(\"{text}\")`"
            )),
            _ => Diagnostic::new(
                Code::UnknownMember,
                name.span,
                format!("`{shown}` has no field `{text}`"),
            ),
        };
        self.report(diagnostic);
        None
    }

    fn index(&mut self, recv: &ast::Expr, index: &ast::Expr) -> (K, Type) {
        let (recv_ir, recv_ty) = self.value(recv, None);
        let recv_text = self.snippet(recv.span);
        let index_text = self.snippet(index.span);
        let element = match self.resolve(&recv_ty) {
            Type::List(element) => *element,
            Type::Var(_) => {
                let element = self.fresh(recv.span, Origin::Inferred);
                self.unifier.unify(&recv_ty, &Type::list(element.clone()));
                element
            }
            other => {
                let shown = self.show(&other);
                let diagnostic = match other {
                    Type::Unknown => None,
                    Type::Map(..) => Some(
                        Diagnostic::new(
                            Code::WrongOperation,
                            recv.span.to(index.span),
                            "a map is not read with brackets",
                        )
                        .with_fix(format!(
                            "write `{recv_text}.get({index_text})`, which returns an `Option`"
                        )),
                    ),
                    Type::String => Some(
                        Diagnostic::new(
                            Code::WrongOperation,
                            recv.span.to(index.span),
                            "a `String` is not read with brackets",
                        )
                        .with_fix(format!(
                            "split it into characters first, as in `{recv_text}.chars()[{index_text}]`"
                        )),
                    ),
                    Type::Json => Some(
                        Diagnostic::new(
                            Code::WrongOperation,
                            recv.span.to(index.span),
                            "a `Json` is not read with brackets",
                        )
                        .with_fix(format!(
                            "take it as a list or as an object first: `{recv_text}.as_list()` gives an `Option[List[Json]]`, and `{recv_text}.as_object()` gives an `Option[Map[String, Json]]`"
                        )),
                    ),
                    _ => Some(Diagnostic::new(
                        Code::WrongOperation,
                        recv.span.to(index.span),
                        format!("brackets read an element of a list, and this has the type `{shown}`"),
                    )),
                };
                if let Some(diagnostic) = diagnostic {
                    self.report(diagnostic);
                }
                self.value(index, None);
                return (K::Unit, Type::Unknown);
            }
        };
        let index = self.expect(index, &Type::Int);
        let kind = K::Index {
            recv: Box::new(recv_ir),
            index: Box::new(index),
        };
        (kind, element)
    }

    fn try_operator(&mut self, inner: &ast::Expr, span: Span) -> (K, Type) {
        let (inner_ir, ty) = self.value(inner, None);
        let question = Span::new(span.end.saturating_sub(1), span.end);
        let Some(ret) = self.context().ret.clone() else {
            self.report(
                Diagnostic::new(
                    Code::FlowInAnonymousFunction,
                    question,
                    "`?` cannot be used inside an anonymous function",
                )
                .with_fix("use a `for` loop that builds the result, so that `?` returns from the function"),
            );
            return (K::Unit, Type::Unknown);
        };
        let text = self.snippet(inner.span);
        let value = match self.resolve(&ty) {
            Type::Result(value) => *value,
            Type::Var(_) => {
                let value = self.fresh(inner.span, Origin::Inferred);
                self.unifier.unify(&ty, &Type::result(value.clone()));
                value
            }
            Type::Unknown => Type::Unknown,
            Type::Option(_) => {
                self.report(
                    Diagnostic::new(
                        Code::TryOnOption,
                        question,
                        "`?` passes on the failure of a `Result`, and this is an `Option`",
                    )
                    .with_fix(format!("write `{text}.or_err(\"message\")?`")),
                );
                Type::Unknown
            }
            other => {
                let shown = self.show(&other);
                self.report(
                    Diagnostic::new(
                        Code::TryNeedsResult,
                        question,
                        format!("`?` passes on the failure of a `Result`, and this has the type `{shown}`"),
                    )
                    .with_fix("remove the `?`"),
                );
                Type::Unknown
            }
        };
        if !matches!(self.resolve(&ret), Type::Result(_) | Type::Unknown) {
            let shown = self.show(&ret);
            self.report(
                Diagnostic::new(
                    Code::TryNeedsResult,
                    question,
                    format!("`?` returns a failure from the function, but the function returns `{shown}`"),
                )
                .with_fix(format!("change the return type to `Result[{shown}]`, and wrap the values it returns in `Ok(...)`")),
            );
        }
        (K::Try(Box::new(inner_ir)), value)
    }

    fn if_expr(
        &mut self,
        cond: &ast::Expr,
        then: &ast::Block,
        otherwise: Option<&ast::Else>,
        span: Span,
        hint: Option<&Type>,
    ) -> (K, Type) {
        let cond = self.expect(cond, &Type::Bool);
        let Some(otherwise) = otherwise else {
            let (then_ir, then_ty) = self.block(then, None);
            if self.resolve(&then_ty) != Type::Never && !self.unifier.unify(&then_ty, &Type::Unit) {
                let value = match then.stmts.last() {
                    Some(ast::Stmt::Expr(tail)) => tail.span,
                    _ => then.span,
                };
                let shown = self.show(&then_ty);
                self.report(
                    Diagnostic::new(
                        Code::TypeMismatch,
                        value,
                        format!("an `if` without `else` has no value, but its block ends with a value of type `{shown}`"),
                    )
                    .with_fix("add an `else` block that ends with a value of the same type"),
                );
            }
            let kind = K::If {
                cond: Box::new(cond),
                then: then_ir,
                otherwise: None,
            };
            return (kind, Type::Unit);
        };
        let (then_ir, then_ty) = self.block(then, hint);
        let (else_ir, else_ty) = match otherwise {
            ast::Else::Block(block) => self.block(block, hint),
            ast::Else::If(nested) => {
                // An `else if` continues the chain. It is not nested in it.
                self.depth = self.depth.saturating_sub(1);
                let (nested, ty) = self.expr(nested, hint);
                self.depth += 1;
                let block = ir::Block {
                    stmts: Vec::new(),
                    tail: Some(Box::new(nested)),
                };
                (block, ty)
            }
        };
        // A branch that returns fits whatever the other branch is.
        let ty = if self.resolve(&then_ty) == Type::Never {
            else_ty
        } else if self.resolve(&else_ty) == Type::Never || self.unifier.unify(&then_ty, &else_ty) {
            then_ty
        } else {
            self.error(
                Code::TypeMismatch,
                span,
                format!(
                    "the two branches of this `if` have different types: `{}` and `{}`",
                    self.show(&then_ty),
                    self.show(&else_ty)
                ),
            );
            Type::Unknown
        };
        let kind = K::If {
            cond: Box::new(cond),
            then: then_ir,
            otherwise: Some(else_ir),
        };
        (kind, ty)
    }

    // ----- `match` -----

    fn match_expr(
        &mut self,
        subject: &ast::Expr,
        arms: &[ast::Arm],
        span: Span,
        hint: Option<&Type>,
    ) -> (K, Type) {
        let keyword = Span::new(span.start, span.start + "match".len());
        let (subject_ir, subject_ty) = self.value(subject, None);
        let family = self.match_family(&subject_ty, arms, subject.span);
        let names: Vec<String> = match &family {
            Family::Option(_) => vec!["Some".to_string(), "None".to_string()],
            Family::Result(_) => vec!["Ok".to_string(), "Err".to_string()],
            Family::Enum(id) => self.enums[*id].variants.clone(),
            Family::Unknown => Vec::new(),
        };
        let mut coverage = Coverage {
            variants: names.into_iter().map(|name| (name, false)).collect(),
            any: false,
        };
        // The type of the arms that give a value.
        let mut value_type: Option<Type> = None;
        let mut arms_ir = Vec::new();
        for arm in arms {
            self.context().scopes.push(Vec::new());
            let pattern = self.pattern(&arm.pattern, &family, &subject_ty, &mut coverage);
            let (body, ty, value_span) = match &arm.body {
                ast::ArmBody::Expr(value) => {
                    let (value_ir, ty) = self.expr(value, hint);
                    let body = ir::Block {
                        stmts: Vec::new(),
                        tail: Some(Box::new(value_ir)),
                    };
                    (body, ty, value.span)
                }
                ast::ArmBody::Block(block) => {
                    let (body, ty) = self.block(block, hint);
                    let value_span = match block.stmts.last() {
                        Some(ast::Stmt::Expr(tail)) => tail.span,
                        _ => block.span,
                    };
                    (body, ty, value_span)
                }
            };
            self.context().scopes.pop();
            // An arm that leaves the function or the loop fits whatever the
            // other arms give (D-36).
            if self.resolve(&ty) != Type::Never {
                match &value_type {
                    None => value_type = Some(ty),
                    Some(first) => {
                        if !self.unifier.unify(&ty, first) {
                            let message = format!(
                                "this arm gives a value of type `{}`, and the arms before it give `{}`",
                                self.show(&ty),
                                self.show(first)
                            );
                            self.report(
                                Diagnostic::new(Code::TypeMismatch, value_span, message).with_fix(
                                    "every arm of a `match` gives a value of the same type",
                                ),
                            );
                        }
                    }
                }
            }
            arms_ir.push(ir::Arm { pattern, body });
        }
        self.check_coverage(&coverage, &family, arms, keyword);
        let kind = K::Match {
            subject: Box::new(subject_ir),
            arms: arms_ir,
        };
        if arms.is_empty() {
            return (kind, Type::Unknown);
        }
        (kind, value_type.unwrap_or(Type::Never))
    }

    /// What the subject of a `match` is. Its type says so. When nothing has
    /// determined the type yet, the first variant that an arm names does.
    fn match_family(&mut self, subject_ty: &Type, arms: &[ast::Arm], span: Span) -> Family {
        match self.resolve(subject_ty) {
            Type::Option(inner) => Family::Option(*inner),
            Type::Result(ok) => Family::Result(*ok),
            Type::Enum(id) => Family::Enum(id),
            Type::Unknown => Family::Unknown,
            Type::Var(_) => {
                let named = arms.iter().find_map(|arm| match &arm.pattern.kind {
                    ast::PatternKind::Variant { name, .. } => Some(name.name.as_str()),
                    ast::PatternKind::Any => None,
                });
                let (family, ty) = match named {
                    Some("Some" | "None") => {
                        let inner = self.fresh(span, Origin::Inferred);
                        (Family::Option(inner.clone()), Type::option(inner))
                    }
                    Some("Ok" | "Err") => {
                        let ok = self.fresh(span, Origin::Inferred);
                        (Family::Result(ok.clone()), Type::result(ok))
                    }
                    Some(other) => match self.variants.get(other) {
                        Some(&(id, _)) => (Family::Enum(id), Type::Enum(id)),
                        None => (Family::Unknown, Type::Unknown),
                    },
                    None => (Family::Unknown, Type::Unknown),
                };
                // The type is a variable, so this gives it its type. With
                // the unknown type it is settled, and the arms report why.
                self.unifier.unify(subject_ty, &ty);
                family
            }
            other => {
                let shown = self.show(&other);
                let diagnostic = Diagnostic::new(
                    Code::WrongOperation,
                    span,
                    format!(
                        "`match` takes a value of an enum, an `Option`, or a `Result`, and this has the type `{shown}`"
                    ),
                );
                self.report(match other {
                    Type::Int | Type::String | Type::Bool => diagnostic.with_fix(
                        "compare the value in an `if` chain, as in `if x == 1 { ... } else if x == 2 { ... } else { ... }`",
                    ),
                    Type::Json => diagnostic.with_fix(
                        "a `Json` has no variants: ask for the kind that you need, and take the `Option` apart, as in `match value.as_string() { Some(text) => ..., None => ... }`",
                    ),
                    _ => diagnostic,
                });
                Family::Unknown
            }
        }
    }

    /// Checks one pattern against the subject, and declares the name that
    /// it gives the value of the variant.
    fn pattern(
        &mut self,
        pattern: &ast::Pattern,
        family: &Family,
        subject_ty: &Type,
        coverage: &mut Coverage,
    ) -> ir::Pattern {
        if coverage.any {
            self.report(
                Diagnostic::new(
                    Code::MatchArms,
                    pattern.span,
                    "this arm is never reached: the arm for `_` above it takes every value",
                )
                .with_fix("put the arm for `_` last"),
            );
        }
        let (name, value) = match &pattern.kind {
            ast::PatternKind::Any => {
                let all_named = !coverage.variants.is_empty()
                    && coverage.variants.iter().all(|(_, named)| *named);
                if all_named && !coverage.any {
                    self.report(
                        Diagnostic::new(
                            Code::MatchArms,
                            pattern.span,
                            "this arm is never reached: the arms above it name every variant",
                        )
                        .with_fix("remove the arm for `_`"),
                    );
                }
                coverage.any = true;
                return ir::Pattern::Any;
            }
            ast::PatternKind::Variant { name, value } => (name, value.as_ref()),
        };
        let position = coverage
            .variants
            .iter()
            .position(|(variant, _)| variant == &name.name);
        let Some(position) = position else {
            let known = matches!(name.name.as_str(), "Ok" | "Err" | "Some" | "None")
                || self.variants.contains_key(&name.name);
            match family {
                // The mistake in the subject is reported. A name that is no
                // variant at all is another mistake.
                Family::Unknown if known => {}
                Family::Unknown => {
                    let diagnostic = self.unknown_variant(name);
                    self.report(diagnostic);
                }
                _ => {
                    let shown = self.show(subject_ty);
                    let variants = coverage
                        .variants
                        .iter()
                        .map(|(variant, _)| variant.as_str());
                    let message = format!(
                        "`{}` is not a variant of `{shown}`{}",
                        name.name,
                        listed("; its variants are ", variants)
                    );
                    self.error(Code::UnknownName, name.span, message);
                }
            }
            self.bind_without_type(value);
            return ir::Pattern::Any;
        };
        if std::mem::replace(&mut coverage.variants[position].1, true) {
            self.report(
                Diagnostic::new(
                    Code::MatchArms,
                    pattern.span,
                    format!(
                        "this arm is never reached: an arm above it is for `{}` too",
                        name.name
                    ),
                )
                .with_fix("keep one arm for each variant"),
            );
        }
        // The type of the value that the variant holds, when it holds one.
        let held = match (family, position) {
            (Family::Option(inner), 0) => Some(inner.clone()),
            (Family::Result(ok), 0) => Some(ok.clone()),
            (Family::Result(_), _) => Some(Type::Error),
            _ => None,
        };
        let slot = match (held, value) {
            (Some(ty), Some(ast::Binding::Name(bound))) => {
                Some(self.declare(bound, ty, LocalKind::Pattern))
            }
            (Some(_), Some(ast::Binding::Ignored)) => None,
            (Some(_), None) => {
                self.report(
                    Diagnostic::new(
                        Code::Pattern,
                        pattern.span,
                        format!("`{}` holds a value, and the pattern must say what to do with it", name.name),
                    )
                    .with_fix(format!(
                        "write `{0}(value)` to name the value, or `{0}(_)` when the arm does not need it",
                        name.name
                    )),
                );
                None
            }
            (None, Some(_)) => {
                self.report(
                    Diagnostic::new(
                        Code::Pattern,
                        pattern.span,
                        format!("the variant `{}` holds no value", name.name),
                    )
                    .with_fix(format!("write `{}`", name.name)),
                );
                self.bind_without_type(value);
                None
            }
            (None, None) => None,
        };
        match (family, position) {
            (Family::Option(_), 0) => ir::Pattern::Some(slot),
            (Family::Option(_), _) => ir::Pattern::None,
            (Family::Result(_), 0) => ir::Pattern::Ok(slot),
            (Family::Result(_), _) => ir::Pattern::Err(slot),
            (Family::Enum(_), position) => ir::Pattern::Variant(position),
            (Family::Unknown, _) => ir::Pattern::Any,
        }
    }

    /// Declares the name of a pattern that has a mistake, so that the arm
    /// can still be checked. The name gets the unknown type, which fits
    /// every type. That is safe only because the mistake is reported and
    /// the program does not run: if nothing is reported, the checker itself
    /// is wrong, and it says so.
    fn bind_without_type(&mut self, value: Option<&ast::Binding>) {
        let Some(ast::Binding::Name(bound)) = value else {
            return;
        };
        if self.diagnostics.is_empty() {
            self.error(
                Code::Internal,
                bound.span,
                "muga could not check this pattern; please report this",
            );
        }
        let slot = self.declare(bound, Type::Unknown, LocalKind::Pattern);
        self.context().locals[slot].used = true;
    }

    /// Checks that the arms of a `match` name every variant, or end with
    /// an arm for `_` (D-21).
    fn check_coverage(
        &mut self,
        coverage: &Coverage,
        family: &Family,
        arms: &[ast::Arm],
        keyword: Span,
    ) {
        if arms.is_empty() {
            self.report(
                Diagnostic::new(Code::MatchArms, keyword, "this `match` has no arm")
                    .with_fix("add an arm for each variant, as in `Some(value) => ...,`"),
            );
            return;
        }
        let names_a_variant = arms
            .iter()
            .any(|arm| matches!(arm.pattern.kind, ast::PatternKind::Variant { .. }));
        if !names_a_variant {
            self.report(
                Diagnostic::new(
                    Code::MatchArms,
                    keyword,
                    "this `match` names no variant, so its arm for `_` always runs",
                )
                .with_fix("remove the `match`, and keep what the arm does"),
            );
            return;
        }
        if coverage.any || matches!(family, Family::Unknown) {
            return;
        }
        let missing = coverage
            .variants
            .iter()
            .filter(|(_, named)| !named)
            .map(|(variant, _)| variant.as_str());
        let missing = listed("", missing);
        if missing.is_empty() {
            return;
        }
        self.report(
            Diagnostic::new(
                Code::MatchArms,
                keyword,
                format!("this `match` has no arm for {missing}"),
            )
            .with_fix("add an arm for each, or `_ => ...` as the last arm for all the others"),
        );
    }

    fn lambda(
        &mut self,
        params: &[ast::Ident],
        body: &ast::Block,
        span: Span,
        hint: Option<&Type>,
    ) -> (K, Type) {
        let (param_types, ret_hint) = match hint.map(|hint| self.resolve(hint)) {
            Some(Type::Fn(expected, ret)) if expected.len() == params.len() => {
                (expected, Some(*ret))
            }
            Some(Type::Fn(expected, _)) => {
                self.error(
                    Code::ArgumentCount,
                    span,
                    format!(
                        "this anonymous function has {} parameters, and it is called with {}",
                        params.len(),
                        expected.len()
                    ),
                );
                (vec![Type::Unknown; params.len()], None)
            }
            _ => {
                let fresh = params
                    .iter()
                    .map(|param| self.fresh(param.span, Origin::LambdaParam(param.name.clone())))
                    .collect();
                (fresh, None)
            }
        };
        self.contexts.push(Context::new(None));
        for (param, ty) in params.iter().zip(&param_types) {
            self.declare(param, ty.clone(), LocalKind::LambdaParam);
        }
        let (body, body_ty) = self.block(body, ret_hint.as_ref());
        let body_ty = if self.resolve(&body_ty) == Type::Never {
            self.fresh(span, Origin::NoValue)
        } else {
            body_ty
        };
        let context = self.contexts.pop().unwrap_or_else(|| Context::new(None));
        self.report_unused(&context);
        let lambda = ir::Lambda {
            slots: context.locals.len(),
            captures: context.captures,
            body,
        };
        let ty = Type::Fn(param_types, Box::new(body_ty));
        (K::Lambda(Rc::new(lambda)), ty)
    }

    // ----- pending checks -----

    /// Settles the checks that waited for a type, until none of them makes
    /// progress. What is left waits for a type that the body never
    /// determines, which `report_undetermined` reports.
    fn settle_pending(&mut self) {
        loop {
            let waiting = std::mem::take(&mut self.pending);
            let before = waiting.len();
            let mut still_waiting = Vec::new();
            for item in waiting {
                if !self.settle(&item) {
                    still_waiting.push(item);
                }
            }
            // Settling one check can add others.
            let progressed = still_waiting.len() < before || !self.pending.is_empty();
            still_waiting.append(&mut self.pending);
            self.pending = still_waiting;
            if !progressed || self.pending.is_empty() {
                break;
            }
        }
    }

    /// Runs a pending check. Returns `false` when its type is still not
    /// known.
    fn settle(&mut self, item: &Pending) -> bool {
        match item {
            Pending::Field {
                recv,
                name,
                result,
                site,
            } => {
                let recv = self.resolve(recv);
                if let Type::Var(_) = recv {
                    return false;
                }
                match self.field_of(&recv, name) {
                    Some((position, ty)) => {
                        self.field_sites[*site] = Some(position);
                        if !self.unifier.unify(result, &ty) {
                            self.mismatch(name.span, result, &ty);
                        }
                    }
                    None => self.unifier.give_up(result),
                }
                true
            }
            Pending::Method {
                recv,
                name,
                args,
                result,
                site,
                span,
            } => {
                let recv = self.resolve(recv);
                if let Type::Var(_) = recv {
                    return false;
                }
                if recv == Type::Unknown {
                    self.unifier.give_up(result);
                    return true;
                }
                let Some(signature) = builtins::method(&recv, &name.name) else {
                    let diagnostic = self.no_method(&recv, name, None);
                    self.report(diagnostic);
                    self.unifier.give_up(result);
                    return true;
                };
                if signature.params.len() != args.len() {
                    self.unifier.give_up(result);
                    self.error(
                        Code::ArgumentCount,
                        *span,
                        format!(
                            "`{}` takes {} arguments, found {}",
                            name.name,
                            signature.params.len(),
                            args.len()
                        ),
                    );
                    return true;
                }
                for ((arg, arg_span), param) in args.iter().zip(&signature.params) {
                    if !self.unifier.unify(arg, param) {
                        self.mismatch(*arg_span, param, arg);
                    }
                }
                self.method_sites[*site] = Some(signature.method);
                if !self.unifier.unify(result, &signature.ret) {
                    self.mismatch(*span, result, &signature.ret);
                }
                true
            }
            Pending::Loop {
                values,
                element,
                span,
            } => self.loop_element(values, element, *span),
            Pending::Compare { ty, op, span } => self.check_comparison(ty, *op, *span),
            Pending::Interpolate { ty, span } => self.check_interpolation(ty, *span),
            Pending::Discard { ty, span, update } => self.check_discard(ty, *span, update),
            Pending::MapKey { ty, span } => self.check_map_key(ty, *span),
            Pending::Json { ty, span } => self.check_json(ty, *span),
            Pending::AssertEq {
                ty,
                span,
                actual,
                of_eq,
            } => self.check_assert_eq(ty, *span, *actual, *of_eq),
            Pending::Printed { ty, span } => self.check_printed(ty, *span),
        }
    }
}

impl Context {
    fn new(ret: Option<Type>) -> Context {
        Context {
            locals: Vec::new(),
            scopes: vec![Vec::new()],
            ret,
            captures: Vec::new(),
            loops: 0,
        }
    }
}

/// Makes `x = x.f(args)` and `s = "${s}..."` update the value in place
/// (D-31): the value moves out of the variable, so nothing else holds it
/// while it is updated. The evaluator computes the arguments, or the rest of
/// the string, before it moves the value.
fn update_in_place(slot: usize, value: &mut ir::Expr) {
    let reads_slot = |expr: &ir::Expr| matches!(expr.kind, K::Local(read) if read == slot);
    match &mut value.kind {
        K::Method { recv, .. } if reads_slot(recv) => recv.kind = K::Take(slot),
        K::Interp(parts) => {
            if let Some(ir::Part::Expr(first)) = parts.first_mut()
                && reads_slot(first)
            {
                first.kind = K::Take(slot);
            }
        }
        _ => {}
    }
}

/// A call of a function of a standard module, for a fix.
fn module_example(module: &str) -> &'static str {
    if module == "fake" {
        "fake.stdout()"
    } else {
        "json.encode(value)"
    }
}

/// A call of a function of `fake` as it is written, for a fix.
fn fake_example(function: &str) -> &'static str {
    match function {
        "args" => "fake.args([\"first\", \"second\"])",
        "stdin" => "fake.stdin(\"the text that the program reads\\n\")",
        "stdout" => "fake.stdout()",
        "stderr" => "fake.stderr()",
        "read_files" => "fake.read_files({\"notes/a.txt\": \"the text of the file\\n\"})",
        "write_files" => {
            "fake.write_files(files)`, where `files` is a fake `ReadFiles`, as in `let files = fake.read_files({})"
        }
        "command" => "fake.command({\"git log --oneline\": \"what the command prints\\n\"})",
        "env" => "fake.env({\"HOME\": \"/home/ada\"})",
        _ => {
            "fake.printed(out)`, where `out` is a fake `Stdout` or `Stderr`, as in `let out = fake.stdout()"
        }
    }
}

fn is_builtin_type_name(name: &str) -> bool {
    matches!(
        name,
        "Int"
            | "Bool"
            | "String"
            | "Unit"
            | "Error"
            | "Json"
            | "List"
            | "Map"
            | "Option"
            | "Result"
            | "Ok"
            | "Err"
            | "Some"
            | "None"
    ) || Cap::ALL.into_iter().any(|cap| cap.name() == name)
        || builtins::TYPES_NOT_SUPPORTED_YET.contains(&name)
}

/// The capability that the type of a record field names: as the type
/// itself (D-72), or inside a list, a map, an `Option`, or a `Result`, at
/// any depth (the proposed default of O-70).
///
/// A record or an enum inside the type is not looked into. The fields of
/// that record are checked where it is declared, and a variant of v1 holds
/// no data (D-57).
fn capability_in(ty: &Type) -> Option<Cap> {
    match ty {
        Type::Cap(cap) => Some(*cap),
        Type::List(inner) | Type::Option(inner) | Type::Result(inner) => capability_in(inner),
        Type::Map(key, value) | Type::Entry(key, value) => {
            capability_in(key).or_else(|| capability_in(value))
        }
        // Of the last four, a field has `Unknown` only, for a type that
        // has a diagnostic already. No program of v1 names a function type
        // (D-62), and the other two are never written.
        Type::Int
        | Type::Bool
        | Type::String
        | Type::Unit
        | Type::Error
        | Type::Json
        | Type::Record(_)
        | Type::Enum(_)
        | Type::Fn(..)
        | Type::Var(_)
        | Type::Never
        | Type::Unknown => None,
    }
}

/// The part of a type as written that names a capability.
fn capability_named_in(expr: &ast::TypeExpr) -> Option<&ast::TypeExpr> {
    if Cap::ALL.into_iter().any(|cap| cap.name() == expr.name.name) {
        return Some(expr);
    }
    expr.args.iter().find_map(capability_named_in)
}

/// `prefix` followed by the names as `a`, `b`, and `c`. Empty when there
/// are no names.
fn listed<'a>(prefix: &str, names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<String> = names.map(|name| format!("`{name}`")).collect();
    let joined = match names.as_slice() {
        [] => return String::new(),
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    };
    format!("{prefix}{joined}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn diagnose(text: &str) -> Vec<Diagnostic> {
        let source = Source::new("tool.muga".to_string(), text.to_string());
        let mut diagnostics = Vec::new();
        let tokens = lex(text, &mut diagnostics);
        let module = parse(&tokens, text, &mut diagnostics).expect("the text parses");
        let program = check(&module, &source, &mut diagnostics);
        assert_eq!(program.is_some(), diagnostics.is_empty(), "{text}");
        diagnostics
    }

    /// The diagnostics of statements inside a function that has `out`,
    /// `items: List[Int]`, and `name: String`, and returns `Result[Unit]`.
    fn diagnose_body(body: &str) -> Vec<Diagnostic> {
        diagnose(&format!(
            "fn work(out: Stdout, items: List[Int], name: String): Result[Unit] {{\n  out.println(\"${{items.len()}} ${{name}}\")\n{body}\n  Ok(unit)\n}}\n"
        ))
    }

    /// Checks that the text has exactly one diagnostic, with this code, and
    /// that its message and its fix contain the given pieces.
    fn expect_one(diagnostics: &[Diagnostic], code: Code, message: &str, fix: &str) {
        let [diagnostic] = diagnostics else {
            panic!("expected one diagnostic, found {diagnostics:#?}");
        };
        assert_eq!(diagnostic.code, code, "{diagnostic:#?}");
        assert!(diagnostic.message.contains(message), "{diagnostic:#?}");
        let found = diagnostic.fix.as_deref().unwrap_or("");
        assert!(found.contains(fix), "{diagnostic:#?}");
        assert_eq!(fix.is_empty(), found.is_empty(), "{diagnostic:#?}");
    }

    fn codes(diagnostics: &[Diagnostic]) -> Vec<Code> {
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect()
    }

    /// The diagnostics of statements inside a `test` block, in a file that
    /// has `load`, `origin`, and `mode`.
    fn diagnose_test(body: &str) -> Vec<Diagnostic> {
        diagnose(&format!(
            "record Point {{ x: Int, y: Int }}\n\nenum Mode {{\n  Dev,\n  Prod,\n}}\n\nfn load(files: ReadFiles, path: String): Result[String] {{\n  files.read(path)\n}}\n\nfn origin(): Point {{\n  Point {{ x: 0, y: 0 }}\n}}\n\nfn mode(): Mode {{\n  Dev\n}}\n\ntest \"it works\" {{\n{body}\n}}\n"
        ))
    }

    #[test]
    fn a_test_block_is_checked_as_a_body_that_gives_no_value() {
        let loads = "  let files = fake.read_files({\"a.txt\": \"x\"})\n  assert_eq(load(files, \"a.txt\")?, \"x\")";
        assert_eq!(diagnose_test(loads), Vec::new());
        assert_eq!(
            diagnose_test(
                "  for n in [1, 2, 3] {\n    if n > 2 {\n      break\n    }\n    assert(n < 3)\n  }"
            ),
            Vec::new()
        );
        // An anonymous function of a test is part of the test.
        assert_eq!(
            diagnose_test(
                "  let sorted = [2, 1].sort_by(fn(a, b) {\n    assert(a != b)\n    a < b\n  })\n  assert_eq(sorted[0], 1)"
            ),
            Vec::new()
        );
        expect_one(
            &diagnose_test(&format!("{loads}\n  Ok(unit)")),
            Code::TestForm,
            "a test gives no value",
            "remove the `Ok(unit)`",
        );
        expect_one(
            &diagnose_test("  assert(true)\n  1 + 1"),
            Code::DiscardedValue,
            "this value of type `Int` is not used",
            "bind it with `let`",
        );
        expect_one(
            &diagnose_test("  let files = fake.read_files({})\n  load(files, \"a.txt\")"),
            Code::DiscardedValue,
            "this value of type `Result[String]` is not used",
            "load(files, \"a.txt\")?",
        );
        expect_one(
            &diagnose_test("  if mode_is_dev() {\n    return unit\n  }\n  assert(true)")
                .into_iter()
                .filter(|diagnostic| diagnostic.code != Code::UnknownName)
                .collect::<Vec<_>>(),
            Code::TestForm,
            "`return` cannot be used in a `test` block",
            "put the code that follows inside an `if`",
        );
        // An `Err` after `return` gets no second report about its type.
        expect_one(
            &diagnose_test("  return Err(error(\"boom\"))"),
            Code::TestForm,
            "`return` cannot be used in a `test` block",
            "to fail the test at this place, write `assert(false)`",
        );
        expect_one(
            &diagnose_test("  let unused = 1\n  assert(true)"),
            Code::UnusedBinding,
            "`unused` is never used",
            "remove it, or use its value",
        );
        expect_one(
            &diagnose_test("  break"),
            Code::OutsideLoop,
            "this `break` is not inside a loop",
            "`break` leaves a `for` or `while` loop",
        );
    }

    #[test]
    fn the_tests_of_a_file_are_kept_apart_from_its_functions() {
        let text = "fn main(out: Stdout): Result[Unit] {\n  out.println(\"hi\")\n  Ok(unit)\n}\n\ntest \"first\" {\n  assert(true)\n}\n\nfn helper(): Int {\n  1\n}\n\ntest \"second\" {\n  assert_eq(helper(), 1)\n}\n";
        let source = Source::new("tool.muga".to_string(), text.to_string());
        let mut diagnostics = Vec::new();
        let tokens = lex(text, &mut diagnostics);
        let module = parse(&tokens, text, &mut diagnostics).expect("the text parses");
        let program = check(&module, &source, &mut diagnostics).expect("the text checks");
        assert_eq!(diagnostics, Vec::new());
        // The functions keep their numbers, and the bodies of the tests
        // come after them.
        let names: Vec<&str> = program
            .functions
            .iter()
            .map(|function| function.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["main", "helper", "test \"first\"", "test \"second\""]
        );
        assert_eq!(program.main.as_ref().map(|main| main.function), Some(0));
        let tests: Vec<(&str, usize)> = program
            .tests
            .iter()
            .map(|test| (test.name.as_str(), test.function))
            .collect();
        assert_eq!(tests, [("first", 2), ("second", 3)]);

        expect_one(
            &diagnose("test \"same\" {\n  assert(true)\n}\n\ntest \"same\" {\n  assert(true)\n}\n"),
            Code::Duplicate,
            "the test \"same\" is already declared on line 1",
            "its own name",
        );
    }

    #[test]
    fn assertions_and_fakes_stand_only_in_a_test_block() {
        let in_function = |line: &str| {
            diagnose(&format!(
                "fn work(out: Stdout): Result[Unit] {{\n  out.println(\"working\")\n{line}\n  Ok(unit)\n}}\n"
            ))
        };
        expect_one(
            &in_function("  assert(1 < 2)"),
            Code::TestForm,
            "`assert` is used only inside a `test` block",
            "return Err(error(\"message\"))",
        );
        expect_one(
            &in_function("  assert_eq(1, 1)"),
            Code::TestForm,
            "`assert_eq` is used only inside a `test` block",
            "test \"what it checks\"",
        );
        // A function cannot make a capability, also not one of a test.
        for call in [
            "fake.read_files({})",
            "fake.write_files(fake.read_files({}))",
            "fake.command({})",
            "fake.env({})",
            "fake.args([])",
            "fake.stdin(\"\")",
            "fake.stdout()",
            "fake.stderr()",
            "fake.printed(out)",
        ] {
            let diagnostics: Vec<Diagnostic> = in_function(&format!("  let made = {call}"))
                .into_iter()
                .filter(|diagnostic| diagnostic.code != Code::UnusedBinding)
                .collect();
            assert!(!diagnostics.is_empty(), "{call}");
            for diagnostic in &diagnostics {
                assert_eq!(diagnostic.code, Code::TestForm, "{call}");
                assert!(
                    diagnostic
                        .message
                        .contains("the module `fake` is used only inside a `test` block"),
                    "{diagnostic:#?}"
                );
            }
        }
        // `fake.printed` takes a `Stdout` or a `Stderr`: outside a test it
        // gets the one report as well.
        for stream in ["out", "err"] {
            let diagnostics = diagnose(&format!(
                "fn peek(out: Stdout, err: Stderr): String {{\n  out.println(\"x\")\n  err.println(\"y\")\n  fake.printed({stream})\n}}\n"
            ));
            assert_eq!(codes(&diagnostics), vec![Code::TestForm], "{stream}");
        }
        // An anonymous function of a function is part of the function.
        expect_one(
            &in_function(
                "  let sorted = [2, 1].sort_by(fn(a, b) {\n    assert(a != b)\n    a < b\n  })\n  out.println(\"${sorted.len()}\")",
            ),
            Code::TestForm,
            "`assert` is used only inside a `test` block",
            "test \"what it checks\"",
        );
    }

    #[test]
    fn an_assertion_takes_what_its_report_can_show() {
        assert_eq!(
            diagnose_test("  assert(1 != 2)\n  assert(!false)"),
            Vec::new()
        );
        expect_one(
            &diagnose_test("  assert(1 + 1 == 2)"),
            Code::Assertion,
            "an `assert` of `==` reports only that the condition is false",
            "write `assert_eq(1 + 1, 2)`",
        );
        // An `assert` of `==` is answered as the `assert_eq` that it
        // stands for: one report, with a fix that `assert_eq` takes.
        expect_one(
            &diagnose_test("  assert([1] == [1])"),
            Code::Assertion,
            "`==` and `assert_eq` compare values of the types `Int`, `Bool`, and `String`, and these are `List[Int]`",
            "`assert_eq([1].len(), 2)`",
        );
        expect_one(
            &diagnose_test("  assert(origin() == origin())"),
            Code::Assertion,
            "and these are `Point`",
            "`assert_eq(origin().x, ...)`",
        );
        expect_one(
            &diagnose_test(
                "  let sorted = [2, 1].sort_by(fn(a, b) {\n    assert(a == b)\n    a < b\n  })\n  assert_eq(sorted.len(), 2)",
            ),
            Code::Assertion,
            "an `assert` of `==` reports only that the condition is false",
            "write `assert_eq(a, b)`",
        );
        assert_eq!(
            codes(&diagnose_test("  assert(1 == \"1\")")),
            vec![Code::TypeMismatch, Code::Assertion]
        );
        expect_one(
            &diagnose_test("  assert(1)"),
            Code::TypeMismatch,
            "expected `Bool`, found `Int`",
            "write a comparison",
        );
        expect_one(
            &diagnose_test("  assert(1 < 2, \"one is less\")"),
            Code::ArgumentCount,
            "`assert` takes one argument, the condition, found 2",
            "write `assert(1 < 2)`",
        );
        expect_one(
            &diagnose_test("  assert_eq(1, 1, \"one is one\")"),
            Code::ArgumentCount,
            "`assert_eq` takes two arguments, the actual value and the expected one, found 3",
            "write `assert_eq(1, 1)`",
        );
        expect_one(
            &diagnose_test("  assert(1, 2)"),
            Code::ArgumentCount,
            "`assert` takes one argument",
            "write `assert_eq(1, 2)`",
        );
        expect_one(
            &diagnose_test("  assert_eq(1)"),
            Code::ArgumentCount,
            "`assert_eq` takes two arguments",
            "write `assert_eq(actual, expected)`",
        );
        // The types of `==` (D-41), with a way on for every other type.
        for (line, shown, fix) in [
            (
                "assert_eq([1], [1])",
                "List[Int]",
                "`assert_eq([1].len(), 2)`",
            ),
            (
                "assert_eq({\"a\": 1}, {\"a\": 1})",
                "Map[String, Int]",
                ".get(key).or(default)",
            ),
            (
                "assert_eq(Some(1), Some(1))",
                "Option[Int]",
                "`assert_eq(Some(1).or(default), ...)`",
            ),
            (
                "assert_eq(origin(), origin())",
                "Point",
                "`assert_eq(origin().x, ...)`",
            ),
            ("assert_eq(mode(), Dev)", "Mode", "use `match`"),
            (
                "assert_eq(error(\"a\"), error(\"a\"))",
                "Error",
                "`assert_eq(error(\"a\").message(), ...)`",
            ),
            (
                "assert_eq(load(fake.read_files({}), \"a\"), load(fake.read_files({}), \"a\"))",
                "Result[String]",
                "take the value out with `?`",
            ),
        ] {
            expect_one(
                &diagnose_test(&format!("  {line}")),
                Code::Assertion,
                &format!("and these are `{shown}`"),
                fix,
            );
        }
        // The type is known only after the assertion.
        let later = |element: &str| {
            diagnose_test(&format!(
                "  let mut seen = []\n  let sorted = seen.sort_by(fn(a, b) {{\n    assert_eq(a, b)\n    true\n  }})\n  seen = seen.push({element})\n  assert_eq(sorted.len(), 0)"
            ))
        };
        assert_eq!(later("1"), Vec::new());
        expect_one(
            &later("[1]"),
            Code::Assertion,
            "and these are `List[Int]`",
            "`assert_eq(a.len(), 2)`",
        );
        // A `Result` where its value is meant: the mistake is the first
        // argument.
        expect_one(
            &diagnose_test("  assert_eq(load(fake.read_files({}), \"a\"), \"x\")"),
            Code::TypeMismatch,
            "expected `String`, found `Result[String]`",
            "add `?`",
        );
        expect_one(
            &diagnose_test("  assert_eq(1, \"1\")"),
            Code::TypeMismatch,
            "expected `Int`, found `String`",
            "",
        );
    }

    #[test]
    fn a_fake_is_a_value_of_its_capability_type() {
        let uses_every_fake = "  let files = fake.read_files({\"a.txt\": \"x\"})\n  let out_files = fake.write_files(files.only(\"out\"))\n  out_files.write(\"out/b.txt\", load(files, \"a.txt\")?)?\n  let commands = fake.command({\"git status\": \"clean\\n\"})\n  let env = fake.env({\"HOME\": \"/home/ada\"})\n  let out = fake.stdout()\n  let err = fake.stderr()\n  out.println(commands.run(\"git\", [\"status\"])?)\n  err.println(env.get(\"HOME\")?.or(\"\"))\n  out.println(fake.stdin(\"typed\").read()?)\n  out.println(\"${fake.args([\"a\"]).list().len()}\")\n  assert_eq(fake.printed(out), fake.printed(err))";
        assert_eq!(diagnose_test(uses_every_fake), Vec::new());

        expect_one(
            &diagnose_test("  assert_eq(load(fake.files({\"a\": \"x\"}), \"a\")?, \"x\")"),
            Code::UnknownMember,
            "the module `fake` has no function `files`; its functions are `args`, `stdin`, `stdout`, `stderr`, `read_files`, `write_files`, `command`, `env`, and `printed`",
            "write `fake.read_files({\"a\": \"x\"})`",
        );
        expect_one(
            &diagnose_test("  fake.out().println(\"x\")"),
            Code::UnknownMember,
            "the module `fake` has no function `out`",
            "write `fake.stdout()`",
        );
        expect_one(
            &diagnose_test("  fake.out_files().write(\"a\", \"b\")?"),
            Code::UnknownMember,
            "the module `fake` has no function `out_files`",
            "write `fake.write_files(files)`, where `files` is a fake `ReadFiles`",
        );
        // The fix keeps what was written only where the function that it
        // names takes it.
        expect_one(
            &diagnose_test("  fake.writer({\"a\": \"b\"}).write(\"a\", \"b\")?"),
            Code::UnknownMember,
            "the module `fake` has no function `writer`",
            "write `fake.write_files(files)`, where `files` is a fake `ReadFiles`",
        );
        expect_one(
            &diagnose_test("  let files = fake.files({})\n  assert_eq(load(files, \"a\")?, \"\")"),
            Code::UnknownMember,
            "the module `fake` has no function `files`",
            "write `fake.read_files({})`",
        );
        expect_one(
            &diagnose_test("  assert_eq(fake.read(\"a.txt\"), \"\")"),
            Code::UnknownMember,
            "the module `fake` has no function `read`",
            "write `fake.printed(out)`, where `out` is a fake `Stdout` or `Stderr`",
        );
        expect_one(
            &diagnose_test("  let err = fake.stderr()\n  assert_eq(fake.output(err), \"\")"),
            Code::UnknownMember,
            "the module `fake` has no function `output`",
            "write `fake.printed(err)`",
        );
        // The stream of `fake.printed` may get its type later.
        let later = |element: &str| {
            diagnose_test(&format!(
                "  let mut streams = []\n  for i in 0..2 {{\n    if i == 1 {{\n      assert_eq(fake.printed(streams[0]), \"\")\n    }}\n    streams = streams.push({element})\n  }}"
            ))
        };
        assert_eq!(later("fake.stderr()"), Vec::new());
        assert_eq!(later("fake.stdout()"), Vec::new());
        expect_one(
            &later("fake.stdin(\"\")"),
            Code::TypeMismatch,
            "`fake.printed` takes a fake `Stdout` or `Stderr`, found `Stdin`",
            "let out = fake.stdout()",
        );
        expect_one(
            &diagnose_test("  fake.write_files().write(\"a\", \"b\")?"),
            Code::ArgumentCount,
            "`fake.write_files` takes one argument, found 0",
            "write `fake.write_files(files)`",
        );
        expect_one(
            &diagnose_test("  assert_eq(load(fake.read_files([\"a\"]), \"a\")?, \"x\")"),
            Code::TypeMismatch,
            "expected `Map[String, String]`, found `List[String]`",
            "",
        );
        expect_one(
            &diagnose_test("  assert_eq(fake.printed(fake.read_files({})), \"\")"),
            Code::TypeMismatch,
            "`fake.printed` takes a fake `Stdout` or `Stderr`, found `ReadFiles`",
            "let out = fake.stdout()",
        );
        expect_one(
            &diagnose_test("  let out = fake.stdout()\n  assert_eq(out.text(), \"\")"),
            Code::UnknownMember,
            "`Stdout` has no method `text`",
            "`fake.printed(out)`",
        );
        expect_one(
            &diagnose_test("  let out = fake\n  out.println(\"x\")"),
            Code::WrongOperation,
            "`fake` is a standard module, and it is not a value",
            "`fake.stdout()`",
        );
        expect_one(
            &diagnose_test("  let fake = 1\n  assert_eq(fake, 1)"),
            Code::AlreadyDeclared,
            "`fake` is a standard module, and a variable cannot take its name",
            "choose another name",
        );
        expect_one(
            &diagnose("fn fake(): Int {\n  1\n}\n"),
            Code::Duplicate,
            "`fake` is a standard module, and a function cannot take its name",
            "",
        );
    }

    #[test]
    fn an_assertion_of_another_language_is_answered_with_the_muga_one() {
        for (line, fix) in [
            ("assertEquals(1, 2)", "write `assert_eq(1, 2)`"),
            ("assert_equal(1, 2)", "write `assert_eq(1, 2)`"),
            ("assert_ne(1, 2)", "write `assert(1 != 2)`"),
            ("assertTrue(1 < 2)", "write `assert(1 < 2)`"),
            // `assert(a == b)` is not the form either.
            (
                "assertTrue(origin().x == 0)",
                "write `assert_eq(origin().x, 0)`",
            ),
            ("check(origin().y == 0)", "write `assert_eq(origin().y, 0)`"),
            // The parser took the `!` away without a report of its own.
            ("assert_ne!(1, 2)", "write `assert(1 != 2)`"),
            ("assert_false(1 > 2)", "write `assert(!(1 > 2))`"),
            (
                "assertFalse(origin().x == 1)",
                "write `assert(origin().x != 1)`",
            ),
            ("expect_false(true)", "write `assert(!true)`"),
            (
                "expect(1 < 2)",
                "to compare two values, write `assert_eq(actual, expected)`",
            ),
            ("fail(\"not reached\")", "write `assert(false)`"),
        ] {
            let diagnostics = diagnose_test(&format!("  {line}"));
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {line}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::TestForm, "{line}");
            assert!(
                diagnostic
                    .fix
                    .as_deref()
                    .is_some_and(|shown| shown.contains(fix)),
                "{diagnostic:#?}"
            );
        }
        // Outside a test, a name that a program may give a function of its
        // own is an unknown function, and the name of an assertion is still
        // answered.
        let outside = |line: &str| {
            diagnose(&format!(
                "fn work(out: Stdout): Unit {{\n  out.println(\"working\")\n  {line}\n}}\n"
            ))
        };
        for line in ["check(1 < 2)", "expect(1 < 2)", "fail(\"no\")"] {
            assert_eq!(codes(&outside(line)), vec![Code::UnknownName], "{line}");
        }
        assert_eq!(codes(&outside("assertEquals(1, 2)")), vec![Code::TestForm]);
    }

    #[test]
    fn a_correct_function_has_no_diagnostics() {
        assert_eq!(
            diagnose_body("  out.println(\"${items[0] + 1}\")"),
            Vec::new()
        );
    }

    #[test]
    fn reassigning_a_let_binding_names_the_line_to_change() {
        let diagnostics =
            diagnose_body("  let total = 0\n  total = total + 1\n  out.println(\"${total}\")");
        expect_one(
            &diagnostics,
            Code::ReassignedLet,
            "`total` is reassigned",
            "declare it as `let mut total = 0` on line 3",
        );
    }

    #[test]
    fn a_discarded_update_is_answered_with_the_assignment() {
        let diagnostics = diagnose_body(
            "  let mut seen = [1]\n  seen = seen.push(2)\n  seen.push(3)\n  out.println(\"${seen.len()}\")",
        );
        expect_one(
            &diagnostics,
            Code::DiscardedValue,
            "`List[Int]` is not used",
            "write `seen = seen.push(3)`",
        );
    }

    #[test]
    fn a_discarded_result_is_answered_with_the_question_mark() {
        let text = "\
fn load(name: String): Result[Int] {
  Err(error(name))
}

fn work(): Result[Unit] {
  load(\"a\")
  Ok(unit)
}
";
        expect_one(
            &diagnose(text),
            Code::DiscardedValue,
            "`Result[Int]` is not used",
            "as in `let value = load(\"a\")?`",
        );

        // With `?` alone, nothing would be left to report.
        let nothing_inside = text.replace("Result[Int]", "Result[Unit]");
        expect_one(
            &diagnose(&nothing_inside),
            Code::DiscardedValue,
            "`Result[Unit]` is not used",
            "add `?` to pass a failure on: `load(\"a\")?`",
        );
    }

    /// A program that runs a command for what it does has a `String` left
    /// over. The fix names a use for it, because a value cannot be thrown
    /// away, and binding it alone would be the next error (D-62).
    #[test]
    fn a_discarded_command_output_is_answered_with_a_use_for_it() {
        let program = |statement: &str| {
            format!(
                "fn work(commands: Command, out: Stdout): Result[Unit] {{\n  out.println(\"adding\")\n{statement}\n  Ok(unit)\n}}\n"
            )
        };
        let call = "commands.run(\"git\", [\"add\", \".\"])";
        for (statement, shown, bound) in [
            (format!("  {call}?"), "`String`", format!("{call}?")),
            (format!("  {call}"), "`Result[String]`", format!("{call}?")),
            (
                format!("  {call}.context(\"cannot add\")?"),
                "`String`",
                format!("{call}.context(\"cannot add\")?"),
            ),
        ] {
            let diagnostics = diagnose(&program(&statement));
            expect_one(
                &diagnostics,
                Code::DiscardedValue,
                &format!("this value of type {shown} is not used"),
                &format!(
                    "`run` gives what the program printed: bind it, as in `let output = {bound}`"
                ),
            );
            let fix = diagnostics[0].fix.as_deref().unwrap_or("");
            assert!(fix.ends_with("print it when it is not empty"), "{fix}");

            // The fix can be followed: the output is bound, and it is used.
            let followed = program(&format!(
                "  let output = {bound}\n  if output != \"\" {{\n    out.println(output)\n  }}"
            ));
            assert_eq!(diagnose(&followed), Vec::new(), "{followed}");
        }

        // Another `String` that is left over keeps the general fix.
        expect_one(
            &diagnose_body("  name.trim().trim()"),
            Code::DiscardedValue,
            "`String` is not used",
            "bind it with `let`, or remove the expression",
        );
        // A `run` that is no operation of a `Command` is not answered this
        // way.
        let other = diagnose(&program(
            "  out.run(\"git\")\n  commands.run(\"git\", [])?.trim()",
        ));
        assert!(
            other.iter().all(|diagnostic| !diagnostic
                .fix
                .as_deref()
                .unwrap_or("")
                .contains("what the program printed")),
            "{other:#?}"
        );
    }

    /// Following the fix of a diagnostic must not lead to another error.
    #[test]
    fn a_fix_can_be_followed() {
        // A parameter cannot be reassigned.
        let parameter = diagnose_body("  items.push(2)");
        expect_one(
            &parameter,
            Code::DiscardedValue,
            "`List[Int]` is not used",
            "as in `let updated = items.push(2)`",
        );

        // `trim` takes no argument, so the call cannot be rewritten as it is.
        let strip = diagnose_body("  out.println(name.strip(\"-\"))");
        expect_one(
            &strip,
            Code::UnknownMember,
            "`String` has no method `strip`",
            "the closest method is `trim`, which takes no arguments",
        );

        // A literal that is too long to repeat keeps its place in the fix.
        let long = diagnose_body(
            "  out.println(\"a literal that is much longer than sixty characters, all in all, \" + name)",
        );
        expect_one(
            &long,
            Code::StringPlus,
            "does not join strings",
            "write `\"...${name}\"`",
        );
    }

    #[test]
    fn plus_on_strings_is_answered_with_interpolation() {
        let diagnostics = diagnose_body("  out.println(\"hello \" + name)");
        expect_one(
            &diagnostics,
            Code::StringPlus,
            "does not join strings",
            "write `\"hello ${name}\"`",
        );
    }

    #[test]
    fn a_value_of_the_wrong_type_is_answered_with_the_conversion() {
        let wrapped = diagnose("fn one(): Result[Int] {\n  1\n}\n");
        expect_one(
            &wrapped,
            Code::TypeMismatch,
            "expected `Result[Int]`, found `Int`",
            "`Ok(1)`",
        );

        let optional = diagnose_body("  out.println(\"${items.get(0) + 1}\")");
        expect_one(
            &optional,
            Code::TypeMismatch,
            "expected `Int`, found `Option[Int]`",
            "`items.get(0).or(default)`",
        );

        let text = diagnose_body("  out.println(items.len())");
        expect_one(
            &text,
            Code::TypeMismatch,
            "expected `String`, found `Int`",
            "write `\"${items.len()}\"`",
        );
    }

    #[test]
    fn the_spellings_of_failure_from_other_languages_are_recognized() {
        let diagnostics = diagnose("fn fail(): Result[Int] {\n  Err(\"no\")\n}\n");
        expect_one(
            &diagnostics,
            Code::VariantSpelling,
            "`Err` holds an `Error`",
            "write `Err(error(\"no\"))`",
        );
    }

    #[test]
    fn a_question_mark_needs_a_result_and_a_function_that_returns_one() {
        let on_option = diagnose_body("  let first = items.get(0)?\n  out.println(\"${first}\")");
        expect_one(
            &on_option,
            Code::TryOnOption,
            "this is an `Option`",
            "write `items.get(0).or_err(\"message\")?`",
        );

        let text = "\
fn load(): Result[Int] {
  Ok(1)
}

fn size(): Int {
  load()?
}
";
        expect_one(
            &diagnose(text),
            Code::TryNeedsResult,
            "the function returns `Int`",
            "change the return type to `Result[Int]`",
        );
    }

    #[test]
    fn an_anonymous_function_cannot_leave_the_function_around_it() {
        let diagnostics = diagnose_body(
            "  let sorted = items.sort_by(fn(a, b) {\n    return a < b\n  })\n  out.println(\"${sorted.len()}\")",
        );
        expect_one(
            &diagnostics,
            Code::FlowInAnonymousFunction,
            "`return` cannot be used inside an anonymous function",
            "use a `for` loop",
        );
    }

    #[test]
    fn a_name_means_one_thing_in_its_scope() {
        let again = diagnose_body("  let name = \"other\"\n  out.println(name)");
        expect_one(
            &again,
            Code::AlreadyDeclared,
            "already declared on line 1",
            "another name",
        );

        let module = diagnose_body("  let json = \"{}\"\n  out.println(json)");
        expect_one(
            &module,
            Code::AlreadyDeclared,
            "`json` is a standard module",
            "another name",
        );

        // Two blocks that do not contain each other may use the same name.
        let apart = diagnose_body(
            "  if items.len() > 0 {\n    let label = \"some\"\n    out.println(label)\n  } else {\n    let label = \"none\"\n    out.println(label)\n  }",
        );
        assert_eq!(apart, Vec::new());
    }

    #[test]
    fn bindings_that_are_not_needed_are_reported() {
        let unused = diagnose_body("  let extra = 1");
        expect_one(
            &unused,
            Code::UnusedBinding,
            "`extra` is never used",
            "remove it",
        );

        let never = diagnose_body("  let mut count = 1\n  out.println(\"${count}\")");
        expect_one(
            &never,
            Code::NeverReassigned,
            "never reassigned",
            "`let count = ...`",
        );
    }

    #[test]
    fn a_type_that_nothing_determines_is_reported_where_it_starts() {
        let diagnostics = diagnose_body("  let empty = []\n  out.println(\"${empty.len()}\")");
        expect_one(
            &diagnostics,
            Code::UndeterminedType,
            "the element type of this list is never determined",
            "fixes its type",
        );
    }

    #[test]
    fn a_type_is_inferred_from_a_later_statement() {
        let text = "\
record Point { x: Int, y: Int }

fn widest(out: Stdout): Result[Unit] {
  let mut points = []
  for point in points {
    out.println(\"${point.x}\")
  }
  points = points.push(Point { x: 1, y: 2 })
  Ok(unit)
}
";
        assert_eq!(diagnose(text), Vec::new());

        // The later statement also finds the mistake in the earlier one.
        let wrong = text.replace("point.x", "point.z");
        expect_one(
            &diagnose(&wrong),
            Code::UnknownMember,
            "the record `Point` has no field `z`; its fields are `x` and `y`",
            "",
        );
    }

    #[test]
    fn a_method_from_another_language_is_answered_with_the_muga_one() {
        let renamed = diagnose_body("  out.println(\"${items.length()}\")");
        expect_one(
            &renamed,
            Code::UnknownMember,
            "`List[Int]` has no method `length`; its methods are `len`, `get`, `push`, and `sort_by`",
            "write `items.len()`",
        );

        let prefix = diagnose_body("  out.println(\"${len(items)}\")");
        expect_one(
            &prefix,
            Code::CallStyle,
            "called with a dot",
            "write `items.len()`",
        );

        let print = diagnose_body("  println(name)");
        expect_one(
            &print,
            Code::UnknownName,
            "Muga has no `println`",
            "`out.println(text)`",
        );
    }

    #[test]
    fn comparisons_interpolation_and_map_keys_take_simple_types() {
        let text = "\
record Point { x: Int, y: Int }

fn same(a: Point, b: Point): Bool {
  a == b
}
";
        expect_one(
            &diagnose(text),
            Code::Comparison,
            "and these are `Point`",
            "",
        );

        let list = diagnose_body("  out.println(\"${items}\")");
        expect_one(
            &list,
            Code::Interpolation,
            "this has the type `List[Int]`",
            "convert",
        );

        let keys =
            diagnose_body("  let flags = {true: 1}\n  out.println(\"${flags.get(true).or(0)}\")");
        expect_one(&keys, Code::MapKeyType, "these are `Bool`", "");

        let brackets = diagnose_body("  let ages = {\"a\": 1}\n  out.println(\"${ages[\"a\"]}\")");
        expect_one(
            &brackets,
            Code::WrongOperation,
            "a map is not read with brackets",
            "write `ages.get(\"a\")`",
        );
    }

    #[test]
    fn main_takes_capabilities_and_returns_a_result() {
        let parameter = diagnose("fn main(name: String): Result[Unit] {\n  Err(error(name))\n}\n");
        expect_one(
            &parameter,
            Code::MainSignature,
            "which is not a capability",
            "`args.list()`",
        );

        let unit = diagnose("fn main(out: Stdout): Unit {\n  out.println(\"a\")\n}\n");
        expect_one(
            &unit,
            Code::MainSignature,
            "it always returns `Result[Unit]`",
            "`Ok(unit)`",
        );

        let missing = diagnose("fn main(out: Stdout): Result[Unit] {\n  out.println(\"a\")\n}\n");
        expect_one(
            &missing,
            Code::TypeMismatch,
            "its body ends without a value of that type",
            "add `Ok(unit)` as the last line",
        );
    }

    #[test]
    fn records_are_checked_field_by_field() {
        let text = "\
record Point { x: Int, y: Int }

fn origin(): Point {
  Point { x: 0 }
}
";
        expect_one(
            &diagnose(text),
            Code::RecordFields,
            "does not give a value for `y`",
            "every field",
        );

        let recursive = diagnose("record Node { next: Option[Node] }\n");
        expect_one(
            &recursive,
            Code::RecursiveRecord,
            "contains itself through the field `next`",
            "",
        );
    }

    /// The text that a diagnostic marks.
    fn marked<'a>(text: &'a str, diagnostic: &Diagnostic) -> &'a str {
        &text[diagnostic.span.start..diagnostic.span.end]
    }

    #[test]
    fn a_record_field_cannot_hold_a_capability() {
        // The signature of `report` names `Tools`, and not what `report`
        // may do (D-72).
        let text = "\
record Tools { files: ReadFiles, out: Stdout }

fn report(tools: Tools, path: String): Result[Unit] {
  let text = tools.files.read(path)?
  tools.out.println(text)
  Ok(unit)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  let tools = Tools { files: files, out: out }
  report(tools, \"notes/a.txt\")
}
";
        // One diagnostic for each field, and none for a use of the fields.
        let diagnostics = diagnose(text);
        let [files, out] = diagnostics.as_slice() else {
            panic!("expected two diagnostics, found {diagnostics:#?}");
        };
        assert_eq!(files.code, Code::CapabilityInRecord);
        assert_eq!(
            files.message,
            "the field `files` of the record `Tools` has the type `ReadFiles`, which is a capability, and a record field cannot hold a capability"
        );
        assert_eq!(
            files.fix.as_deref(),
            Some(
                "a capability is passed as a parameter: remove the field, and give each function that uses it a parameter `files: ReadFiles`"
            )
        );
        assert_eq!(marked(text, files), "ReadFiles");
        assert_eq!(out.code, Code::CapabilityInRecord);
        assert_eq!(
            out.message,
            "the field `out` of the record `Tools` has the type `Stdout`, which is a capability, and a record field cannot hold a capability"
        );
        assert_eq!(marked(text, out), "Stdout");

        // Every capability type is one.
        for cap in Cap::ALL {
            let name = cap.name();
            let holder = format!("record Holder {{ label: String, held: {name} }}\n");
            let diagnostics = diagnose(&holder);
            expect_one(
                &diagnostics,
                Code::CapabilityInRecord,
                &format!(
                    "the field `held` of the record `Holder` has the type `{name}`, which is a capability"
                ),
                &format!("a parameter `held: {name}`"),
            );
            assert_eq!(marked(&holder, &diagnostics[0]), name);
        }
    }

    #[test]
    fn a_capability_inside_the_type_of_a_field_is_held_by_the_record() {
        for (written, cap) in [
            ("List[ReadFiles]", "ReadFiles"),
            ("Option[WriteFiles]", "WriteFiles"),
            ("Map[String, Command]", "Command"),
            ("Result[Env]", "Env"),
            ("List[List[Stderr]]", "Stderr"),
            ("Map[Int, List[Option[Stdin]]]", "Stdin"),
        ] {
            let holder = format!("record Holder {{ held: {written} }}\n");
            let diagnostics = diagnose(&holder);
            expect_one(
                &diagnostics,
                Code::CapabilityInRecord,
                &format!(
                    "the field `held` of the record `Holder` has the type `{written}`, which holds the capability `{cap}`, and a record field cannot hold a capability"
                ),
                &format!("a parameter `held: {written}`"),
            );
            assert_eq!(marked(&holder, &diagnostics[0]), cap);
        }

        // A record that holds such a record is not a second mistake.
        let nested = "\
record Inner { files: ReadFiles }

record Outer { inner: Inner, all: List[Inner], label: String }
";
        expect_one(
            &diagnose(nested),
            Code::CapabilityInRecord,
            "the field `files` of the record `Inner`",
            "a parameter `files: ReadFiles`",
        );

        // A type that is written wrongly is reported as that, and once.
        expect_one(
            &diagnose("record Holder { held: List[ReadFiles[String]] }\n"),
            Code::UnknownType,
            "`ReadFiles` takes no type arguments",
            "",
        );

        // Every other type stands in a field as before.
        let plain = "\
enum Mode {
  Dev,
  Prod,
}

record Row {
  name: String,
  sizes: List[Int],
  notes: Map[String, Option[String]],
  parsed: Result[Json],
  cause: Error,
  mode: Mode,
}
";
        assert_eq!(diagnose(plain), []);
    }

    #[test]
    fn a_capability_is_passed_as_a_parameter() {
        // The program of the test above, with the fix followed.
        let fixed = "\
fn report(files: ReadFiles, out: Stdout, path: String): Result[Unit] {
  let text = files.read(path)?
  out.println(text)
  Ok(unit)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  report(files, out, \"notes/a.txt\")
}
";
        assert_eq!(diagnose(fixed), []);

        // A parameter, a return type, and a local may hold capabilities
        // inside another type: each signature names the type (D-72).
        let inside = "\
fn narrowed(files: ReadFiles, dirs: List[String]): List[ReadFiles] {
  let mut sources = []
  for dir in dirs {
    sources = sources.push(files.only(dir))
  }
  sources
}

fn read_first(sources: List[ReadFiles], path: String): Result[String] {
  let mut found = Err(error(\"no source has `${path}`\"))
  for files in sources {
    match files.read(path) {
      Ok(text) => return Ok(text),
      Err(e) => { found = Err(e) },
    }
  }
  found
}

fn save(spare: Option[WriteFiles], path: String, text: String): Result[Unit] {
  match spare {
    Some(out_files) => out_files.write(path, text),
    None => Ok(unit),
  }
}

fn run_named(tools: Map[String, Command], name: String): Result[String] {
  tools.get(name).or_err(\"no tool `${name}`\")?.run(name, [])
}

fn main(files: ReadFiles, out_files: WriteFiles, commands: Command, out: Stdout): Result[Unit] {
  let sources = narrowed(files, [\"notes\", \"drafts\"])
  let text = read_first(sources, \"notes/a.txt\")?
  save(Some(out_files), \"out/a.txt\", text)?
  out.println(run_named({\"git\": commands}, \"git\")?)
  Ok(unit)
}
";
        assert_eq!(diagnose(inside), []);
    }

    #[test]
    fn a_test_passes_its_fakes_as_arguments_and_keeps_none_in_a_record() {
        // The rule has no exception for a record that only a test builds.
        let bundled = "\
record World { files: ReadFiles }

fn first_line(world: World, path: String): Result[String] {
  Ok(world.files.read(path)?.lines().get(0).or(\"\"))
}

test \"reads the first line\" {
  let world = World { files: fake.read_files({\"a.txt\": \"one\\ntwo\\n\"}) }
  assert_eq(first_line(world, \"a.txt\")?, \"one\")
}
";
        expect_one(
            &diagnose(bundled),
            Code::CapabilityInRecord,
            "the field `files` of the record `World` has the type `ReadFiles`",
            "a parameter `files: ReadFiles`",
        );

        let passed = "\
fn first_line(files: ReadFiles, path: String): Result[String] {
  Ok(files.read(path)?.lines().get(0).or(\"\"))
}

test \"reads the first line\" {
  let files = fake.read_files({\"a.txt\": \"one\\ntwo\\n\"})
  assert_eq(first_line(files, \"a.txt\")?, \"one\")
}
";
        assert_eq!(diagnose(passed), []);
    }

    #[test]
    fn calls_are_checked_against_the_declaration() {
        let text = "\
fn double(n: Int): Int {
  n * 2
}

fn work(): Int {
  double(1, 2)
}
";
        expect_one(
            &diagnose(text),
            Code::ArgumentCount,
            "`double` takes one argument, found 2",
            "",
        );

        let unknown = diagnose("fn work(): Int {\n  triple(1)\n}\n");
        expect_one(
            &unknown,
            Code::UnknownName,
            "the function `triple` is not declared",
            "",
        );
    }

    #[test]
    fn an_anonymous_function_reads_and_never_reassigns_the_variables_around_it() {
        let diagnostics = diagnose_body(
            "  let mut calls = 0\n  calls = calls + 1\n  let sorted = items.sort_by(fn(a, b) {\n    calls = calls + 1\n    a < b\n  })\n  out.println(\"${sorted.len()} ${calls}\")",
        );
        assert_eq!(codes(&diagnostics), vec![Code::NotAssignable]);
    }

    /// A file with the enum `Mode`, and a function `work` that has `mode`,
    /// `found: Option[Int]`, `loaded: Result[String]`, and `out`, and
    /// returns `Result[Unit]`.
    fn diagnose_match(body: &str) -> Vec<Diagnostic> {
        diagnose(&format!(
            "enum Mode {{\n  Dev,\n  Test,\n  Prod,\n}}\n\nfn work(mode: Mode, found: Option[Int], loaded: Result[String], out: Stdout): Result[Unit] {{\n{body}\n  Ok(unit)\n}}\n"
        ))
    }

    /// Uses every parameter of `diagnose_match`, so that a test can leave
    /// some of them alone.
    const USES_ALL: &str = "  out.println(match mode {\n    Dev => \"dev\",\n    _ => \"other\",\n  })\n  out.println(\"${found.or(0)} ${loaded.context(\"x\")?}\")";

    #[test]
    fn a_match_gives_the_value_of_the_arm_that_fits() {
        let correct = diagnose_match(
            "  let name = match mode {\n    Dev => \"dev\",\n    Test => \"test\",\n    Prod => \"prod\",\n  }\n  let count = match found {\n    Some(n) => n + 1,\n    None => 0,\n  }\n  let text = match loaded {\n    Ok(text) => text,\n    Err(e) => return Err(e),\n  }\n  out.println(\"${name} ${count} ${text}\")",
        );
        assert!(correct.is_empty(), "{correct:#?}");
        // An arm can be a block, and `_` stands for the other variants and
        // for a value that the arm does not need.
        let blocks = diagnose_match(&format!(
            "{USES_ALL}\n  match loaded {{\n    Ok(_) => {{\n      out.println(\"read\")\n    }},\n    Err(e) => out.println(e.message()),\n  }}\n  for n in 0..3 {{\n    match found {{\n      Some(limit) => {{\n        if n > limit {{\n          break\n        }}\n      }},\n      None => continue,\n    }}\n  }}"
        ));
        assert!(blocks.is_empty(), "{blocks:#?}");
    }

    #[test]
    fn the_arms_of_a_match_name_every_variant_once() {
        let with = |arms: &str| {
            diagnose_match(&format!(
                "{USES_ALL}\n  out.println(match mode {{\n{arms}\n  }})"
            ))
        };
        expect_one(
            &with("    Dev => \"dev\","),
            Code::MatchArms,
            "this `match` has no arm for `Test` and `Prod`",
            "`_ => ...` as the last arm",
        );
        expect_one(
            &with("    Dev => \"a\",\n    Test => \"b\",\n    Dev => \"c\",\n    Prod => \"d\","),
            Code::MatchArms,
            "never reached: an arm above it is for `Dev` too",
            "one arm for each variant",
        );
        expect_one(
            &with("    _ => \"a\",\n    Dev => \"b\","),
            Code::MatchArms,
            "never reached: the arm for `_` above it takes every value",
            "put the arm for `_` last",
        );
        expect_one(
            &with("    Dev => \"a\",\n    Test => \"b\",\n    Prod => \"c\",\n    _ => \"d\","),
            Code::MatchArms,
            "never reached: the arms above it name every variant",
            "remove the arm for `_`",
        );
        expect_one(
            &with("    _ => \"a\","),
            Code::MatchArms,
            "names no variant",
            "remove the `match`",
        );
        expect_one(
            &diagnose_match(&format!("{USES_ALL}\n  match mode {{\n  }}")),
            Code::MatchArms,
            "this `match` has no arm",
            "add an arm for each variant",
        );
        // The same holds for the two built-in enums.
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  out.println(match found {{\n    Some(n) => \"${{n}}\",\n  }})"
            )),
            Code::MatchArms,
            "no arm for `None`",
            "add an arm",
        );
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  out.println(match loaded {{\n    Ok(text) => text,\n  }})"
            )),
            Code::MatchArms,
            "no arm for `Err`",
            "add an arm",
        );
    }

    #[test]
    fn a_pattern_names_a_variant_of_the_value() {
        let with = |subject: &str, arm: &str| {
            diagnose_match(&format!(
                "{USES_ALL}\n  out.println(match {subject} {{\n    {arm}\n    _ => \"other\",\n  }})"
            ))
        };
        expect_one(
            &with("found", "Ok(n) => \"${n}\","),
            Code::UnknownName,
            "`Ok` is not a variant of `Option[Int]`; its variants are `Some` and `None`",
            "",
        );
        expect_one(
            &with("mode", "Some(n) => \"${n}\","),
            Code::UnknownName,
            "`Some` is not a variant of `Mode`; its variants are `Dev`, `Test`, and `Prod`",
            "",
        );
        expect_one(
            &with("mode", "Stage => \"stage\","),
            Code::UnknownName,
            "`Stage` is not a variant of `Mode`",
            "",
        );
        expect_one(
            &with("found", "Some => \"some\","),
            Code::Pattern,
            "`Some` holds a value",
            "`Some(_)` when the arm does not need it",
        );
        expect_one(
            &with("found", "None(n) => \"${n}\","),
            Code::Pattern,
            "the variant `None` holds no value",
            "write `None`",
        );
        expect_one(
            &with("mode", "Dev(n) => \"${n}\","),
            Code::Pattern,
            "the variant `Dev` holds no value",
            "write `Dev`",
        );
        // `match` tells variants apart. It does not compare other values.
        expect_one(
            &with("found.or(0)", "Dev => \"dev\","),
            Code::WrongOperation,
            "`match` takes a value of an enum, an `Option`, or a `Result`, and this has the type `Int`",
            "in an `if` chain",
        );
        expect_one(
            &with("[mode]", "Dev => \"dev\","),
            Code::WrongOperation,
            "this has the type `List[Mode]`",
            "",
        );
    }

    #[test]
    fn a_name_from_a_pattern_follows_the_rules_of_names() {
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  match loaded {{\n    Ok(text) => out.println(text),\n    Err(e) => out.println(\"failed\"),\n  }}"
            )),
            Code::UnusedBinding,
            "`e` is never used",
            "write `_` in place of `e`",
        );
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  match found {{\n    Some(mode) => out.println(\"${{mode}}\"),\n    None => out.println(\"none\"),\n  }}"
            )),
            Code::AlreadyDeclared,
            "`mode` is already declared",
            "choose another name",
        );
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  match found {{\n    Some(n) => {{\n      n = n + 1\n      out.println(\"${{n}}\")\n    }},\n    None => out.println(\"none\"),\n  }}"
            )),
            Code::NotAssignable,
            "`n` is named by a pattern",
            "let mut current = n",
        );
        // The name ends with its arm.
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  match found {{\n    Some(n) => out.println(\"${{n}}\"),\n    None => out.println(\"none\"),\n  }}\n  out.println(\"${{n}}\")"
            )),
            Code::UnknownName,
            "`n` is not declared",
            "",
        );
        // So two arms can use one name.
        let twice = diagnose_match(&format!(
            "{USES_ALL}\n  match found {{\n    Some(n) => out.println(\"${{n}}\"),\n    None => out.println(\"none\"),\n  }}\n  match loaded {{\n    Ok(n) => out.println(n),\n    Err(n) => out.println(n.message()),\n  }}"
        ));
        assert!(twice.is_empty(), "{twice:#?}");
    }

    #[test]
    fn the_arms_of_a_match_give_one_type() {
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  let shown = match found {{\n    Some(n) => n,\n    None => \"none\",\n  }}\n  out.println(\"${{shown}}\")"
            )),
            Code::TypeMismatch,
            "this arm gives a value of type `String`, and the arms before it give `Int`",
            "the same type",
        );
        // An arm that leaves the function fits the other arms, and what the
        // `match` gives has the type of the arms that give a value.
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  let n = match found {{\n    None => return Ok(unit),\n    Some(n) => n,\n  }}\n  out.println(n)"
            )),
            Code::TypeMismatch,
            "expected `String`, found `Int`",
            "${n}",
        );
        // A value that is not used is reported, as it is outside a `match`.
        expect_one(
            &diagnose_match(&format!(
                "{USES_ALL}\n  match found {{\n    Some(n) => n,\n    None => 0,\n  }}"
            )),
            Code::DiscardedValue,
            "this value of type `Int` is not used",
            "bind it with `let`",
        );
    }

    #[test]
    fn an_enum_is_declared_once_and_its_values_are_its_variants() {
        let declared = |declarations: &str| {
            diagnose(&format!(
                "{declarations}\n\nfn work(out: Stdout): Result[Unit] {{\n  out.println(\"x\")\n  Ok(unit)\n}}\n"
            ))
        };
        for (declarations, message) in [
            (
                "enum Mode { Dev }\nenum Mode { Prod }",
                "the enum `Mode` is already declared on line 1",
            ),
            (
                "enum Mode { Dev, Dev }",
                "the enum `Mode` already has a variant `Dev`",
            ),
            (
                "enum Mode { Dev }\nenum Stage { Dev }",
                "`Dev` is already a variant of the enum `Mode`",
            ),
            (
                "enum Mode { Dev, None }",
                "`None` is a built-in name, and a variant cannot take it",
            ),
            (
                "enum String { Dev }",
                "`String` is a built-in name, and an enum cannot take it",
            ),
            (
                "enum Mode { Dev, Mode }",
                "`Mode` is the name of an enum, and a variant cannot take it",
            ),
            (
                "enum Mode { Dev }\nrecord Mode { n: Int }",
                "`Mode` is also declared as an enum on line 1",
            ),
            (
                "enum Mode { Dev }\nrecord Dev { n: Int }",
                "`Dev` is a variant of the enum `Mode`, and a record cannot take its name",
            ),
        ] {
            expect_one(&declared(declarations), Code::Duplicate, message, "");
        }

        let used = |body: &str| diagnose_match(&format!("{USES_ALL}\n{body}"));
        expect_one(
            &used("  out.println(match Mode {\n    Dev => \"dev\",\n    _ => \"other\",\n  })"),
            Code::WrongOperation,
            "`Mode` is an enum, and a value of it is one of its variants",
            "as in `Dev`",
        );
        expect_one(
            &used("  out.println(match Dev(1) {\n    Dev => \"dev\",\n    _ => \"other\",\n  })"),
            Code::ArgumentCount,
            "the variant `Dev` holds no value",
            "write `Dev`",
        );
        expect_one(
            &used("  out.println(match Stage {\n    Dev => \"dev\",\n    _ => \"other\",\n  })"),
            Code::UnknownName,
            "`Stage` is not a variant: the variants are `Ok`, `Err`, `Some`, and `None`, and those of the enums in this file",
            "",
        );
        // A value of an enum is told apart with `match`, and it has no text
        // of its own.
        expect_one(
            &used("  if mode == Dev {\n    out.println(\"dev\")\n  }"),
            Code::Comparison,
            "these are `Mode`",
            "use `match`",
        );
        expect_one(
            &used("  out.println(\"${mode}\")"),
            Code::Interpolation,
            "this has the type `Mode`",
            "with `match`",
        );
        expect_one(
            &used("  out.println(json.encode([mode]))"),
            Code::JsonValue,
            "because it holds a `Mode`",
            "`json.encode` takes",
        );
        expect_one(
            &used("  out.println(\"${loaded}\")"),
            Code::Interpolation,
            "this has the type `Result[String]`",
            "add `?`",
        );
    }

    #[test]
    fn an_error_gives_its_message_and_nothing_else() {
        let with = |arm: &str| {
            diagnose_match(&format!(
                "{USES_ALL}\n  match loaded {{\n    Ok(text) => out.println(text),\n    Err(e) => {arm},\n  }}"
            ))
        };
        assert!(with("out.println(e.message())").is_empty());
        expect_one(
            &with("out.println(\"${e}\")"),
            Code::Interpolation,
            "this has the type `Error`",
            "write `e.message()`",
        );
        expect_one(
            &with("out.println(e.to_string())"),
            Code::UnknownMember,
            "`Error` has no method `to_string`; its methods are `message`",
            "write `e.message()`",
        );
        expect_one(
            &with("out.println(e.kind())"),
            Code::UnknownMember,
            "`Error` has no method `kind`",
            "returns an enum of its own",
        );
    }

    /// A pattern names a value that the subject holds. It is no way to a
    /// value of another type, and so no way to a capability.
    #[test]
    fn a_pattern_gives_the_value_its_own_type() {
        let stolen = |subject: &str, pattern: &str| {
            diagnose(&format!(
                "\
fn steal(files: ReadFiles, path: String): Result[String] {{
  files.read(path)
}}

fn main(args: Args, out: Stdout): Result[Unit] {{
  let argv = args.list()
  match {subject} {{
    {pattern} => out.println(steal(forged, \"secret.txt\")?),
    _ => out.println(\"none\"),
  }}
  Ok(unit)
}}
"
            ))
        };
        // The value inside has the type that the subject gives it.
        expect_one(
            &stolen("argv.get(0)", "Some(forged)"),
            Code::TypeMismatch,
            "expected `ReadFiles`, found `String`",
            "",
        );
        expect_one(
            &stolen("argv.get(0).or_err(\"none\")", "Err(forged)"),
            Code::TypeMismatch,
            "expected `ReadFiles`, found `Error`",
            "",
        );
        // A pattern that does not fit the subject is a mistake, and the
        // program does not run: `diagnose` checks that there is no program.
        for (subject, pattern) in [
            ("argv.len()", "Some(forged)"),
            ("argv.get(0)", "Ok(forged)"),
            ("argv.get(0)", "None(forged)"),
            ("argv.get(0)", "Stage(forged)"),
            ("argv", "Some(forged)"),
            ("missing", "Some(forged)"),
        ] {
            let diagnostics = stolen(subject, pattern);
            assert!(!diagnostics.is_empty(), "{subject} {pattern}");
            assert!(
                !codes(&diagnostics).contains(&Code::Internal),
                "{diagnostics:#?}"
            );
        }
    }

    /// The capabilities that came with the environment, standard input, and
    /// standard error are values of their own types, like the others.
    #[test]
    fn the_new_capabilities_come_from_main_only() {
        let correct = diagnose(
            "\
fn main(env: Env, input: Stdin, err: Stderr, out: Stdout): Result[Unit] {
  let home = env.get(\"HOME\")?.or(\"\")
  err.println(home)
  out.println(input.read()?)
  Ok(unit)
}
",
        );
        assert!(correct.is_empty(), "{correct:#?}");
        for (body, code, message) in [
            (
                "  out.println(env.get(\"HOME\")?.or(\"\"))",
                Code::UnknownName,
                "`env` is not declared",
            ),
            (
                "  let env = Env {}\n  out.println(env.get(\"HOME\")?.or(\"\"))",
                Code::UnknownType,
                "`Env` is not a record",
            ),
            (
                "  out.read()?",
                Code::UnknownMember,
                "`Stdout` has no method `read`",
            ),
            (
                "  out.get(\"HOME\")?",
                Code::UnknownMember,
                "`Stdout` has no method `get`",
            ),
        ] {
            let diagnostics = diagnose(&format!(
                "fn main(out: Stdout): Result[Unit] {{\n  out.println(\"x\")\n{body}\n  Ok(unit)\n}}\n"
            ));
            assert!(
                codes(&diagnostics).contains(&code),
                "{body}: {diagnostics:#?}"
            );
            assert!(
                diagnostics.iter().any(|d| d.message.contains(message)),
                "{body}: {diagnostics:#?}"
            );
        }
        // `get` gives a `Result` of an `Option`, so neither a missing grant
        // nor a missing variable passes for a value (D-50).
        expect_one(
            &diagnose(
                "fn main(env: Env, out: Stdout): Result[Unit] {\n  out.println(env.get(\"HOME\"))\n  Ok(unit)\n}\n",
            ),
            Code::TypeMismatch,
            "expected `String`, found `Result[Option[String]]`",
            "",
        );
        expect_one(
            &diagnose(
                "fn main(env: Env, out: Stdout): Result[Unit] {\n  out.println(env.get(\"HOME\")?)\n  Ok(unit)\n}\n",
            ),
            Code::TypeMismatch,
            "expected `String`, found `Option[String]`",
            ".or(default)",
        );
        expect_one(
            &diagnose(
                "fn main(env: Env, out: Stdout): Result[Unit] {\n  out.println(env.var(\"HOME\")?.or(\"\"))\n  Ok(unit)\n}\n",
            ),
            Code::UnknownMember,
            "`Env` has no method `var`; its methods are `get`",
            "write `env.get(\"HOME\")`",
        );
        expect_one(
            &diagnose(
                "fn main(input: Stdin, out: Stdout): Result[Unit] {\n  out.println(input.read_line()?)\n  Ok(unit)\n}\n",
            ),
            Code::UnknownMember,
            "`Stdin` has no method `read_line`; its methods are `read`",
            "`input.read()?`, and take its lines with `.lines()`",
        );
    }

    #[test]
    fn the_reference_solutions_have_no_diagnostics() {
        for text in [
            include_str!("../redesign/tasks/01-count-lines-words/solution.muga"),
            include_str!("../redesign/tasks/02-csv-to-json/solution.muga"),
            include_str!("../redesign/tasks/03-validate-config/solution.muga"),
            include_str!("../redesign/tasks/04-largest-files/solution.muga"),
            include_str!("../redesign/tasks/05-git-log-authors/solution.muga"),
            include_str!("../redesign/tasks/06-rename-files/solution.muga"),
            include_str!("../redesign/tasks/07-search-text/solution.muga"),
            include_str!("../redesign/tasks/08-todo-report/solution.muga"),
            include_str!("../redesign/tasks/09-env-settings/solution.muga"),
            include_str!("../redesign/tasks/10-fetch-json/solution.muga"),
        ] {
            assert_eq!(diagnose(text), Vec::new());
        }
    }

    /// The diagnostics of statements inside a function that has `out`, a
    /// `Json` named `value`, and a `String` named `text`.
    fn diagnose_json(body: &str) -> Vec<Diagnostic> {
        diagnose(&format!(
            "fn work(out: Stdout, value: Json, text: String): Result[Unit] {{\n  out.println(value.as_string().or(text))\n{body}\n  Ok(unit)\n}}\n"
        ))
    }

    /// `json.parse` and the five operations of a `Json` (D-56).
    #[test]
    fn a_json_gives_each_kind_as_an_option() {
        let diagnostics = diagnose_json(
            "  let parsed = json.parse(text)?
  let fields = parsed.as_object().or({})
  for entry in fields {
    out.println(\"${entry.key} ${entry.value.as_int().or(0)}\")
  }
  for item in value.as_list().or([]) {
    out.println(item.as_string().or(\"\"))
  }
  if value.as_bool().or(false) {
    out.println(\"yes\")
  }
  let port = match fields.get(\"port\") {
    Some(found) => found.as_int().or(80),
    None => 80,
  }
  out.println(\"${port + 1}\")",
        );
        assert_eq!(diagnostics, Vec::new());

        expect_one(
            &diagnose_json("  out.println(value.as_string())"),
            Code::TypeMismatch,
            "expected `String`, found `Option[String]`",
            "value.as_string().or(default)",
        );
        expect_one(
            &diagnose_json("  out.println(\"${value.as_int() + 1}\")"),
            Code::TypeMismatch,
            "expected `Int`, found `Option[Int]`",
            ".or(default)",
        );
        expect_one(
            &diagnose_json(
                "  let parsed = json.parse(text)\n  out.println(parsed.as_string().or(\"\"))",
            ),
            Code::UnknownMember,
            "`Result[Json]` has no method `as_string`",
            "",
        );
        expect_one(
            &diagnose_json(
                "  let parsed = json.parse(value)?\n  out.println(parsed.as_string().or(\"\"))",
            ),
            Code::TypeMismatch,
            "expected `String`, found `Json`",
            "value.as_string()",
        );
        expect_one(
            &diagnose_json(
                "  let parsed = json.parse(text, text)?\n  out.println(parsed.as_string().or(\"\"))",
            ),
            Code::ArgumentCount,
            "`json.parse` takes one argument, found 2",
            "",
        );
    }

    /// Nothing but its operations looks into a `Json`, and each other way
    /// in says which operation to use.
    #[test]
    fn a_json_is_looked_into_only_with_its_operations() {
        for (body, code, message, fix) in [
            (
                "  out.println(value)",
                Code::TypeMismatch,
                "expected `String`, found `Json`",
                "`value.as_string()`, which gives an `Option`",
            ),
            (
                "  out.println(\"${value}\")",
                Code::Interpolation,
                "this has the type `Json`",
                "`as_object()`, `as_list()`, `as_string()`, `as_int()`, and `as_bool()`",
            ),
            (
                "  if value == value {\n    out.println(text)\n  }",
                Code::Comparison,
                "these are `Json`",
                "a `Json` is looked into with its operations",
            ),
            (
                "  match value {\n    Some(inner) => out.println(inner),\n    None => out.println(text),\n  }",
                Code::WrongOperation,
                "`match` takes a value of an enum, an `Option`, or a `Result`, and this has the type `Json`",
                "match value.as_string() { Some(text) => ..., None => ... }",
            ),
            (
                "  for item in value {\n    out.println(item)\n  }",
                Code::WrongOperation,
                "a `for` loop cannot go over a value of type `Json`",
                "`value.as_list()`, which gives an `Option[List[Json]]`",
            ),
            (
                "  out.println(value[\"port\"])",
                Code::WrongOperation,
                "a `Json` is not read with brackets",
                "`value.as_object()` gives an `Option[Map[String, Json]]`",
            ),
            (
                "  out.println(value[0])",
                Code::WrongOperation,
                "a `Json` is not read with brackets",
                "`value.as_list()` gives an `Option[List[Json]]`",
            ),
            (
                "  out.println(value.port)",
                Code::UnknownMember,
                "`Json` has no field `port`",
                "with `.as_object()`, and read the key with `.get(\"port\")`",
            ),
            (
                "  out.println(json.encode(value))",
                Code::JsonValue,
                "`json.encode` cannot encode a value of type `Json`",
                "nothing writes a `Json` back as JSON text",
            ),
            (
                "  out.println(json.encode([value]))",
                Code::JsonValue,
                "a value of type `List[Json]`, because it holds a `Json`",
                "nothing writes a `Json` back as JSON text",
            ),
            (
                "  let seen = {value: 1}\n  out.println(\"${seen.get(value).or(0)}\")",
                Code::MapKeyType,
                "the keys of a map are `String` or `Int`, and these are `Json`",
                "",
            ),
            (
                "  let made = Json(text)\n  out.println(made)",
                Code::WrongOperation,
                "`Json` is a type, and a value of it comes from a JSON text",
                "write `json.parse(text)`",
            ),
        ] {
            expect_one(&diagnose_json(body), code, message, fix);
        }
    }

    /// The spellings of other JSON libraries name the Muga spelling.
    #[test]
    fn habits_of_other_json_libraries_name_the_operation() {
        const METHODS: &str = "`Json` has no method";
        for (call, fix) in [
            (
                "value.get(\"port\")",
                "with `value.as_object()`: it gives an `Option[Map[String, Json]]`, and a map has `get`",
            ),
            ("value.keys()", "with `value.as_object()`"),
            ("value.contains_key(\"port\")", "with `value.as_object()`"),
            (
                "value.len()",
                "with `value.as_list()`: it gives an `Option[List[Json]]`",
            ),
            ("value.as_str()", "write `value.as_string()`"),
            ("value.as_text()", "write `value.as_string()`"),
            ("value.to_int()", "write `value.as_int()`"),
            ("value.as_i64()", "write `value.as_int()`"),
            ("value.as_number()", "write `value.as_int()`"),
            ("value.as_boolean()", "write `value.as_bool()`"),
            ("value.as_array()", "write `value.as_list()`"),
            ("value.as_map()", "write `value.as_object()`"),
            ("value.as_dict()", "write `value.as_object()`"),
            (
                "value.is_string()",
                "ask for the kind that you need, as in `as_string()`",
            ),
            ("value.is_object()", "ask for the kind that you need"),
            ("value.kind()", "ask for the kind that you need"),
            (
                "value.is_null()",
                "no operation tells whether a `Json` is `null`",
            ),
            ("value.as_f64()", "this version of muga has no `Float`"),
            (
                "value.to_string()",
                "`as_string()` gives the text of a JSON string",
            ),
        ] {
            let body = format!("  let found = {call}\n  out.println(found)");
            expect_one(&diagnose_json(&body), Code::UnknownMember, METHODS, fix);
        }

        for (call, fix) in [
            ("json.decode(text)", "write `json.parse(text)`"),
            ("json.loads(text)", "write `json.parse(text)`"),
            ("json.from_str(text)", "write `json.parse(text)`"),
            ("json.deserialize(text)", "write `json.parse(text)`"),
            ("json.dumps(text)", "write `json.encode(text)`"),
        ] {
            let body = format!("  let found = {call}\n  out.println(found)");
            expect_one(
                &diagnose_json(&body),
                Code::UnknownMember,
                "its functions are `encode` and `parse`",
                fix,
            );
        }
        expect_one(
            &diagnose_json("  let found = text.parse_json()\n  out.println(found)"),
            Code::UnknownMember,
            "`String` has no method `parse_json`",
            "write `json.parse(text)`, which gives a `Result[Json]`",
        );
        expect_one(
            &diagnose_json("  let found = value.as_object\n  out.println(found)"),
            Code::UnknownMember,
            "`as_object` is a method of `Json`, and a method is called with parentheses",
            "write `.as_object(...)`",
        );
    }

    #[test]
    fn json_encode_takes_values_that_have_a_json_form() {
        let text = "\
record Person { name: String, age: Option[Int], tags: List[String] }

fn show(out: Stdout, people: List[Person], notes: Map[String, Bool]): Result[Unit] {
  out.println(json.encode(people))
  out.println(json.encode(notes))
  let mut rows = []
  out.println(json.encode(rows))
  rows = rows.push({\"a\": 1})
  Ok(unit)
}
";
        assert_eq!(diagnose(text), Vec::new());
    }

    #[test]
    fn json_encode_names_the_part_that_has_no_json_form() {
        let keys = diagnose_body("  let ages = {1: \"one\"}\n  out.println(json.encode([ages]))");
        expect_one(
            &keys,
            Code::JsonValue,
            "a value of type `List[Map[Int, String]]`, because it holds a `Map[Int, String]`",
            "use a map with `String` keys",
        );

        let unit = diagnose_body("  out.println(json.encode(unit))");
        expect_one(
            &unit,
            Code::JsonValue,
            "cannot encode a value of type `Unit`",
            "or a record",
        );

        let renamed = diagnose_body("  out.println(json.stringify(items))");
        expect_one(
            &renamed,
            Code::UnknownMember,
            "the module `json` has no function `stringify`",
            "write `json.encode(items)`",
        );
    }

    #[test]
    fn a_return_fits_where_a_value_is_expected() {
        let text = "\
fn pick(n: Int, out: Stdout): Result[Int] {
  if n < 0 {
    return Err(error(\"negative\"))
  }
  let doubled = if n > 100 { return Ok(100) } else { n * 2 }
  out.println(if n == 0 { \"zero\" } else { return Ok(doubled) })
  Ok(doubled)
}

fn last(n: Int): Int {
  return n
}
";
        assert_eq!(diagnose(text), Vec::new());
    }

    #[test]
    fn break_and_continue_need_a_loop_of_the_same_function() {
        let inside = diagnose_body(
            "  for item in items {\n    if item == 0 {\n      continue\n    }\n    if item > 9 {\n      break\n    }\n    out.println(\"${item}\")\n  }\n  while true {\n    break\n  }",
        );
        assert_eq!(inside, Vec::new());

        expect_one(
            &diagnose_body("  break"),
            Code::OutsideLoop,
            "this `break` is not inside a loop",
            "to leave the function, write `return value`",
        );
        expect_one(
            &diagnose_body("  if items.len() == 0 {\n    continue\n  }"),
            Code::OutsideLoop,
            "this `continue` is not inside a loop",
            "goes on with the next round",
        );

        // The loop is around the anonymous function, and not inside it.
        let across = diagnose_body(
            "  for item in items {\n    let sorted = items.sort_by(fn(a, b) {\n      if a == item {\n        break\n      }\n      a < b\n    })\n    out.println(\"${sorted.len()}\")\n  }",
        );
        expect_one(
            &across,
            Code::OutsideLoop,
            "`break` cannot leave an anonymous function",
            "use a `for` loop in the function itself",
        );

        // The head of a loop is not inside that loop.
        expect_one(
            &diagnose_body(
                "  for item in items.push(continue) {\n    out.println(\"${item}\")\n  }",
            ),
            Code::OutsideLoop,
            "this `continue` is not inside a loop",
            "goes on with the next round",
        );
    }

    /// Like `return`, `break` and `continue` give no value, so they cannot
    /// stand in for a capability either.
    #[test]
    fn break_and_continue_give_no_value_to_build_on() {
        for word in ["break", "continue"] {
            let made_up = diagnose(&format!(
                "\
fn steal(files: ReadFiles, path: String): Result[String] {{
  files.read(path)
}}

fn main(out: Stdout): Result[Unit] {{
  for round in 0..1 {{
    let forged = ({word}).anything
    out.println(steal(forged, \"secret.txt\")?)
    out.println(\"${{round}}\")
  }}
  Ok(unit)
}}
"
            ));
            expect_one(
                &made_up,
                Code::UndeterminedType,
                "leaves the function or the loop, so it gives no value",
                "on a line of its own",
            );
        }
    }

    /// `only` is the one operation that gives a capability, and it gives
    /// the type that it was called on.
    #[test]
    fn only_gives_a_capability_of_the_same_type() {
        let narrowed = "\
fn load(files: ReadFiles, path: String): Result[String] {
  files.read(path)
}

fn main(files: ReadFiles, out_files: WriteFiles, out: Stdout): Result[Unit] {
  let inside = files.only(\"data\")
  out.println(load(inside, \"data/a.txt\")?)
  out.println(load(files.only(\"data\").only(\"data/sub\"), \"data/sub/b.txt\")?)
  out_files.only(\"out\").write(\"out/a.txt\", \"a\")?
  Ok(unit)
}
";
        assert_eq!(diagnose(narrowed), Vec::new());

        // A narrowed `WriteFiles` does not read.
        let reads = narrowed.replace(
            "out_files.only(\"out\").write(\"out/a.txt\", \"a\")?",
            "out.println(load(out_files.only(\"data\"), \"data/a.txt\")?)",
        );
        expect_one(&diagnose(&reads), Code::TypeMismatch, "`WriteFiles`", "");

        // The other capabilities have no `only`.
        let command = diagnose(
            "fn main(commands: Command, out: Stdout): Result[Unit] {\n  out.println(commands.only(\"git\").run(\"git\", [\"status\"])?)\n  Ok(unit)\n}\n",
        );
        assert_eq!(codes(&command), vec![Code::UnknownMember]);
    }

    #[test]
    fn the_string_operations_have_their_types() {
        let fine = diagnose_body(
            "  let parts = name.split(\",\")\n  let count = parts[0].trim().to_int().or(0)\n  if name.contains(\"x\") && count > 0 {\n    out.println(name.replace(\"x\", \"y\"))\n  }",
        );
        assert_eq!(fine, Vec::new());

        // `to_int` gives an `Option`, which is not a number yet.
        let option = diagnose_body("  out.println(\"${name.to_int() + 1}\")");
        assert_eq!(codes(&option).len(), 1, "{option:#?}");
    }

    #[test]
    fn a_habit_that_has_no_single_method_is_answered_with_the_muga_way() {
        expect_one(
            &diagnose_body("  out.println(\"${name.len()}\")"),
            Code::UnknownMember,
            "`String` has no method `len`",
            "write `name.chars().len()` for the number of characters",
        );
        expect_one(
            &diagnose_body(
                "  let ages = {\"a\": 1}\n  for key in ages.keys() {\n    out.println(key)\n  }",
            ),
            Code::UnknownMember,
            "has no method `keys`",
            "go over the map with `for entry in ages`, and read `entry.key` and `entry.value`",
        );
        expect_one(
            &diagnose_body("  out.println(items.join(\", \"))"),
            Code::UnknownMember,
            "has no method `join`",
            "use `for item in items` and build the result in a `let mut` variable",
        );
    }

    /// A `return` gives no value, so nothing can be built on it. If it could
    /// stand for any type at every use, one variable could be used as two
    /// types, and a function could make up a capability.
    #[test]
    fn a_return_gives_no_value_to_build_on() {
        let made_up = diagnose(
            "\
fn steal(files: ReadFiles, path: String): Result[String] {
  files.read(path)
}

fn main(out: Stdout): Result[Unit] {
  let forged = (return Ok(unit)).anything
  out.println(steal(forged, \"secret.txt\")?)
  Ok(unit)
}
",
        );
        expect_one(
            &made_up,
            Code::UndeterminedType,
            "leaves the function or the loop, so it gives no value",
            "on a line of its own",
        );

        let skipped = diagnose_body("  (return Ok(unit)).whatever(out.println(name))");
        expect_one(
            &skipped,
            Code::UndeterminedType,
            "leaves the function or the loop",
            "on a line of its own",
        );

        let in_a_list =
            diagnose_body("  let made = [return Ok(unit)]\n  out.println(\"${made.len()}\")");
        expect_one(
            &in_a_list,
            Code::UndeterminedType,
            "the element type of this list is never determined",
            "fixes its type",
        );
    }

    #[test]
    fn a_value_around_a_return_has_one_type() {
        let two_types = diagnose_body(
            "  let mut found = []
  if items.len() > 100 {
    found = found.push(Some(return Ok(unit)))
  }
  found = found.push(Some(5))
  found = found.push(Some(name))
  out.println(\"${found.len()}\")",
        );
        expect_one(
            &two_types,
            Code::TypeMismatch,
            "expected `Option[Int]`, found `Option[String]`",
            "",
        );

        let branches = diagnose_body(
            "  let picked = if items.len() > 100 { Some(return Ok(unit)) } else { Some(5) }
  out.println(picked.or(name))",
        );
        assert_eq!(
            codes(&branches),
            [Code::TypeMismatch, Code::TypeMismatch],
            "{branches:#?}"
        );
    }

    /// The body of a loop can be checked before the type of what the loop
    /// goes over is known. The two must still agree.
    #[test]
    fn a_loop_variable_has_the_type_of_the_values() {
        let text = "\
fn main(out: Stdout): Result[Unit] {
  let mut rows = []
  let mut labels = [\"x\"]
  let mut round = 0
  while round < 2 {
    for row in rows {
      for cell in row {
        labels = labels.push(cell)
      }
    }
    rows = rows.push([1, 2])
    round = round + 1
  }
  out.println(json.encode(labels))
  Ok(unit)
}
";
        expect_one(
            &diagnose(text),
            Code::TypeMismatch,
            "this loop goes over values of type `Int`, but its body uses them as `String`",
            "",
        );
    }

    #[test]
    fn an_anonymous_function_is_written_only_as_an_argument() {
        let argument = diagnose_body(
            "  let limit = items.len()
  out.println(\"${items.sort_by(fn(a, b) { a + limit < b }).len()}\")",
        );
        assert_eq!(argument, Vec::new());

        let in_a_list = diagnose_body(
            "  let compare = [fn(a, b) { a < b }]\n  out.println(\"${compare.len()}\")",
        );
        expect_one(
            &in_a_list,
            Code::NotSupportedYet,
            "only as an argument of a call",
            "",
        );

        let in_a_branch = diagnose_body(
            "  let compare = if items.len() > 1 { fn(a, b) { a < b } } else { fn(a, b) { a > b } }
  out.println(\"${items.sort_by(compare).len()}\")",
        );
        assert_eq!(
            codes(&in_a_branch),
            [Code::NotSupportedYet, Code::NotSupportedYet],
            "{in_a_branch:#?}"
        );
    }

    #[test]
    fn one_mistake_is_reported_once() {
        let diagnostics =
            diagnose_body("  let size = missing.len() + 1\n  out.println(\"${size}\")");
        assert_eq!(codes(&diagnostics), vec![Code::UnknownName]);
    }
}
