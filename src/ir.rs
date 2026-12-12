//! The typed intermediate representation: what the type checker hands to
//! the evaluator (D-23).
//!
//! Every name is resolved to a slot, a function, or a built-in operation, and
//! every program in this form has passed the type checker.

use std::rc::Rc;

pub use crate::ast::{BinaryOp, UnaryOp};
use crate::source::Span;
use crate::types::Cap;

pub struct Program {
    pub functions: Vec<Function>,
    /// The field names of each record, in the order of its declaration.
    pub records: Vec<Vec<String>>,
    /// For each `.field` in the program, the position of the field in its
    /// value.
    pub field_sites: Vec<usize>,
    /// For each method call in the program, the operation it performs.
    pub method_sites: Vec<Method>,
    pub main: Option<Main>,
    /// The `test` blocks, in the order of the file. `muga run` never runs
    /// one.
    pub tests: Vec<Test>,
}

/// A `test` block. Its body is a function that takes nothing and returns a
/// `Result[Unit]`: `Ok` when the body reached its end.
pub struct Test {
    pub name: String,
    /// Where the name is written.
    pub span: Span,
    pub function: usize,
}

/// The `main` function and the capabilities it asks for, in the order of
/// its parameters.
pub struct Main {
    pub function: usize,
    pub params: Vec<MainParam>,
}

pub struct MainParam {
    pub name: String,
    pub cap: Cap,
}

pub struct Function {
    pub name: String,
    /// How many local slots a call needs. The parameters take the first
    /// slots.
    pub slots: usize,
    pub body: Block,
}

/// An anonymous function.
pub struct Lambda {
    pub slots: usize,
    pub captures: Vec<Capture>,
    pub body: Block,
}

/// A value that an anonymous function copies from the function around it
/// when it is created.
pub struct Capture {
    /// The slot in the function around it.
    pub outer: usize,
    /// The slot in the anonymous function.
    pub inner: usize,
}

pub struct Block {
    pub stmts: Vec<Stmt>,
    /// The expression whose value is the value of the block. Without it the
    /// value is `unit`.
    pub tail: Option<Box<Expr>>,
}

pub enum Stmt {
    /// `let` and reassignment.
    Set {
        slot: usize,
        value: Expr,
    },
    For {
        slot: usize,
        iter: Iter,
        body: Block,
    },
    While {
        cond: Expr,
        body: Block,
    },
    Expr(Expr),
}

pub enum Iter {
    Range(Expr, Expr),
    /// A list or a map.
    Values(Expr),
}

pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

pub enum ExprKind {
    Unit,
    Int(i64),
    Bool(bool),
    Str(Rc<String>),
    Interp(Vec<Part>),
    Local(usize),
    /// Reads a local and leaves the slot empty. The checker emits it where
    /// the statement stores a new value in the slot right after, so that
    /// the old value is updated in place (D-31).
    Take(usize),
    List(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    /// A value of the record with this index, which has `size` fields. Each
    /// field has its position and its value, in the order the source
    /// evaluates them.
    Record {
        record: usize,
        size: usize,
        fields: Vec<(usize, Expr)>,
    },
    Field {
        recv: Box<Expr>,
        site: usize,
    },
    Index {
        recv: Box<Expr>,
        index: Box<Expr>,
    },
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Call {
        function: usize,
        args: Vec<Expr>,
    },
    Method {
        site: usize,
        recv: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `error(message)`
    NewError(Box<Expr>),
    /// `json.encode(value)`
    JsonEncode(Box<Expr>),
    /// `json.parse(text)`
    JsonParse(Box<Expr>),
    /// `assert(condition)`. The checker allows it only in a `test` block.
    Assert(Box<Expr>),
    /// `assert_eq(actual, expected)`, under the same rule.
    AssertEq(Box<Expr>, Box<Expr>),
    /// A function of the module `fake` with its arguments, under the same
    /// rule.
    Fake(Fake, Vec<Expr>),
    Some(Box<Expr>),
    None,
    Ok(Box<Expr>),
    Err(Box<Expr>),
    Try(Box<Expr>),
    If {
        cond: Box<Expr>,
        then: Block,
        otherwise: Option<Block>,
    },
    Return(Box<Expr>),
    /// Leaves the innermost loop.
    Break,
    /// Goes on with the next round of the innermost loop.
    Continue,
    Lambda(Rc<Lambda>),
    /// A variant of an enum that the program declares, by its position in
    /// the declaration.
    Variant(usize),
    /// The arms are tried in order, and the type checker has made sure that
    /// one of them fits.
    Match {
        subject: Box<Expr>,
        arms: Vec<Arm>,
    },
}

pub struct Arm {
    pub pattern: Pattern,
    pub body: Block,
}

/// What an arm of a `match` fits. A slot takes the value that the variant
/// holds, when the arm names it.
pub enum Pattern {
    Any,
    Some(Option<usize>),
    None,
    Ok(Option<usize>),
    Err(Option<usize>),
    /// A variant of an enum that the program declares, by its position.
    Variant(usize),
}

pub enum Part {
    Text(String),
    Expr(Expr),
}

/// A function of the standard module `fake` (`redesign/SPEC.md`, section
/// 11). Each of the first eight makes a fake of the capability that it is
/// named after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fake {
    Args,
    Stdin,
    Stdout,
    Stderr,
    ReadFiles,
    WriteFiles,
    Command,
    Env,
    /// What was printed to a fake `Stdout` or `Stderr`.
    Printed,
}

/// A built-in operation that is called with a dot (`redesign/SPEC.md`,
/// section 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    ArgsList,
    StdoutPrintln,
    StderrPrintln,
    StdinRead,
    EnvGet,
    FilesRead,
    FilesWalk,
    FilesSize,
    /// `only` on a `ReadFiles`.
    ReadFilesOnly,
    FilesWrite,
    FilesRename,
    /// `only` on a `WriteFiles`.
    WriteFilesOnly,
    CommandRun,
    StringLines,
    StringWords,
    StringChars,
    StringSplit,
    StringTrim,
    StringContains,
    StringReplace,
    StringToInt,
    ListLen,
    ListGet,
    ListPush,
    ListSortBy,
    MapGet,
    MapSet,
    OptionOr,
    OptionOrErr,
    ResultContext,
    ErrorMessage,
    JsonAsObject,
    JsonAsList,
    JsonAsString,
    JsonAsInt,
    JsonAsBool,
}
