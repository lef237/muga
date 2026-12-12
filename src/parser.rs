//! Builds the syntax tree from tokens (`redesign/SPEC.md`, sections 1 to 8).
//!
//! The parser also answers habits from other languages with the Muga form
//! (section 12). Where the intent is clear it reports the habit and carries
//! on as if the Muga form had been written, so one run reports as much as it
//! can.

use crate::ast::{
    Arm, ArmBody, BinaryOp, Binding, Block, Else, EnumDecl, Expr, ExprKind, FnDecl, ForIter, Ident,
    Item, Module, Param, Pattern, PatternKind, RecordDecl, Stmt, StrPart, TestDecl, TypeExpr,
    UnaryOp,
};
use crate::builtins::{self, STANDARD_MODULES};
use crate::diagnostic::{Code, Diagnostic};
use crate::lexer::{StrPiece, Token, TokenKind};
use crate::source::Span;

/// How deeply expressions, blocks, and types may nest.
const MAX_DEPTH: usize = 150;

/// How many operators or postfix steps one chain may have, as in
/// `a + b + c` or `a.b().c()`.
const MAX_CHAIN: usize = 250;

type Parse<T> = Result<T, Diagnostic>;

/// Parses a module. Returns `None` when part of the file could not be
/// parsed, so that later stages do not report names that are only missing
/// because of that.
pub fn parse(tokens: &[Token], text: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<Module> {
    let (eof, tokens) = tokens.split_last()?;
    let mut parser = Parser {
        tokens,
        eof,
        pos: 0,
        text,
        diagnostics,
        wrapped: false,
        no_record: false,
        depth: 0,
        semicolon_reported: false,
    };
    parser.module()
}

struct Parser<'t, 'd> {
    /// The tokens without the final `Eof`.
    tokens: &'t [Token],
    eof: &'t Token,
    pos: usize,
    text: &'t str,
    diagnostics: &'d mut Vec<Diagnostic>,
    /// Inside `(`, `[`, or a literal in braces, where a line break ends
    /// nothing.
    wrapped: bool,
    /// In the condition of `if` and `while` and in the header of `for`, a
    /// capitalized name before `{` does not start a record literal.
    no_record: bool,
    depth: usize,
    semicolon_reported: bool,
}

impl<'t> Parser<'t, '_> {
    // ----- tokens -----

    fn peek(&self) -> &'t Token {
        self.tokens.get(self.pos).unwrap_or(self.eof)
    }

    fn peek_at(&self, ahead: usize) -> &'t Token {
        self.tokens.get(self.pos + ahead).unwrap_or(self.eof)
    }

    fn kind(&self) -> &'t TokenKind {
        &self.peek().kind
    }

    fn bump(&mut self) -> &'t Token {
        let token = self.peek();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.kind() == kind
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        let found = self.at(kind);
        if found {
            self.bump();
        }
        found
    }

    fn expect(&mut self, kind: &TokenKind, expected: &str) -> Parse<&'t Token> {
        if self.at(kind) {
            Ok(self.bump())
        } else {
            Err(self.unexpected(expected))
        }
    }

    /// The span of the token before the current one.
    fn prev_span(&self) -> Span {
        match self.pos.checked_sub(1).and_then(|pos| self.tokens.get(pos)) {
            Some(token) => token.span,
            None => self.peek().span,
        }
    }

    /// Whether the next token starts a new line where that matters.
    fn breaks_line(&self) -> bool {
        self.peek().nl_before && !self.wrapped
    }

    fn text_of(&self, span: Span) -> &'t str {
        self.text.get(span.start..span.end).unwrap_or("")
    }

    // ----- diagnostics -----

    fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    fn unexpected(&self, expected: &str) -> Diagnostic {
        Diagnostic::new(
            Code::Syntax,
            self.peek().span,
            format!("expected {expected}, found {}", self.kind().describe()),
        )
    }

    fn not_yet(&self, span: Span, what: &str) -> Diagnostic {
        Diagnostic::new(
            Code::NotSupportedYet,
            span,
            format!("this version of muga does not support {what} yet"),
        )
    }

    /// A top-level constant comes after v1 (D-62).
    fn constant(&self, span: Span) -> Diagnostic {
        self.not_yet(span, "top-level constants").with_fix(
            "write a function that gives the value, as in `fn limit(): Int { 80 }`, and call it as `limit()`",
        )
    }

    fn arrow_function(&self, span: Span) -> Diagnostic {
        Diagnostic::new(
            Code::ArrowFunction,
            span,
            "an anonymous function is written with `fn`",
        )
        .with_fix("write `fn(x) { ... }`")
    }

    fn enter(&mut self) -> Parse<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.too_deep());
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn too_deep(&self) -> Diagnostic {
        Diagnostic::new(
            Code::TooDeep,
            self.peek().span,
            "this code is nested too deeply",
        )
        .with_fix("move part of it into a variable or a function")
    }

    fn too_long(&self) -> Diagnostic {
        Diagnostic::new(
            Code::TooDeep,
            self.peek().span,
            format!("this expression joins more than {MAX_CHAIN} parts"),
        )
        .with_fix("split it into several statements")
    }

    /// Runs `parse` where line breaks end nothing.
    fn wrapped<T>(&mut self, parse: impl FnOnce(&mut Self) -> Parse<T>) -> Parse<T> {
        let saved = (self.wrapped, self.no_record);
        self.wrapped = true;
        self.no_record = false;
        let result = parse(self);
        (self.wrapped, self.no_record) = saved;
        result
    }

    /// Parses `item, item, ...` up to `close`, and leaves `close` in place. A
    /// comma may follow the last item.
    fn list<T>(
        &mut self,
        close: &TokenKind,
        mut item: impl FnMut(&mut Self) -> Parse<T>,
    ) -> Parse<Vec<T>> {
        let mut items = Vec::new();
        while !self.at(close) {
            items.push(item(self)?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        Ok(items)
    }

    // ----- items -----

    fn module(&mut self) -> Option<Module> {
        let mut items = Vec::new();
        let mut complete = true;
        while !self.at(&TokenKind::Eof) {
            self.wrapped = false;
            self.no_record = false;
            self.depth = 0;
            match self.item() {
                Ok(item) => items.push(item),
                Err(diagnostic) => {
                    self.report(diagnostic);
                    complete = false;
                    self.skip_to_next_item();
                }
            }
        }
        complete.then_some(Module { items })
    }

    /// After an error, moves to the next token that starts an item in the
    /// first column.
    fn skip_to_next_item(&mut self) {
        loop {
            self.bump();
            let token = self.peek();
            let starts_item = match &token.kind {
                TokenKind::Eof => break,
                TokenKind::Fn | TokenKind::Record | TokenKind::Enum => true,
                TokenKind::Lower(word) => word == "import" || word == "test",
                _ => false,
            };
            let first_column = token.span.start == 0
                || self.text.as_bytes().get(token.span.start - 1) == Some(&b'\n');
            if starts_item && first_column {
                break;
            }
        }
    }

    fn item(&mut self) -> Parse<Item> {
        let token = self.peek();
        match &token.kind {
            TokenKind::Fn => self.function().map(Item::Fn),
            TokenKind::Record => self.record().map(Item::Record),
            TokenKind::Enum => self.enumeration().map(Item::Enum),
            TokenKind::Let => Err(self.constant(token.span)),
            // The name stands on the line of `test`, as inside a function.
            TokenKind::Lower(word)
                if word == "test"
                    && matches!(self.peek_at(1).kind, TokenKind::Str(_))
                    && !self.peek_at(1).nl_before =>
            {
                self.test().map(Item::Test)
            }
            TokenKind::Lower(word) => Err(self.top_level_word(word, token.span)),
            _ => Err(self.unexpected("`fn`, `record`, `enum`, or `test` at the top level")),
        }
    }

    /// `test "name" { ... }`
    fn test(&mut self) -> Parse<TestDecl> {
        self.bump();
        let token = self.bump();
        let name = match &token.kind {
            TokenKind::Str(pieces) => match pieces.as_slice() {
                [] => String::new(),
                [StrPiece::Text(text)] => text.clone(),
                _ => {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        token.span,
                        "the name of a test is plain text, without `${...}`",
                    )
                    .with_fix("write the name out, as in `test \"what it checks\" { ... }`"));
                }
            },
            _ => return Err(self.test_form(token.span)),
        };
        if name.trim().is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                token.span,
                "a test needs a name that says what it checks",
            )
            .with_fix("write `test \"what it checks\" { ... }`"));
        }
        // The report of `muga test` shows the name on a line of its own.
        // A line break in the name would start a line that looks like the
        // line of another test.
        if name.chars().any(char::is_control) {
            return Err(Diagnostic::new(
                Code::Syntax,
                token.span,
                "the name of a test is one line of plain text, without a line break or a tab",
            )
            .with_fix("write the name out on one line, as in `test \"what it checks\" { ... }`"));
        }
        let body = self.block()?;
        Ok(TestDecl {
            name: Ident {
                name,
                span: token.span,
            },
            body,
        })
    }

    /// The answer to a test that is written as in another language.
    fn test_form(&self, span: Span) -> Diagnostic {
        Diagnostic::new(
            Code::TestForm,
            span,
            "a test is a `test` block at the top level, with its name as a string",
        )
        .with_fix(
            "write `test \"what it checks\" { ... }`, with `assert(condition)` or `assert_eq(actual, expected)` inside",
        )
    }

    fn top_level_word(&self, word: &str, span: Span) -> Diagnostic {
        let next = self.peek_at(1);
        match (word, &next.kind) {
            ("import", TokenKind::Lower(module)) if STANDARD_MODULES.contains(&module.as_str()) => {
                Diagnostic::new(
                    Code::ImportStandardModule,
                    span.to(next.span),
                    format!(
                        "`{module}` is a standard module, and it is available without `import`"
                    ),
                )
                .with_fix("remove this line")
            }
            // A program of v1 is one file (D-61).
            ("import", _) => self.not_yet(span, "`import`").with_fix(
                "a program of this version is one file: write the functions that it needs in this file",
            ),
            ("test" | "it" | "describe" | "suite" | "spec", _) => self.test_form(span),
            // `def test_counts():` and `mod tests {`.
            (
                "def" | "func" | "function" | "fun" | "mod" | "module",
                TokenKind::Lower(name) | TokenKind::Upper(name),
            ) if name.to_ascii_lowercase().starts_with("test") => {
                self.test_form(span.to(next.span))
            }
            ("const", _) => self.constant(span),
            ("def" | "func" | "function" | "fun", _) => {
                Diagnostic::new(Code::Syntax, span, "a function is declared with `fn`")
                    .with_fix("write `fn name(param: Type): ReturnType { ... }`")
            }
            ("struct" | "class" | "type" | "interface", _) => {
                Diagnostic::new(Code::Syntax, span, "a record is declared with `record`")
                    .with_fix("write `record Name { field: Type }`")
            }
            _ => self.unexpected("`fn`, `record`, `enum`, or `test` at the top level"),
        }
    }

    fn function(&mut self) -> Parse<FnDecl> {
        self.bump();
        let name = self.value_name("a function name")?;
        if self.at(&TokenKind::LBracket) || self.at(&TokenKind::Lt) {
            return Err(self.not_yet(self.peek().span, "functions with type parameters"));
        }
        self.expect(&TokenKind::LParen, "`(`")?;
        let params = self.wrapped(|p| p.list(&TokenKind::RParen, Self::param))?;
        self.expect(&TokenKind::RParen, "`,` or `)`")?;
        // `fn test_counts() { ... }`: a test of another language.
        if params.is_empty() && self.at(&TokenKind::LBrace) && name.name.starts_with("test") {
            return Err(self.test_form(name.span));
        }
        let ret = self.return_type()?;
        let body = self.block()?;
        Ok(FnDecl {
            name,
            params,
            ret,
            body,
        })
    }

    fn param(&mut self) -> Parse<Param> {
        let token = self.peek();
        if token.kind == TokenKind::Lower("self".to_string()) {
            // A `self` function that a program declares comes after v1
            // (D-62).
            return Err(self.not_yet(token.span, "`self` functions").with_fix(
                "write an ordinary function, as in `fn is_adult(user: User): Bool`, and call it as `is_adult(user)`",
            ));
        }
        let name = self.value_name("a parameter name")?;
        if !self.eat(&TokenKind::Colon) {
            return Err(Diagnostic::new(
                Code::Syntax,
                name.span,
                format!("the parameter `{}` needs a type", name.name),
            )
            .with_fix(format!("write `{}: Type`", name.name)));
        }
        let ty = self.type_expr()?;
        Ok(Param { name, ty })
    }

    fn return_type(&mut self) -> Parse<TypeExpr> {
        let token = self.peek();
        match token.kind {
            TokenKind::Colon => {
                self.bump();
                self.type_expr()
            }
            TokenKind::Arrow => {
                self.bump();
                let ty = self.type_expr()?;
                let fix = format!("write `): {}`", self.text_of(ty.span));
                self.report(
                    Diagnostic::new(
                        Code::ReturnType,
                        token.span,
                        "the return type follows `:`, not `->`",
                    )
                    .with_fix(fix),
                );
                Ok(ty)
            }
            TokenKind::LBrace => {
                let span = self.prev_span();
                self.report(
                    Diagnostic::new(
                        Code::ReturnType,
                        span,
                        "this function does not state its return type",
                    )
                    .with_fix("write `): Unit {` when the function returns no value"),
                );
                Ok(TypeExpr {
                    name: Ident {
                        name: "Unit".to_string(),
                        span,
                    },
                    args: Vec::new(),
                    span,
                })
            }
            _ => Err(self.unexpected("`:` and the return type")),
        }
    }

    fn record(&mut self) -> Parse<RecordDecl> {
        self.bump();
        let name = self.type_name("a record name")?;
        if self.at(&TokenKind::LBracket) || self.at(&TokenKind::Lt) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "a record cannot have type parameters",
            ));
        }
        self.expect(&TokenKind::LBrace, "`{`")?;
        let fields = self.wrapped(|p| p.list(&TokenKind::RBrace, Self::field))?;
        if matches!(self.kind(), TokenKind::Lower(_)) && self.peek().nl_before {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.prev_span(),
                "the fields of a record are separated by commas",
            )
            .with_fix("end each field with `,`"));
        }
        self.expect(&TokenKind::RBrace, "`,` or `}`")?;
        Ok(RecordDecl { name, fields })
    }

    fn enumeration(&mut self) -> Parse<EnumDecl> {
        self.bump();
        let name = self.type_name("an enum name")?;
        if self.at(&TokenKind::LBracket) || self.at(&TokenKind::Lt) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "an enum cannot have type parameters",
            ));
        }
        self.expect(&TokenKind::LBrace, "`{`")?;
        let variants = self.wrapped(|p| p.list(&TokenKind::RBrace, Self::variant_name))?;
        let next = self.peek();
        let separated_otherwise = match next.kind {
            TokenKind::Lower(_) | TokenKind::Upper(_) => next.nl_before,
            TokenKind::Pipe => true,
            _ => false,
        };
        if separated_otherwise {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.prev_span(),
                "the variants of an enum are separated by commas",
            )
            .with_fix("end each variant with `,`"));
        }
        let close = self.expect(&TokenKind::RBrace, "`,` or `}`")?;
        if variants.is_empty() {
            return Err(Diagnostic::new(
                Code::Syntax,
                name.span.to(close.span),
                format!("the enum `{}` has no variant", name.name),
            )
            .with_fix("give it at least one variant, as in `enum Mode { Dev, Prod }`"));
        }
        Ok(EnumDecl { name, variants })
    }

    /// One variant in the declaration of an enum.
    fn variant_name(&mut self) -> Parse<Ident> {
        let name = self.pascal_name("a variant name", "variants")?;
        let next = self.peek();
        match next.kind {
            TokenKind::LParen | TokenKind::LBrace => Err(self
                .not_yet(next.span, "a variant that holds a value")
                .with_fix(format!(
                    "write `{}` alone, and keep the value in a record beside the enum",
                    name.name
                ))),
            TokenKind::Assign => Err(Diagnostic::new(
                Code::Syntax,
                next.span,
                "a variant has no number or text of its own",
            )
            .with_fix(format!(
                "write `{}` alone, and give the value in a function that uses `match`",
                name.name
            ))),
            _ => Ok(name),
        }
    }

    fn field(&mut self) -> Parse<Param> {
        let name = self.value_name("a field name")?;
        self.expect(&TokenKind::Colon, "`:` and the type of the field")?;
        let ty = self.type_expr()?;
        Ok(Param { name, ty })
    }

    // ----- names and types -----

    /// A name that is being declared in `snake_case`.
    fn value_name(&mut self, expected: &str) -> Parse<Ident> {
        let token = self.peek();
        let name = match &token.kind {
            TokenKind::Lower(name) if name == "_" => {
                return Err(self.not_yet(token.span, "`_` in place of a name"));
            }
            TokenKind::Lower(name) | TokenKind::Upper(name) => name,
            _ => return Err(self.unexpected(expected)),
        };
        self.bump();
        if name.contains(|c: char| c.is_ascii_uppercase()) {
            let better = to_snake_case(name);
            self.report(
                Diagnostic::new(
                    Code::NameCase,
                    token.span,
                    format!("`{name}` is not in `snake_case`, which values and functions use"),
                )
                .with_fix(format!("rename it to `{better}`")),
            );
        }
        Ok(Ident {
            name: name.clone(),
            span: token.span,
        })
    }

    /// The name of a type that is being declared.
    fn type_name(&mut self, expected: &str) -> Parse<Ident> {
        self.pascal_name(expected, "types")
    }

    /// A name that is being declared in `PascalCase`. `users` says what
    /// kind of name it is: `types` or `variants`.
    fn pascal_name(&mut self, expected: &str, users: &str) -> Parse<Ident> {
        let token = self.peek();
        let (TokenKind::Lower(name) | TokenKind::Upper(name)) = &token.kind else {
            return Err(self.unexpected(expected));
        };
        self.bump();
        if matches!(token.kind, TokenKind::Lower(_)) || name.contains('_') {
            let better = to_pascal_case(name);
            self.report(
                Diagnostic::new(
                    Code::NameCase,
                    token.span,
                    format!("`{name}` is not in `PascalCase`, which {users} use"),
                )
                .with_fix(format!("rename it to `{better}`")),
            );
        }
        Ok(Ident {
            name: name.clone(),
            span: token.span,
        })
    }

    fn type_expr(&mut self) -> Parse<TypeExpr> {
        self.enter()?;
        let result = self.type_expr_inner();
        self.leave();
        result
    }

    fn type_expr_inner(&mut self) -> Parse<TypeExpr> {
        let token = self.peek();
        let name = match &token.kind {
            TokenKind::Upper(name) => name.clone(),
            TokenKind::Lower(name) => {
                let better = type_name_for(name);
                self.report(
                    Diagnostic::new(
                        Code::NameCase,
                        token.span,
                        format!("`{name}` is not a type: the names of types are capitalized"),
                    )
                    .with_fix(format!("write `{better}`")),
                );
                better
            }
            TokenKind::Fn => return Err(self.not_yet(token.span, "function types")),
            TokenKind::LParen => {
                return Err(
                    Diagnostic::new(Code::Tuple, token.span, "Muga has no tuple types").with_fix(
                        "declare a record for the values; the type with no value is `Unit`",
                    ),
                );
            }
            TokenKind::LBracket => {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    token.span,
                    "a list type is written `List[T]`",
                )
                .with_fix("write `List[...]` with the element type in the brackets"));
            }
            _ => return Err(self.unexpected("a type")),
        };
        self.bump();
        let mut args = Vec::new();
        if self.at(&TokenKind::LBracket) && !self.breaks_line() {
            self.bump();
            args = self.wrapped(|p| p.list(&TokenKind::RBracket, Self::type_expr))?;
            self.expect(&TokenKind::RBracket, "`,` or `]`")?;
        }
        let next = self.peek();
        if next.kind == TokenKind::Lt && !self.breaks_line() {
            return Err(Diagnostic::new(
                Code::Syntax,
                next.span,
                "type arguments are written in brackets",
            )
            .with_fix(format!("write `{name}[...]`")));
        }
        if next.kind == TokenKind::Question && !self.breaks_line() {
            return Err(
                Diagnostic::new(Code::Syntax, next.span, "Muga has no `?` types")
                    .with_fix(format!("write `Option[{name}]`")),
            );
        }
        Ok(TypeExpr {
            name: Ident {
                name,
                span: token.span,
            },
            args,
            span: token.span.to(self.prev_span()),
        })
    }

    // ----- blocks and statements -----

    fn block(&mut self) -> Parse<Block> {
        let open = self.peek();
        if open.kind != TokenKind::LBrace {
            return Err(self.unexpected("`{`"));
        }
        if self.breaks_line() {
            self.report(
                Diagnostic::new(
                    Code::Layout,
                    open.span,
                    "this `{` starts a line, so it does not continue the line before it",
                )
                .with_fix("put the `{` at the end of the line before it"),
            );
        }
        self.bump();
        self.enter()?;
        let saved = (self.wrapped, self.no_record);
        self.wrapped = false;
        self.no_record = false;
        let stmts = self.statements(open.span);
        (self.wrapped, self.no_record) = saved;
        self.leave();
        let stmts = stmts?;
        let close = self.bump();
        Ok(Block {
            stmts,
            span: open.span.to(close.span),
        })
    }

    /// The statements of a block, up to its `}`.
    fn statements(&mut self, open: Span) -> Parse<Vec<Stmt>> {
        let mut stmts = Vec::new();
        loop {
            match self.kind() {
                TokenKind::RBrace => return Ok(stmts),
                TokenKind::Eof => {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        open,
                        "this `{` is never closed",
                    ));
                }
                _ => {}
            }
            stmts.push(self.stmt()?);
            self.end_of_statement()?;
        }
    }

    fn end_of_statement(&mut self) -> Parse<()> {
        let token = self.peek();
        if token.kind == TokenKind::Semicolon {
            self.bump();
            if !self.semicolon_reported {
                self.semicolon_reported = true;
                self.report(
                    Diagnostic::new(
                        Code::Semicolon,
                        token.span,
                        "Muga has no `;`: a statement ends at the line break",
                    )
                    .with_fix("remove every `;`, and put each statement on its own line"),
                );
            }
            return Ok(());
        }
        if token.nl_before || matches!(token.kind, TokenKind::RBrace | TokenKind::Eof) {
            return Ok(());
        }
        let word_operator = match &token.kind {
            TokenKind::Lower(word) if word == "and" => Some("&&"),
            TokenKind::Lower(word) if word == "or" => Some("||"),
            _ => None,
        };
        if let Some(operator) = word_operator {
            return Err(Diagnostic::new(
                Code::Syntax,
                token.span,
                format!("Muga has no `{}` operator", self.text_of(token.span)),
            )
            .with_fix(format!("write `{operator}`")));
        }
        Err(Diagnostic::new(
            Code::Syntax,
            token.span,
            format!(
                "expected the statement to end here, found {}",
                token.kind.describe()
            ),
        )
        .with_fix("put each statement on its own line"))
    }

    fn stmt(&mut self) -> Parse<Stmt> {
        let token = self.peek();
        match &token.kind {
            TokenKind::Let => {
                self.bump();
                let mutable = self.eat(&TokenKind::Mut);
                self.binding(mutable)
            }
            TokenKind::For => self.for_stmt(),
            TokenKind::While => self.while_stmt(),
            TokenKind::Fn
                if matches!(
                    self.peek_at(1).kind,
                    TokenKind::Lower(_) | TokenKind::Upper(_)
                ) =>
            {
                Err(Diagnostic::new(
                    Code::Syntax,
                    token.span,
                    "a named function is declared at the top level, not inside another function",
                ))
            }
            TokenKind::Lower(word)
                if word == "test"
                    && matches!(self.peek_at(1).kind, TokenKind::Str(_))
                    && !self.peek_at(1).nl_before =>
            {
                Err(Diagnostic::new(
                    Code::TestForm,
                    token.span,
                    "a `test` block stands at the top level, not inside a function or another test",
                )
                .with_fix("move the block out, next to the function that it tests"))
            }
            TokenKind::Lower(word) if word == "const" || word == "var" => {
                let next = self.peek_at(1);
                if matches!(next.kind, TokenKind::Lower(_)) && !next.nl_before {
                    self.keyword_from_elsewhere(word == "var")
                } else {
                    self.expr_stmt()
                }
            }
            _ => self.expr_stmt(),
        }
    }

    /// `const x = ...` and `var x = ...`.
    fn keyword_from_elsewhere(&mut self, mutable: bool) -> Parse<Stmt> {
        let keyword = self.bump();
        let stmt = self.binding(mutable)?;
        let name = match &stmt {
            Stmt::Let { name, .. } => name.name.as_str(),
            _ => "x",
        };
        let diagnostic = if mutable {
            Diagnostic::new(Code::VarKeyword, keyword.span, "Muga has no `var`")
                .with_fix(format!("write `let mut {name} = ...`"))
        } else {
            Diagnostic::new(Code::ConstKeyword, keyword.span, "Muga has no `const`")
                .with_fix(format!("write `let {name} = ...`"))
        };
        self.report(diagnostic);
        Ok(stmt)
    }

    /// The part of a `let` after the keywords: `name = value`.
    fn binding(&mut self, mutable: bool) -> Parse<Stmt> {
        if self.at(&TokenKind::LParen) {
            return Err(Diagnostic::new(
                Code::Tuple,
                self.peek().span,
                "Muga has no tuples, so a `let` declares one name",
            )
            .with_fix("return a record, bind it to one name, and read its fields"));
        }
        let name = self.value_name("the name of the variable")?;
        if self.at(&TokenKind::Colon) {
            let colon = self.bump();
            let ty = self.type_expr()?;
            self.report(
                Diagnostic::new(
                    Code::LocalTypeAnnotation,
                    colon.span.to(ty.span),
                    "a local variable carries no type annotation: its type is inferred",
                )
                .with_fix(format!(
                    "write `let {}{} = ...`",
                    if mutable { "mut " } else { "" },
                    name.name
                )),
            );
        }
        if !self.eat(&TokenKind::Assign) {
            return Err(Diagnostic::new(
                Code::MissingValue,
                name.span,
                format!("`{}` is declared without a value", name.name),
            )
            .with_fix(format!(
                "give it a value where it is declared, as in `let {} = ...`",
                name.name
            )));
        }
        let value = self.expr()?;
        Ok(Stmt::Let {
            mutable,
            name,
            value,
        })
    }

    fn for_stmt(&mut self) -> Parse<Stmt> {
        self.bump();
        if self.at(&TokenKind::LParen) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "a `for` loop is written `for name in values`",
            )
            .with_fix("write `for i in 0..n { ... }` to count, or `while condition { ... }`"));
        }
        let var = self.value_name("the name of the loop variable")?;
        if self.at(&TokenKind::Comma) {
            return Err(Diagnostic::new(
                Code::Tuple,
                self.peek().span,
                "a `for` loop has one variable",
            )
            .with_fix(
                "loop over a map with `for entry in map` and read `entry.key` and `entry.value`; count with `for i in 0..list.len()`",
            ));
        }
        self.expect(&TokenKind::In, "`in`")?;
        let saved = self.no_record;
        self.no_record = true;
        let iter = self.for_iter();
        self.no_record = saved;
        let iter = iter?;
        let body = self.block()?;
        Ok(Stmt::For { var, iter, body })
    }

    fn for_iter(&mut self) -> Parse<ForIter> {
        let first = self.expr()?;
        if !self.eat(&TokenKind::DotDot) {
            return Ok(ForIter::Values(first));
        }
        if self.at(&TokenKind::Assign) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "a range is written `a..b` and leaves out `b`",
            )
            .with_fix("write `a..b + 1` to include `b`"));
        }
        let end = self.expr()?;
        Ok(ForIter::Range(first, end))
    }

    fn while_stmt(&mut self) -> Parse<Stmt> {
        self.bump();
        let cond = self.condition()?;
        let body = self.block()?;
        Ok(Stmt::While { cond, body })
    }

    /// An expression before the `{` of a block.
    fn condition(&mut self) -> Parse<Expr> {
        let saved = self.no_record;
        self.no_record = true;
        let cond = self.expr();
        self.no_record = saved;
        cond
    }

    /// An expression statement, an assignment, or a habit that looks like
    /// one.
    fn expr_stmt(&mut self) -> Parse<Stmt> {
        let target = self.expr()?;
        if self.breaks_line() {
            return Ok(Stmt::Expr(target));
        }
        let operator = self.peek();
        match operator.kind {
            TokenKind::Assign => {
                self.bump();
                let value = self.expr()?;
                let name = self.assignment_target(target)?;
                Ok(Stmt::Assign { name, value })
            }
            TokenKind::ColonAssign => {
                self.bump();
                let value = self.expr()?;
                let name = self.assignment_target(target)?;
                self.report(
                    Diagnostic::new(Code::VarKeyword, operator.span, "Muga has no `:=`")
                        .with_fix(format!("write `let mut {} = ...`", name.name)),
                );
                Ok(Stmt::Let {
                    mutable: true,
                    name,
                    value,
                })
            }
            TokenKind::CompoundAssign(symbol) => {
                self.bump();
                let value = self.expr()?;
                let name = self.assignment_target(target)?;
                let fix = format!(
                    "write `{} = {} {symbol} {}`",
                    name.name,
                    name.name,
                    self.text_of(value.span)
                );
                self.report(
                    Diagnostic::new(
                        Code::CompoundAssignment,
                        operator.span,
                        format!("Muga has no `{symbol}=`"),
                    )
                    .with_fix(fix),
                );
                Ok(self.update(name, symbol, value))
            }
            TokenKind::Increment(symbol) => {
                self.bump();
                let name = self.assignment_target(target)?;
                self.report(
                    Diagnostic::new(
                        Code::CompoundAssignment,
                        operator.span,
                        format!("Muga has no `{symbol}{symbol}`"),
                    )
                    .with_fix(format!("write `{} = {} {symbol} 1`", name.name, name.name)),
                );
                let one = Expr {
                    kind: ExprKind::Int(1),
                    span: operator.span,
                };
                Ok(self.update(name, symbol, one))
            }
            _ => Ok(Stmt::Expr(target)),
        }
    }

    /// `name = name <symbol> value`
    fn update(&self, name: Ident, symbol: char, value: Expr) -> Stmt {
        let op = match symbol {
            '+' => BinaryOp::Add,
            '-' => BinaryOp::Sub,
            '*' => BinaryOp::Mul,
            _ => BinaryOp::Div,
        };
        let current = Expr {
            kind: ExprKind::Name(name.name.clone()),
            span: name.span,
        };
        let span = name.span.to(value.span);
        let value = Expr {
            kind: ExprKind::Binary(op, Box::new(current), Box::new(value)),
            span,
        };
        Stmt::Assign { name, value }
    }

    fn assignment_target(&self, target: Expr) -> Parse<Ident> {
        let diagnostic = match target.kind {
            ExprKind::Name(name) => {
                return Ok(Ident {
                    name,
                    span: target.span,
                });
            }
            ExprKind::Field { .. } => Diagnostic::new(
                Code::NotAssignable,
                target.span,
                "a field cannot be assigned: a value never changes in place",
            )
            .with_fix("build a new record, and assign it to a `let mut` variable"),
            ExprKind::Index { .. } => Diagnostic::new(
                Code::NotAssignable,
                target.span,
                "an element cannot be assigned: a value never changes in place",
            )
            .with_fix(
                "for a map, write `entries = entries.set(key, value)`; for a list, build a new list in a loop",
            ),
            _ => Diagnostic::new(
                Code::NotAssignable,
                target.span,
                "only a variable can be assigned",
            ),
        };
        Err(diagnostic)
    }

    // ----- expressions -----

    fn expr(&mut self) -> Parse<Expr> {
        self.enter()?;
        let result = self.binary(1);
        self.leave();
        result
    }

    fn binary(&mut self, min_precedence: u8) -> Parse<Expr> {
        let mut left = self.unary()?;
        let mut links = 0;
        loop {
            if self.breaks_line() {
                break;
            }
            let Some((op, precedence)) = binary_operator(self.kind()) else {
                break;
            };
            if precedence < min_precedence {
                break;
            }
            self.bump();
            links += 1;
            if links > MAX_CHAIN {
                return Err(self.too_long());
            }
            let right = self.binary(precedence + 1)?;
            if precedence == COMPARISON
                && !self.breaks_line()
                && binary_operator(self.kind()).is_some_and(|(_, next)| next == COMPARISON)
            {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "comparisons cannot be chained",
                )
                .with_fix("join two comparisons with `&&`"));
            }
            let span = left.span.to(right.span);
            left = Expr {
                kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
                span,
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Parse<Expr> {
        let token = self.peek();
        let op = match token.kind {
            TokenKind::Bang => UnaryOp::Not,
            TokenKind::Minus => UnaryOp::Neg,
            _ => return self.postfix(),
        };
        self.bump();
        // The smallest `Int` has no positive counterpart, so it is read
        // together with its sign.
        if op == UnaryOp::Neg && self.at(&TokenKind::IntLimit) {
            let number = self.bump();
            return Ok(Expr {
                kind: ExprKind::Int(i64::MIN),
                span: token.span.to(number.span),
            });
        }
        self.enter()?;
        let operand = self.unary();
        self.leave();
        let operand = operand?;
        let span = token.span.to(operand.span);
        Ok(Expr {
            kind: ExprKind::Unary(op, Box::new(operand)),
            span,
        })
    }

    fn postfix(&mut self) -> Parse<Expr> {
        let mut expr = self.primary()?;
        let mut links = 0;
        loop {
            let token = self.peek();
            // A line that starts with `.` continues the line before it.
            if token.kind != TokenKind::Dot && self.breaks_line() {
                break;
            }
            expr = match token.kind {
                TokenKind::Dot => self.member(expr)?,
                TokenKind::LBracket => self.index(expr)?,
                TokenKind::Question => {
                    self.bump();
                    let span = expr.span.to(token.span);
                    Expr {
                        kind: ExprKind::Try(Box::new(expr)),
                        span,
                    }
                }
                TokenKind::LParen => {
                    return Err(Diagnostic::new(
                        Code::WrongOperation,
                        token.span,
                        "only a function that has a name can be called",
                    ));
                }
                TokenKind::ColonColon => {
                    return Err(
                        Diagnostic::new(Code::Syntax, token.span, "Muga has no `::`")
                            .with_fix("read a field or call a method with `.`"),
                    );
                }
                _ => break,
            };
            links += 1;
            if links > MAX_CHAIN {
                return Err(self.too_long());
            }
        }
        Ok(expr)
    }

    /// `.name` or `.name(args)` after `recv`.
    fn member(&mut self, recv: Expr) -> Parse<Expr> {
        self.bump();
        let token = self.peek();
        let name = match &token.kind {
            TokenKind::Lower(name) => Ident {
                name: name.clone(),
                span: token.span,
            },
            TokenKind::Int(_) => {
                return Err(
                    Diagnostic::new(Code::Tuple, token.span, "Muga has no tuples")
                        .with_fix("use a record, and read its fields by name"),
                );
            }
            _ => return Err(self.unexpected("the name of a field or a method")),
        };
        self.bump();
        if self.at(&TokenKind::LParen) && !self.breaks_line() {
            if name.name == "with"
                && matches!(self.peek_at(1).kind, TokenKind::Lower(_))
                && self.peek_at(2).kind == TokenKind::Colon
            {
                return Err(self
                    .not_yet(name.span, "`with`")
                    .with_fix("write a new record with every field"));
            }
            let args = self.args()?;
            let span = recv.span.to(self.prev_span());
            return Ok(Expr {
                kind: ExprKind::MethodCall {
                    recv: Box::new(recv),
                    name,
                    args,
                },
                span,
            });
        }
        let span = recv.span.to(name.span);
        Ok(Expr {
            kind: ExprKind::Field {
                recv: Box::new(recv),
                name,
            },
            span,
        })
    }

    /// `[index]` after `recv`.
    fn index(&mut self, recv: Expr) -> Parse<Expr> {
        // Brackets that start with a type name hold type arguments (D-33).
        if matches!(self.peek_at(1).kind, TokenKind::Upper(_)) {
            return Err(self.not_yet(self.peek().span, "type arguments in a call"));
        }
        self.bump();
        let index = self.wrapped(Self::expr)?;
        self.expect(&TokenKind::RBracket, "`]`")?;
        let span = recv.span.to(self.prev_span());
        Ok(Expr {
            kind: ExprKind::Index {
                recv: Box::new(recv),
                index: Box::new(index),
            },
            span,
        })
    }

    /// `(a, b, ...)`
    fn args(&mut self) -> Parse<Vec<Expr>> {
        self.bump();
        let args = self.wrapped(|p| p.list(&TokenKind::RParen, Self::argument))?;
        self.expect(&TokenKind::RParen, "`,` or `)`")?;
        Ok(args)
    }

    fn argument(&mut self) -> Parse<Expr> {
        let name = self.peek();
        if matches!(name.kind, TokenKind::Lower(_)) && self.peek_at(1).kind == TokenKind::Colon {
            return Err(Diagnostic::new(
                Code::Syntax,
                name.span.to(self.peek_at(1).span),
                "an argument is not written with a name",
            )
            .with_fix("pass the values in the order of the parameters"));
        }
        self.expr()
    }

    fn primary(&mut self) -> Parse<Expr> {
        let token = self.peek();
        let span = token.span;
        let kind = match &token.kind {
            TokenKind::Int(value) => ExprKind::Int(*value),
            TokenKind::IntLimit => {
                return Err(Diagnostic::new(
                    Code::InvalidNumber,
                    span,
                    "this number is too large for an `Int`, which holds 64 bits",
                ));
            }
            TokenKind::True => ExprKind::Bool(true),
            TokenKind::False => ExprKind::Bool(false),
            TokenKind::Unit => ExprKind::Unit,
            TokenKind::Float => return Err(self.not_yet(span, "`Float` numbers")),
            TokenKind::Str(pieces) => {
                self.bump();
                return self.string(pieces, span);
            }
            TokenKind::Lower(name) => return self.lower_name(name, span),
            TokenKind::Upper(name) => return self.upper_name(name, span),
            TokenKind::LParen => return self.parenthesized(),
            TokenKind::LBracket => return self.list_literal(),
            TokenKind::LBrace => return self.map_literal(),
            TokenKind::Fn => return self.lambda(),
            TokenKind::If => return self.if_expr(),
            TokenKind::Return => return self.return_expr(),
            TokenKind::Break | TokenKind::Continue => return self.loop_exit(),
            TokenKind::Match => return self.match_expr(),
            TokenKind::Pipe | TokenKind::OrOr => return Err(self.arrow_function(span)),
            TokenKind::Else => {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    span,
                    "this `else` does not follow the block of an `if`",
                ));
            }
            other => {
                if token.nl_before && binary_operator(other).is_some() {
                    return Err(Diagnostic::new(
                        Code::Layout,
                        span,
                        format!("a line cannot start with {}", other.describe()),
                    )
                    .with_fix(
                        "end the line before it with the operator to continue an expression",
                    ));
                }
                return Err(self.unexpected("an expression"));
            }
        };
        self.bump();
        Ok(Expr { kind, span })
    }

    fn string(&mut self, pieces: &'t [StrPiece], span: Span) -> Parse<Expr> {
        let mut parts = Vec::new();
        for piece in pieces {
            match piece {
                StrPiece::Text(text) => parts.push(StrPart::Text(text.clone())),
                StrPiece::Code { tokens, span } => {
                    let Some((eof, tokens)) = tokens.split_last() else {
                        continue;
                    };
                    if tokens.is_empty() {
                        return Err(Diagnostic::new(
                            Code::Syntax,
                            *span,
                            "this `${}` holds no expression",
                        ));
                    }
                    let mut inner = Parser {
                        tokens,
                        eof,
                        pos: 0,
                        text: self.text,
                        diagnostics: &mut *self.diagnostics,
                        wrapped: true,
                        no_record: false,
                        depth: self.depth,
                        semicolon_reported: self.semicolon_reported,
                    };
                    let expr = inner.expr()?;
                    if !inner.at(&TokenKind::Eof) {
                        return Err(inner.unexpected("`}`"));
                    }
                    parts.push(StrPart::Expr(expr));
                }
            }
        }
        Ok(Expr {
            kind: ExprKind::Str(parts),
            span,
        })
    }

    fn lower_name(&mut self, name: &'t str, span: Span) -> Parse<Expr> {
        self.bump();
        let next = self.peek();
        let same_line = !self.breaks_line();
        match name {
            "null" | "nil" | "undefined" => {
                return Err(Diagnostic::new(
                    Code::NullValue,
                    span,
                    format!("Muga has no `{name}`"),
                )
                .with_fix("use an `Option`: `None` for no value, and `Some(value)` otherwise"));
            }
            "try"
                if same_line && matches!(next.kind, TokenKind::Lower(_) | TokenKind::Upper(_)) =>
            {
                let operand = self.unary()?;
                let fix = format!("write `{}?`", self.text_of(operand.span));
                self.report(
                    Diagnostic::new(
                        Code::PrefixTry,
                        span,
                        "Muga has no `try` before an expression",
                    )
                    .with_fix(fix),
                );
                let span = span.to(operand.span);
                return Ok(Expr {
                    kind: ExprKind::Try(Box::new(operand)),
                    span,
                });
            }
            // `assert!(...)` and `assert_eq!(...)`.
            "assert" | "assert_eq" | "assert_ne"
                if same_line
                    && next.kind == TokenKind::Bang
                    && self.peek_at(1).kind == TokenKind::LParen =>
            {
                self.bump();
                // `assert_ne` is no function of Muga. The type checker
                // says what stands in its place, and one report is enough.
                if name != "assert_ne" {
                    self.report(
                        Diagnostic::new(
                            Code::TestForm,
                            next.span,
                            format!("Muga has no macros: `{name}` is called as a function"),
                        )
                        .with_fix(format!("write `{name}(...)`, without the `!`")),
                    );
                }
                let args = self.args()?;
                return self.call(name, span, args);
            }
            // `assert x == y`.
            "assert"
                if same_line
                    && matches!(
                        next.kind,
                        TokenKind::Lower(_)
                            | TokenKind::Upper(_)
                            | TokenKind::Int(_)
                            | TokenKind::Str(_)
                            | TokenKind::True
                            | TokenKind::False
                            | TokenKind::Bang
                    ) =>
            {
                let condition = self.expr()?;
                let whole = span.to(condition.span);
                let diagnostic =
                    Diagnostic::new(Code::TestForm, span, "`assert` is called with parentheses");
                // The checker asks for `assert_eq` where two values are
                // compared, so the fix names it right away.
                let (name, args) =
                    match condition.kind {
                        ExprKind::Binary(BinaryOp::Eq, left, right) => {
                            self.report(diagnostic.with_fix(format!(
                                "write `assert_eq({}, {})`",
                                self.text_of(left.span),
                                self.text_of(right.span)
                            )));
                            ("assert_eq", vec![*left, *right])
                        }
                        _ => {
                            self.report(diagnostic.with_fix(format!(
                                "write `assert({})`",
                                self.text_of(condition.span)
                            )));
                            ("assert", vec![condition])
                        }
                    };
                let mut call = self.call(name, span, args)?;
                call.span = whole;
                return Ok(call);
            }
            "none" if !same_line || next.kind != TokenKind::LParen => {
                self.report(
                    Diagnostic::new(Code::VariantSpelling, span, "`none` is written `None`")
                        .with_fix("write `None`"),
                );
                return Ok(variant("None", span, None));
            }
            _ => {}
        }
        if same_line {
            match next.kind {
                TokenKind::FatArrow => return Err(self.arrow_function(span)),
                TokenKind::ColonColon => {
                    return Err(Diagnostic::new(Code::Syntax, next.span, "Muga has no `::`")
                        .with_fix("call a function of a standard module with `.`, as in `json.encode(value)`"));
                }
                TokenKind::LParen => {
                    let args = self.args()?;
                    return self.call(name, span, args);
                }
                _ => {}
            }
        }
        Ok(Expr {
            kind: ExprKind::Name(name.to_string()),
            span,
        })
    }

    /// `name(args)`, where `span` covers the name.
    fn call(&mut self, name: &str, span: Span, args: Vec<Expr>) -> Parse<Expr> {
        let whole = span.to(self.prev_span());
        match name {
            "dict" | "map" if args.is_empty() => {
                return Err(empty_collection(whole, "map", "{}"));
            }
            "list" if args.is_empty() => {
                return Err(empty_collection(whole, "list", "[]"));
            }
            "ok" | "err" | "some" => {
                let better = to_pascal_case(name);
                self.report(
                    Diagnostic::new(
                        Code::VariantSpelling,
                        span,
                        format!("`{name}(...)` is written `{better}(...)`"),
                    )
                    .with_fix(format!("write `{better}`")),
                );
                let mut expr = variant(&better, span, Some(args));
                expr.span = whole;
                return Ok(expr);
            }
            _ => {}
        }
        Ok(Expr {
            kind: ExprKind::Call {
                name: Ident {
                    name: name.to_string(),
                    span,
                },
                args,
            },
            span: whole,
        })
    }

    fn upper_name(&mut self, name: &'t str, span: Span) -> Parse<Expr> {
        self.bump();
        let next = self.peek();
        if matches!(next.kind, TokenKind::Dot | TokenKind::ColonColon) {
            return Err(self.qualified(name, span));
        }
        if self.breaks_line() {
            return Ok(variant(name, span, None));
        }
        match next.kind {
            TokenKind::LBrace if !self.no_record => self.record_literal(name, span),
            TokenKind::LParen => {
                let args = self.args()?;
                let mut expr = variant(name, span, Some(args));
                expr.span = span.to(self.prev_span());
                Ok(expr)
            }
            _ => Ok(variant(name, span, None)),
        }
    }

    /// `Name.member` and `Name::member`, which Muga does not have.
    fn qualified(&self, name: &str, span: Span) -> Diagnostic {
        let separator = self.peek();
        let member = self.peek_at(1);
        let whole = span.to(member.span);
        match &member.kind {
            TokenKind::Upper(variant) => Diagnostic::new(
                Code::QualifiedVariant,
                whole,
                format!("a variant is written without the name of its type: `{variant}`"),
            )
            .with_fix(format!("write `{variant}`")),
            TokenKind::Lower(function) if function == "new" => match name {
                "Map" | "HashMap" | "BTreeMap" | "Dict" | "Object" => {
                    empty_collection(whole, "map", "{}")
                }
                "List" | "Vec" | "Array" | "ArrayList" => empty_collection(whole, "list", "[]"),
                "String" => Diagnostic::new(
                    Code::EmptyCollectionSpelling,
                    whole,
                    "an empty string is written `\"\"`",
                )
                .with_fix("write `\"\"`"),
                _ => no_type_calls(name, separator),
            },
            _ => no_type_calls(name, separator),
        }
    }

    fn record_literal(&mut self, name: &str, span: Span) -> Parse<Expr> {
        self.bump();
        let fields = self.wrapped(|p| p.list(&TokenKind::RBrace, Self::field_value))?;
        self.expect(&TokenKind::RBrace, "`,` or `}`")?;
        Ok(Expr {
            kind: ExprKind::Record {
                name: Ident {
                    name: name.to_string(),
                    span,
                },
                fields,
            },
            span: span.to(self.prev_span()),
        })
    }

    /// `field: value` in a record literal.
    fn field_value(&mut self) -> Parse<(Ident, Expr)> {
        let token = self.peek();
        let TokenKind::Lower(name) = &token.kind else {
            return Err(self.unexpected("the name of a field"));
        };
        self.bump();
        if !self.eat(&TokenKind::Colon) {
            return Err(Diagnostic::new(
                Code::Syntax,
                token.span,
                format!("the field `{name}` needs a value"),
            )
            .with_fix(format!("write `{name}: {name}`")));
        }
        let value = self.expr()?;
        Ok((
            Ident {
                name: name.clone(),
                span: token.span,
            },
            value,
        ))
    }

    fn parenthesized(&mut self) -> Parse<Expr> {
        let open = self.bump();
        if self.closes_before_fat_arrow() {
            return Err(self.arrow_function(open.span));
        }
        if self.at(&TokenKind::RParen) {
            let close = self.bump();
            let span = open.span.to(close.span);
            self.report(
                Diagnostic::new(Code::VariantSpelling, span, "`()` is written `unit`")
                    .with_fix("write `unit`"),
            );
            return Ok(Expr {
                kind: ExprKind::Unit,
                span,
            });
        }
        let inner = self.wrapped(Self::expr)?;
        if self.at(&TokenKind::Comma) {
            return Err(Diagnostic::new(
                Code::Tuple,
                open.span.to(self.peek().span),
                "Muga has no tuples",
            )
            .with_fix("declare a record, and group the values in it"));
        }
        let close = self.expect(&TokenKind::RParen, "`)`")?;
        Ok(Expr {
            kind: inner.kind,
            span: open.span.to(close.span),
        })
    }

    /// After `(`: whether the matching `)` is followed by `=>`, as in
    /// `(a, b) => ...`.
    fn closes_before_fat_arrow(&self) -> bool {
        let mut open = 0usize;
        for ahead in 0..64 {
            let token = self.peek_at(ahead);
            match token.kind {
                TokenKind::LParen => open += 1,
                TokenKind::RParen if open == 0 => {
                    return self.peek_at(ahead + 1).kind == TokenKind::FatArrow;
                }
                TokenKind::RParen => open -= 1,
                TokenKind::Eof => return false,
                _ => {}
            }
        }
        false
    }

    fn list_literal(&mut self) -> Parse<Expr> {
        let open = self.bump();
        if self.at(&TokenKind::Colon) && self.peek_at(1).kind == TokenKind::RBracket {
            let whole = open.span.to(self.peek_at(1).span);
            return Err(empty_collection(whole, "map", "{}"));
        }
        let items = self.wrapped(|p| p.list(&TokenKind::RBracket, Self::expr))?;
        let close = self.expect(&TokenKind::RBracket, "`,` or `]`")?;
        Ok(Expr {
            kind: ExprKind::List(items),
            span: open.span.to(close.span),
        })
    }

    fn map_literal(&mut self) -> Parse<Expr> {
        let open = self.bump();
        let entries = self.wrapped(|p| p.list(&TokenKind::RBrace, Self::map_entry))?;
        let close = self.expect(&TokenKind::RBrace, "`,` or `}`")?;
        Ok(Expr {
            kind: ExprKind::Map(entries),
            span: open.span.to(close.span),
        })
    }

    fn map_entry(&mut self) -> Parse<(Expr, Expr)> {
        let key = self.expr()?;
        self.expect(&TokenKind::Colon, "`:` after the key of a map entry")?;
        let value = self.expr()?;
        Ok((key, value))
    }

    fn lambda(&mut self) -> Parse<Expr> {
        let start = self.bump().span;
        if matches!(self.kind(), TokenKind::Lower(_) | TokenKind::Upper(_)) {
            return Err(Diagnostic::new(
                Code::Syntax,
                start,
                "a named function is declared at the top level, not inside an expression",
            ));
        }
        self.expect(&TokenKind::LParen, "`(`")?;
        let params = self.wrapped(|p| p.list(&TokenKind::RParen, Self::lambda_param))?;
        self.expect(&TokenKind::RParen, "`,` or `)`")?;
        if self.at(&TokenKind::Colon) || self.at(&TokenKind::Arrow) {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                "an anonymous function does not state its return type",
            )
            .with_fix("write `fn(x) { ... }`"));
        }
        let body = self.block()?;
        let span = start.to(body.span);
        Ok(Expr {
            kind: ExprKind::Lambda { params, body },
            span,
        })
    }

    fn lambda_param(&mut self) -> Parse<Ident> {
        let name = self.value_name("a parameter name")?;
        if self.at(&TokenKind::Colon) {
            return Err(self.not_yet(
                self.peek().span,
                "type annotations on the parameters of an anonymous function",
            ));
        }
        Ok(name)
    }

    fn if_expr(&mut self) -> Parse<Expr> {
        self.if_branch(1)
    }

    /// An `if`. `branch` counts it among the `else if` branches of one
    /// chain, which is as long as its author wrote it and not nested.
    fn if_branch(&mut self, branch: usize) -> Parse<Expr> {
        let start = self.bump().span;
        if self.at(&TokenKind::Let) {
            return Err(
                Diagnostic::new(Code::IfLet, start.to(self.peek().span), "Muga has no `if let`")
                    .with_fix(
                        "on an `Option`, use `.or(default)`, `.or_err(\"message\")?`, or `match`; on a `Result`, use `?` or `match`",
                    ),
            );
        }
        let cond = self.condition()?;
        let then = self.block()?;
        let mut otherwise = None;
        let next = self.peek();
        if next.kind == TokenKind::Else {
            if self.breaks_line() {
                self.report(
                    Diagnostic::new(
                        Code::Layout,
                        next.span,
                        "this `else` starts a line, so it does not continue the `if` before it",
                    )
                    .with_fix("write `} else {` on one line"),
                );
            }
            self.bump();
            if self.at(&TokenKind::If) {
                if branch >= MAX_CHAIN {
                    return Err(Diagnostic::new(
                        Code::TooDeep,
                        self.peek().span,
                        format!("this `if` has more than {MAX_CHAIN} branches"),
                    )
                    .with_fix("move some of the branches into a function"));
                }
                let nested = self.if_branch(branch + 1)?;
                otherwise = Some(Else::If(Box::new(nested)));
            } else {
                otherwise = Some(Else::Block(self.block()?));
            }
        } else if let TokenKind::Lower(word) = &next.kind
            && matches!(word.as_str(), "elif" | "elsif" | "elseif")
            && !self.breaks_line()
        {
            return Err(
                Diagnostic::new(Code::Syntax, next.span, format!("Muga has no `{word}`"))
                    .with_fix("write `else if`"),
            );
        }
        let span = start.to(self.prev_span());
        Ok(Expr {
            kind: ExprKind::If {
                cond: Box::new(cond),
                then,
                otherwise,
            },
            span,
        })
    }

    // ----- `match` -----

    fn match_expr(&mut self) -> Parse<Expr> {
        let start = self.bump().span;
        let subject = self.condition()?;
        let open = self.peek();
        if open.kind != TokenKind::LBrace {
            return Err(self.unexpected("`{` and the arms of the `match`"));
        }
        if self.breaks_line() {
            self.report(
                Diagnostic::new(
                    Code::Layout,
                    open.span,
                    "this `{` starts a line, so it does not continue the line before it",
                )
                .with_fix("put the `{` at the end of the line before it"),
            );
        }
        self.bump();
        self.enter()?;
        let arms = self.wrapped(|p| p.arms(open.span));
        self.leave();
        let arms = arms?;
        let close = self.bump();
        Ok(Expr {
            kind: ExprKind::Match {
                subject: Box::new(subject),
                arms,
            },
            span: start.to(close.span),
        })
    }

    /// The arms of a `match`, up to its `}`. A comma ends each arm, and the
    /// last one may go without it.
    fn arms(&mut self, open: Span) -> Parse<Vec<Arm>> {
        let mut arms = Vec::new();
        loop {
            match self.kind() {
                TokenKind::RBrace => return Ok(arms),
                TokenKind::Eof => {
                    return Err(Diagnostic::new(
                        Code::Syntax,
                        open,
                        "this `{` is never closed",
                    ));
                }
                _ => {}
            }
            arms.push(self.arm()?);
            if self.at(&TokenKind::Assign) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "an assignment is a statement, and an arm without a block holds one expression",
                )
                .with_fix("put the assignment in a block, as in `=> { count = count + 1 },`"));
            }
            if !self.eat(&TokenKind::Comma) && !self.at(&TokenKind::RBrace) {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.prev_span(),
                    "the arms of a `match` are separated by commas",
                )
                .with_fix("end each arm with `,`, also an arm that ends with `}`"));
            }
        }
    }

    fn arm(&mut self) -> Parse<Arm> {
        let pattern = self.pattern()?;
        let next = self.peek();
        let habit = match next.kind {
            TokenKind::FatArrow => None,
            TokenKind::If => Some((
                "an arm of a `match` has no condition",
                "test the condition inside the arm, with `if`",
            )),
            TokenKind::Pipe => Some((
                "an arm of a `match` has one pattern",
                "write one arm for each variant, or `_` for all the others",
            )),
            TokenKind::Arrow | TokenKind::Colon => Some((
                "an arm of a `match` is written `pattern => value`",
                "write `=>` after the pattern",
            )),
            _ => return Err(self.unexpected("`=>`")),
        };
        if let Some((message, fix)) = habit {
            return Err(Diagnostic::new(Code::Pattern, next.span, message).with_fix(fix));
        }
        self.bump();
        let body = if self.at(&TokenKind::LBrace) {
            let starts_a_map = matches!(self.peek_at(1).kind, TokenKind::Str(_))
                && self.peek_at(2).kind == TokenKind::Colon;
            if starts_a_map {
                return Err(Diagnostic::new(
                    Code::Syntax,
                    self.peek().span,
                    "after `=>`, a `{` starts a block, so a map cannot start here",
                )
                .with_fix("put the map in parentheses, as in `=> ({\"key\": value})`"));
            }
            ArmBody::Block(self.block()?)
        } else {
            ArmBody::Expr(self.expr()?)
        };
        Ok(Arm { pattern, body })
    }

    /// A pattern: a variant, or `_` for every value (D-52).
    fn pattern(&mut self) -> Parse<Pattern> {
        let token = self.peek();
        let span = token.span;
        let compares_a_value = || {
            Diagnostic::new(
                Code::Pattern,
                span,
                "a pattern names a variant: `match` does not compare a value with a number, a text, or a `Bool`",
            )
            .with_fix("use an `if` chain, as in `if x == 1 { ... } else { ... }`")
        };
        match &token.kind {
            TokenKind::Lower(name) if name == "_" => {
                self.bump();
                Ok(Pattern {
                    kind: PatternKind::Any,
                    span,
                })
            }
            TokenKind::Upper(name) => {
                self.bump();
                if matches!(self.kind(), TokenKind::Dot | TokenKind::ColonColon) {
                    return Err(self.qualified(name, span));
                }
                let name = Ident {
                    name: name.clone(),
                    span,
                };
                let value = match self.kind() {
                    TokenKind::LParen => {
                        self.bump();
                        let value = self.pattern_value()?;
                        if self.at(&TokenKind::Comma) {
                            return Err(Diagnostic::new(
                                Code::Pattern,
                                self.peek().span,
                                "a variant holds one value",
                            ));
                        }
                        self.expect(&TokenKind::RParen, "`)`")?;
                        Some(value)
                    }
                    TokenKind::LBrace => {
                        return Err(self.not_yet(self.peek().span, "a pattern with fields"));
                    }
                    _ => None,
                };
                Ok(Pattern {
                    kind: PatternKind::Variant { name, value },
                    span: span.to(self.prev_span()),
                })
            }
            TokenKind::Int(_)
            | TokenKind::IntLimit
            | TokenKind::Str(_)
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Minus => Err(compares_a_value()),
            TokenKind::Lower(name) => Err(Diagnostic::new(
                Code::Pattern,
                span,
                format!("`{name}` is not a pattern: a pattern is a variant, or `_` for every other value"),
            )
            .with_fix("write `_`; the value itself is the one that the `match` started from")),
            TokenKind::Else => Err(Diagnostic::new(
                Code::Pattern,
                span,
                "the arm for every other value is written `_ => ...`",
            )
            .with_fix("write `_` in place of `else`")),
            _ => Err(self.unexpected("a pattern, such as `Some(value)` or `_`")),
        }
    }

    /// What stands inside the parentheses of a pattern: a name for the
    /// value that the variant holds, or `_`.
    fn pattern_value(&mut self) -> Parse<Binding> {
        let token = self.peek();
        match &token.kind {
            TokenKind::Lower(name) if name == "_" => {
                self.bump();
                Ok(Binding::Ignored)
            }
            TokenKind::Lower(_) => self.value_name("a name").map(Binding::Name),
            TokenKind::Upper(_) => Err(Diagnostic::new(
                Code::Pattern,
                token.span,
                "a pattern does not hold another pattern",
            )
            .with_fix(
                "name the value, as in `Some(value)`, and use `match` on `value` inside the arm",
            )),
            TokenKind::Int(_)
            | TokenKind::IntLimit
            | TokenKind::Str(_)
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Minus => Err(Diagnostic::new(
                Code::Pattern,
                token.span,
                "a pattern does not compare the value that a variant holds",
            )
            .with_fix(
                "name the value, as in `Some(value)`, and compare it inside the arm with `if`",
            )),
            _ => Err(self.unexpected("a name or `_`")),
        }
    }

    /// `break` or `continue`. Neither takes a label or a value.
    fn loop_exit(&mut self) -> Parse<Expr> {
        let token = self.bump();
        let (kind, word) = match token.kind {
            TokenKind::Break => (ExprKind::Break, "break"),
            _ => (ExprKind::Continue, "continue"),
        };
        let follows = matches!(
            self.kind(),
            TokenKind::Lower(_) | TokenKind::Upper(_) | TokenKind::Int(_) | TokenKind::Str(_)
        );
        if follows && !self.breaks_line() {
            return Err(Diagnostic::new(
                Code::Syntax,
                self.peek().span,
                format!("`{word}` takes no label and no value"),
            )
            .with_fix(format!(
                "write `{word}` alone: it acts on the innermost loop"
            )));
        }
        Ok(Expr {
            kind,
            span: token.span,
        })
    }

    fn return_expr(&mut self) -> Parse<Expr> {
        let start = self.bump().span;
        let ends_here = self.breaks_line()
            || matches!(
                self.kind(),
                TokenKind::RBrace | TokenKind::RParen | TokenKind::Eof
            );
        if ends_here {
            return Err(
                Diagnostic::new(Code::MissingValue, start, "`return` needs a value")
                    .with_fix("write `return unit` in a function that returns `Unit`"),
            );
        }
        let value = self.expr()?;
        let span = start.to(value.span);
        Ok(Expr {
            kind: ExprKind::Return(Box::new(value)),
            span,
        })
    }
}

fn variant(name: &str, span: Span, args: Option<Vec<Expr>>) -> Expr {
    Expr {
        kind: ExprKind::Variant {
            name: Ident {
                name: name.to_string(),
                span,
            },
            args,
        },
        span,
    }
}

fn empty_collection(span: Span, what: &str, literal: &str) -> Diagnostic {
    Diagnostic::new(
        Code::EmptyCollectionSpelling,
        span,
        format!("an empty {what} is written `{literal}`"),
    )
    .with_fix(format!("write `{literal}`"))
}

/// `Name.member(...)` and `Name::member(...)`. Nothing is called through
/// the name of a type. For a capability type, the fix names the fake that a
/// test makes.
fn no_type_calls(name: &str, separator: &Token) -> Diagnostic {
    let diagnostic = if separator.kind == TokenKind::ColonColon {
        Diagnostic::new(Code::Syntax, separator.span, "Muga has no `::`")
    } else {
        Diagnostic::new(
            Code::Syntax,
            separator.span,
            "nothing can be called or read through the name of a type",
        )
    };
    match builtins::fake_for_type(name) {
        Some(function) => diagnostic.with_fix(format!(
            "a function takes a `{name}` as a parameter; inside a `test` block, `fake.{function}(...)` makes one"
        )),
        None => diagnostic,
    }
}

const COMPARISON: u8 = 3;

/// The binary operator a token stands for, and its precedence. A higher
/// precedence binds tighter.
fn binary_operator(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    let operator = match kind {
        TokenKind::OrOr => (BinaryOp::Or, 1),
        TokenKind::AndAnd => (BinaryOp::And, 2),
        TokenKind::EqEq => (BinaryOp::Eq, COMPARISON),
        TokenKind::NotEq => (BinaryOp::Ne, COMPARISON),
        TokenKind::Lt => (BinaryOp::Lt, COMPARISON),
        TokenKind::LtEq => (BinaryOp::Le, COMPARISON),
        TokenKind::Gt => (BinaryOp::Gt, COMPARISON),
        TokenKind::GtEq => (BinaryOp::Ge, COMPARISON),
        TokenKind::Plus => (BinaryOp::Add, 4),
        TokenKind::Minus => (BinaryOp::Sub, 4),
        TokenKind::Star => (BinaryOp::Mul, 5),
        TokenKind::Slash => (BinaryOp::Div, 5),
        TokenKind::Percent => (BinaryOp::Rem, 5),
        _ => return None,
    };
    Some(operator)
}

/// `LoadConfig` and `totalLines` become `load_config` and `total_lines`.
fn to_snake_case(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut snake = String::new();
    for (i, &ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() {
            let after_lower =
                i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let starts_word = i > 0
                && chars[i - 1].is_ascii_uppercase()
                && chars.get(i + 1).is_some_and(char::is_ascii_lowercase);
            if after_lower || starts_word {
                snake.push('_');
            }
            snake.push(ch.to_ascii_lowercase());
        } else {
            snake.push(ch);
        }
    }
    snake
}

/// `user_info` and `user` become `UserInfo` and `User`.
fn to_pascal_case(name: &str) -> String {
    let mut pascal = String::new();
    for word in name.split('_') {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            pascal.push(first.to_ascii_uppercase());
            pascal.push_str(chars.as_str());
        }
    }
    pascal
}

/// The type that a lowercase type name most likely stands for.
fn type_name_for(name: &str) -> String {
    let known = match name {
        "int" | "i32" | "i64" | "integer" | "number" => "Int",
        "str" | "string" => "String",
        "bool" | "boolean" => "Bool",
        "float" | "f64" | "double" => "Float",
        "void" => "Unit",
        _ => return to_pascal_case(name),
    };
    known.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    fn parse_text(text: &str) -> (Option<Module>, Vec<Diagnostic>) {
        let mut diagnostics = Vec::new();
        let tokens = lex(text, &mut diagnostics);
        let module = parse(&tokens, text, &mut diagnostics);
        (module, diagnostics)
    }

    fn codes(text: &str) -> Vec<Code> {
        parse_text(text).1.iter().map(|d| d.code).collect()
    }

    #[test]
    fn the_smallest_int_is_written_with_its_sign() {
        let stmts = body_of("fn f(): Int {\n  -9223372036854775808\n}\n");
        assert!(
            matches!(
                stmts.as_slice(),
                [Stmt::Expr(Expr {
                    kind: ExprKind::Int(i64::MIN),
                    ..
                })]
            ),
            "the body is not the smallest `Int`"
        );
        assert_eq!(
            codes("fn f(): Int {\n  9223372036854775808\n}\n"),
            vec![Code::InvalidNumber]
        );
    }

    #[test]
    fn a_long_chain_is_too_long_and_not_too_deep() {
        let sum = vec!["1"; MAX_CHAIN + 2].join(" + ");
        let (_, diagnostics) = parse_text(&format!("fn f(): Int {{\n  {sum}\n}}\n"));
        let [diagnostic] = diagnostics.as_slice() else {
            panic!("expected one diagnostic, found {diagnostics:#?}");
        };
        assert!(diagnostic.message.contains("joins more than 250 parts"));

        let branches = |count: usize| {
            let mut text = String::from("fn f(n: Int): Int {\n  if n == 0 {\n    0\n  }");
            for branch in 1..count {
                text.push_str(&format!(" else if n == {branch} {{\n    {branch}\n  }}"));
            }
            text.push_str(" else {\n    -1\n  }\n}\n");
            text
        };
        assert_eq!(codes(&branches(MAX_CHAIN)), Vec::new());
        let (_, diagnostics) = parse_text(&branches(MAX_CHAIN + 1));
        let [diagnostic] = diagnostics.as_slice() else {
            panic!("expected one diagnostic, found {diagnostics:#?}");
        };
        assert!(diagnostic.message.contains("more than 250 branches"));
    }

    #[test]
    fn an_argument_with_a_name_is_answered() {
        let (_, named) = parse_text("fn f(): Int {\n  g(count: 1)\n}\n");
        assert!(
            matches!(named.as_slice(), [d] if d.message.contains("not written with a name")),
            "{named:#?}"
        );
        let (_, with) = parse_text("fn f(u: User): User {\n  u.with(age: 31)\n}\n");
        assert!(
            matches!(with.as_slice(), [d] if d.code == Code::NotSupportedYet && d.message.contains("`with`")),
            "{with:#?}"
        );
        let (_, element) = parse_text("fn f(): Unit {\n  m[\"a\"] = 1\n}\n");
        assert!(
            matches!(element.as_slice(), [d] if d.fix.as_deref().is_some_and(|fix| fix.contains(".set(key, value)"))),
            "{element:#?}"
        );
    }

    fn body_of(text: &str) -> Vec<Stmt> {
        let (module, diagnostics) = parse_text(text);
        assert_eq!(diagnostics, Vec::new(), "{text}");
        let mut items = module.expect("the module parses").items;
        match items.pop() {
            Some(Item::Fn(function)) => function.body.stmts,
            _ => panic!("expected a function in {text}"),
        }
    }

    #[test]
    fn the_reference_solutions_parse() {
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
            let (module, diagnostics) = parse_text(text);
            assert_eq!(diagnostics, Vec::new());
            assert!(module.is_some());
        }
    }

    #[test]
    fn a_line_continues_after_an_operator_and_before_a_dot() {
        let stmts = body_of("fn f(): Int {\n  let x = 1 +\n    2\n  x\n    .abs()\n}\n");
        assert_eq!(stmts.len(), 2);
        assert!(matches!(
            &stmts[1],
            Stmt::Expr(Expr {
                kind: ExprKind::MethodCall { .. },
                ..
            })
        ));
    }

    #[test]
    fn break_and_continue_stand_alone() {
        let alone = "fn f(items: List[Int]): Int {\n  for item in items {\n    if item > 1 { break }\n    continue\n  }\n  0\n}\n";
        assert_eq!(codes(alone), Vec::new());
        // A label or a value after the word is a habit from other
        // languages.
        for habit in ["break outer", "continue outer", "break 1", "break \"done\""] {
            let text = format!("fn f(): Int {{\n  while true {{\n    {habit}\n  }}\n  0\n}}\n");
            let (_, diagnostics) = parse_text(&text);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for `{habit}`, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::Syntax);
            assert!(
                diagnostic.message.contains("takes no label and no value"),
                "{diagnostic:#?}"
            );
        }
    }

    #[test]
    fn a_line_break_ends_a_statement() {
        let stmts = body_of("fn f(): Unit {\n  g()\n  (h())\n}\n");
        assert_eq!(stmts.len(), 2);
    }

    #[test]
    fn multiplication_binds_tighter_than_comparison_and_logic() {
        let stmts = body_of("fn f(): Bool {\n  a + b * 2 < c && d || e\n}\n");
        let Stmt::Expr(expr) = &stmts[0] else {
            panic!("expected an expression");
        };
        let ExprKind::Binary(BinaryOp::Or, left, _) = &expr.kind else {
            panic!("expected `||` at the top");
        };
        let ExprKind::Binary(BinaryOp::And, left, _) = &left.kind else {
            panic!("expected `&&` under `||`");
        };
        assert!(matches!(left.kind, ExprKind::Binary(BinaryOp::Lt, _, _)));
    }

    #[test]
    fn a_capitalized_name_before_a_block_is_not_a_record_literal() {
        let stmts = body_of("fn f(): Unit {\n  if x == None {\n    g()\n  }\n}\n");
        assert_eq!(stmts.len(), 1);
    }

    #[test]
    fn habits_from_other_languages_are_reported_and_parsing_goes_on() {
        let text = "\
fn f(a: Int) -> Int {
  const b = 1;
  var c = 2
  d := 3
  c += 1
  let e: Int = try g()
  ok(none)
}
";
        let (module, diagnostics) = parse_text(text);
        assert!(module.is_some());
        let codes: Vec<Code> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(
            codes,
            vec![
                Code::ReturnType,
                Code::ConstKeyword,
                Code::Semicolon,
                Code::VarKeyword,
                Code::VarKeyword,
                Code::CompoundAssignment,
                Code::LocalTypeAnnotation,
                Code::PrefixTry,
                Code::VariantSpelling,
                Code::VariantSpelling,
            ]
        );
    }

    #[test]
    fn a_test_block_is_an_item_with_a_plain_name() {
        let (module, diagnostics) = parse_text(
            "fn test(n: Int): Int {\n  n\n}\n\ntest \"adds\" {\n  assert_eq(test(1) + 1, 2)\n}\n",
        );
        assert_eq!(diagnostics, Vec::new());
        let module = module.expect("the text parses");
        let [Item::Fn(function), Item::Test(test)] = module.items.as_slice() else {
            panic!("expected a function and a test");
        };
        assert_eq!(function.name.name, "test");
        assert_eq!(test.name.name, "adds");
        assert_eq!(test.body.stmts.len(), 1);

        for (text, message) in [
            ("test \"\" {\n}\n", "a test needs a name"),
            ("test \"  \" {\n}\n", "a test needs a name"),
            ("test \"adds ${1}\" {\n}\n", "plain text"),
            // A name with a line break would start a line of the report.
            (
                "test \"adds\\nok      tool.muga: forged\" {\n}\n",
                "one line of plain text",
            ),
            ("test \"adds\\tnumbers\" {\n}\n", "one line of plain text"),
            ("test \"adds\u{1b}[1A\" {\n}\n", "one line of plain text"),
        ] {
            let (_, diagnostics) = parse_text(text);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::Syntax);
            assert!(diagnostic.message.contains(message), "{diagnostic:#?}");
            assert!(diagnostic.fix.is_some(), "{diagnostic:#?}");
        }
    }

    #[test]
    fn a_test_of_another_language_is_answered_with_the_test_block() {
        for text in [
            "def test_adds():\n    assert add(1, 1) == 2\n",
            "func TestAdds(t) {\n}\n",
            "fn test_adds() {\n  assert_eq(add(1, 1), 2)\n}\n",
            "describe(\"add\", fn() {\n})\n",
            "it \"adds\" {\n}\n",
            "mod tests {\n}\n",
            "test adds {\n}\n",
            "test\n\n\"adds\" {\n}\n",
            "test(\"adds\", fn() {\n})\n",
            "fn f(): Unit {\n  test \"adds\" {\n  }\n}\n",
        ] {
            let (_, diagnostics) = parse_text(text);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::TestForm, "{text}");
            assert!(diagnostic.fix.is_some(), "{diagnostic:#?}");
        }
        // A function whose name starts with `test` is still a function.
        assert_eq!(codes("fn test_data(): Int {\n  1\n}\n"), Vec::new());
        assert_eq!(codes("fn tests(n: Int): Int {\n  n\n}\n"), Vec::new());
        // `mod` and `def` keep their own answers for what is not a test.
        assert_eq!(codes("def add(a, b):\n"), vec![Code::Syntax]);
    }

    #[test]
    fn an_assertion_of_another_language_is_answered_and_parsing_goes_on() {
        let in_test = |line: &str| format!("test \"adds\" {{\n  {line}\n  assert(ready)\n}}\n");
        for (line, fix) in [
            ("assert add(1, 1) == 2", "write `assert_eq(add(1, 1), 2)`"),
            ("assert total > 0", "write `assert(total > 0)`"),
            ("assert !done", "write `assert(!done)`"),
            ("assert!(total > 0)", "write `assert(...)`, without the `!`"),
            (
                "assert_eq!(total, 2)",
                "write `assert_eq(...)`, without the `!`",
            ),
        ] {
            let (module, diagnostics) = parse_text(&in_test(line));
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {line}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::TestForm, "{line}");
            assert_eq!(diagnostic.fix.as_deref(), Some(fix), "{line}");
            // The rest of the block is still read.
            let module = module.expect("the text parses");
            let [Item::Test(test)] = module.items.as_slice() else {
                panic!("expected a test");
            };
            assert_eq!(test.body.stmts.len(), 2, "{line}");
        }
        // A variable that is named `assert` on a line of its own is not a
        // call without parentheses.
        assert_eq!(codes(&in_test("assert(total > 0)")), Vec::new());
        // `assert_ne` is no function of Muga, with or without the `!`. The
        // type checker says so once, with what to write in its place.
        assert_eq!(codes(&in_test("assert_ne!(total, 0)")), Vec::new());
    }

    #[test]
    fn a_call_on_a_capability_type_is_answered_with_its_fake() {
        for (call, fix) in [
            ("ReadFiles.memory({})", Some("`fake.read_files(...)`")),
            ("WriteFiles.memory()", Some("`fake.write_files(...)`")),
            ("Stdout::capture()", Some("`fake.stdout(...)`")),
            ("Command.fake({})", Some("`fake.command(...)`")),
            ("Env.of({})", Some("`fake.env(...)`")),
            ("Point.origin()", None),
        ] {
            let text = format!("test \"x\" {{\n  let made = {call}\n}}\n");
            let (_, diagnostics) = parse_text(&text);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {call}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::Syntax, "{call}");
            match fix {
                Some(fix) => assert!(
                    diagnostic
                        .fix
                        .as_deref()
                        .is_some_and(|shown| shown.contains(fix)),
                    "{diagnostic:#?}"
                ),
                None => assert_eq!(diagnostic.fix, None, "{call}"),
            }
        }
    }

    #[test]
    fn habits_that_have_no_muga_reading_stop_the_item() {
        let cases = [
            ("fn f(): Unit {\n  let x = null\n}\n", Code::NullValue),
            ("fn f(): Unit {\n  let (a, b) = g()\n}\n", Code::Tuple),
            ("fn f(): Unit {\n  let p = (1, 2)\n}\n", Code::Tuple),
            ("fn f(): Unit {\n  xs.map(x => x)\n}\n", Code::ArrowFunction),
            (
                "fn f(): Unit {\n  xs.map((a, b) => a)\n}\n",
                Code::ArrowFunction,
            ),
            ("fn f(): Unit {\n  xs.map(|x| x)\n}\n", Code::ArrowFunction),
            (
                "fn f(): Unit {\n  if let Some(x) = y {\n  }\n}\n",
                Code::IfLet,
            ),
            (
                "fn f(): Unit {\n  let m = Map.new()\n}\n",
                Code::EmptyCollectionSpelling,
            ),
            (
                "fn f(): Unit {\n  let m = HashMap::new()\n}\n",
                Code::EmptyCollectionSpelling,
            ),
            (
                "fn f(): Unit {\n  let m = dict()\n}\n",
                Code::EmptyCollectionSpelling,
            ),
            (
                "fn f(): Unit {\n  let m = [:]\n}\n",
                Code::EmptyCollectionSpelling,
            ),
            (
                "fn f(): Unit {\n  let s = Shape.Circle(r)\n}\n",
                Code::QualifiedVariant,
            ),
            (
                "fn f(): Unit {\n  let s = Shape::Circle(r)\n}\n",
                Code::QualifiedVariant,
            ),
            ("import json\n", Code::ImportStandardModule),
            ("fn f(): Unit {\n  u.age = 31\n}\n", Code::NotAssignable),
            ("fn f(): Unit {\n  return\n}\n", Code::MissingValue),
            ("fn f(): Unit {\n  let x = 1.5\n}\n", Code::NotSupportedYet),
            ("enum Shape { Circle(Int) }\n", Code::NotSupportedYet),
            ("enum Shape { Rect { w: Int } }\n", Code::NotSupportedYet),
        ];
        for (text, code) in cases {
            let (module, diagnostics) = parse_text(text);
            assert!(module.is_none(), "{text}");
            let codes: Vec<Code> = diagnostics.iter().map(|d| d.code).collect();
            assert_eq!(codes, vec![code], "{text}");
        }
    }

    /// A top-level constant and a `self` function come after v1 (D-62). The
    /// diagnostic for each shows the form that v1 has.
    #[test]
    fn a_constant_and_a_self_function_show_the_form_of_v1() {
        for (text, what, fix) in [
            (
                "let limit = 80\n",
                "top-level constants",
                "as in `fn limit(): Int { 80 }`, and call it as `limit()`",
            ),
            (
                "const LIMIT = 80\n",
                "top-level constants",
                "as in `fn limit(): Int { 80 }`, and call it as `limit()`",
            ),
            (
                "fn is_adult(self: User): Bool {\n  self.age > 17\n}\n",
                "`self` functions",
                "as in `fn is_adult(user: User): Bool`, and call it as `is_adult(user)`",
            ),
        ] {
            let (module, diagnostics) = parse_text(text);
            assert!(module.is_none(), "{text}");
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::NotSupportedYet, "{text}");
            assert_eq!(
                diagnostic.message,
                format!("this version of muga does not support {what} yet"),
                "{text}"
            );
            let found = diagnostic.fix.as_deref().unwrap_or("");
            assert!(found.contains(fix), "{text}: {found}");
        }

        // The forms that the fixes show are programs of v1.
        let (module, diagnostics) = parse_text(
            "record User { age: Int }\n\nfn limit(): Int { 80 }\n\nfn is_adult(user: User): Bool {\n  user.age > limit()\n}\n",
        );
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        assert!(module.is_some());
    }

    /// A program of v1 is one file (D-61), and the diagnostic for an
    /// `import` of another file says so.
    #[test]
    fn an_import_of_a_file_says_that_a_program_is_one_file() {
        for text in [
            "import config\n\nfn f(): Unit {\n}\n",
            "import \"config.muga\"\n",
            "import config.load\n",
        ] {
            let (module, diagnostics) = parse_text(text);
            assert!(module.is_none(), "{text}");
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::NotSupportedYet, "{text}");
            assert!(diagnostic.message.contains("`import`"), "{text}");
            let fix = diagnostic.fix.as_deref().unwrap_or("");
            assert!(
                fix.contains("a program of this version is one file"),
                "{text}"
            );
        }
    }

    #[test]
    fn an_enum_lists_its_variants_between_commas() {
        let (module, diagnostics) = parse_text("enum Mode {\n  Dev,\n  Test,\n  Prod,\n}\n");
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        let items = module.expect("the enum parses").items;
        let [Item::Enum(declaration)] = items.as_slice() else {
            panic!("expected one enum");
        };
        assert_eq!(declaration.name.name, "Mode");
        let variants: Vec<&str> = declaration
            .variants
            .iter()
            .map(|variant| variant.name.as_str())
            .collect();
        assert_eq!(variants, ["Dev", "Test", "Prod"]);

        let (one_line, diagnostics) = parse_text("enum Mode { Dev, Prod }\n");
        assert!(one_line.is_some(), "{diagnostics:#?}");

        // What other languages write in an enum.
        for (text, message) in [
            ("enum Mode {\n  Dev\n  Prod\n}\n", "separated by commas"),
            ("enum Mode { Dev | Prod }\n", "separated by commas"),
            ("enum Mode {}\n", "has no variant"),
            ("enum Mode { Dev = 1 }\n", "no number or text of its own"),
            ("enum Mode[T] { Dev }\n", "cannot have type parameters"),
        ] {
            let (module, diagnostics) = parse_text(text);
            assert!(module.is_none(), "{text}");
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::Syntax, "{text}");
            assert!(diagnostic.message.contains(message), "{diagnostic:#?}");
        }
        let (_, case) = parse_text("enum mode { dev }\n");
        assert_eq!(
            case.iter().map(|d| d.code).collect::<Vec<_>>(),
            vec![Code::NameCase, Code::NameCase]
        );
        assert!(case[1].message.contains("which variants use"), "{case:#?}");
    }

    #[test]
    fn a_match_has_arms_with_a_pattern_and_a_value_or_a_block() {
        let stmts = body_of(
            "fn f(): Int {\n  match load(x) {\n    Ok(text) => text.len(),\n    Err(_) => {\n      g()\n      0\n    },\n    _ => 1\n  }\n}\n",
        );
        let [Stmt::Expr(whole)] = stmts.as_slice() else {
            panic!("expected one expression");
        };
        let ExprKind::Match { subject, arms } = &whole.kind else {
            panic!("expected a `match`");
        };
        assert!(matches!(subject.kind, ExprKind::Call { .. }));
        let [first, second, third] = arms.as_slice() else {
            panic!("expected three arms");
        };
        assert!(matches!(
            &first.pattern.kind,
            PatternKind::Variant { name, value: Some(Binding::Name(bound)) }
                if name.name == "Ok" && bound.name == "text"
        ));
        assert!(matches!(first.body, ArmBody::Expr(_)));
        assert!(matches!(
            &second.pattern.kind,
            PatternKind::Variant {
                value: Some(Binding::Ignored),
                ..
            }
        ));
        assert!(matches!(&second.body, ArmBody::Block(block) if block.stmts.len() == 2));
        assert!(matches!(third.pattern.kind, PatternKind::Any));

        // The subject is read like a condition: the `{` after a name starts
        // the arms, and not a record.
        let stmts =
            body_of("fn f(): Int {\n  match mode {\n    Dev => 1,\n    Prod => 2,\n  }\n}\n");
        assert!(matches!(
            stmts.as_slice(),
            [Stmt::Expr(Expr { kind: ExprKind::Match { arms, .. }, .. })] if arms.len() == 2
        ));
    }

    #[test]
    fn patterns_from_other_languages_are_answered() {
        let arm =
            |arm: &str| format!("fn f(): Int {{\n  match x {{\n    {arm}\n    _ => 0,\n  }}\n}}\n");
        for (text, code, message, fix) in [
            (
                arm("1 => 1,"),
                Code::Pattern,
                "does not compare a value",
                "use an `if` chain",
            ),
            (
                arm("\"a\" => 1,"),
                Code::Pattern,
                "does not compare a value",
                "use an `if` chain",
            ),
            (
                arm("true => 1,"),
                Code::Pattern,
                "does not compare a value",
                "use an `if` chain",
            ),
            (
                arm("Some(Some(y)) => 1,"),
                Code::Pattern,
                "does not hold another pattern",
                "use `match` on `value` inside the arm",
            ),
            (
                arm("Some(1) => 1,"),
                Code::Pattern,
                "does not compare the value that a variant holds",
                "compare it inside the arm with `if`",
            ),
            (
                arm("other => 1,"),
                Code::Pattern,
                "`other` is not a pattern",
                "write `_`",
            ),
            (
                arm("else => 1,"),
                Code::Pattern,
                "written `_ => ...`",
                "in place of `else`",
            ),
            (
                arm("Some(y) if y > 1 => 1,"),
                Code::Pattern,
                "has no condition",
                "inside the arm, with `if`",
            ),
            (
                arm("A | B => 1,"),
                Code::Pattern,
                "has one pattern",
                "one arm for each variant",
            ),
            (
                arm("A -> 1,"),
                Code::Pattern,
                "written `pattern => value`",
                "write `=>`",
            ),
            (
                arm("Pair(a, b) => 1,"),
                Code::Pattern,
                "holds one value",
                "",
            ),
            (
                arm("Mode.Dev => 1,"),
                Code::QualifiedVariant,
                "",
                "write `Dev`",
            ),
            (
                arm("A => 1"),
                Code::Syntax,
                "separated by commas",
                "end each arm with `,`",
            ),
            (
                arm("A => {\n      1\n    }"),
                Code::Syntax,
                "separated by commas",
                "also an arm that ends with `}`",
            ),
            (
                arm("A => n = 1,"),
                Code::Syntax,
                "an assignment is a statement",
                "in a block",
            ),
            (
                arm("A => {\"k\": 1},"),
                Code::Syntax,
                "a `{` starts a block",
                "in parentheses",
            ),
            (
                arm("Rect { w } => 1,"),
                Code::NotSupportedYet,
                "a pattern with fields",
                "",
            ),
        ] {
            let (module, diagnostics) = parse_text(&text);
            assert!(module.is_none(), "{text}");
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, code, "{text}");
            assert!(diagnostic.message.contains(message), "{diagnostic:#?}");
            let found = diagnostic.fix.as_deref().unwrap_or("");
            assert!(found.contains(fix), "{diagnostic:#?}");
            assert_eq!(fix.is_empty(), found.is_empty(), "{diagnostic:#?}");
        }
    }

    #[test]
    fn names_in_the_wrong_case_are_reported_with_the_right_one() {
        let (_, diagnostics) = parse_text(
            "fn LoadConfig(maxSize: int): Unit {\n}\nrecord user_info { Name: String }\n",
        );
        let fixes: Vec<&str> = diagnostics
            .iter()
            .filter_map(|d| d.fix.as_deref())
            .collect();
        assert_eq!(
            fixes,
            vec![
                "rename it to `load_config`",
                "rename it to `max_size`",
                "write `Int`",
                "rename it to `UserInfo`",
                "rename it to `name`",
            ]
        );
    }

    #[test]
    fn an_error_in_one_function_does_not_hide_the_next() {
        let text = "fn f(): Unit {\n  let x = null\n}\n\nfn g(): Unit {\n  let y = nil\n}\n";
        assert_eq!(codes(text), vec![Code::NullValue, Code::NullValue]);
    }

    #[test]
    fn layout_that_does_not_continue_a_line_is_reported() {
        assert_eq!(
            codes("fn f(): Unit {\n  if a {\n  }\n  else {\n  }\n}\n"),
            vec![Code::Layout]
        );
        assert_eq!(
            codes("fn f(): Int {\n  let x = 1\n    + 2\n  x\n}\n"),
            vec![Code::Layout]
        );
    }

    #[test]
    fn deep_nesting_is_an_error_and_not_a_crash() {
        let text = format!(
            "fn f(): Int {{\n  {}1{}\n}}\n",
            "(".repeat(500),
            ")".repeat(500)
        );
        assert_eq!(codes(&text), vec![Code::TooDeep]);
    }
}
