//! Turns source text into tokens (`redesign/SPEC.md`, section 2).

use crate::diagnostic::{Code, Diagnostic};
use crate::source::Span;

/// How deeply string literals may nest through `${...}`.
const MAX_INTERPOLATION_DEPTH: usize = 16;

/// `U+FEFF`, which some editors write at the start of a file.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// How the report of a character that means nothing begins.
const UNEXPECTED: &str = "unexpected character";

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Int(i64),
    /// `9223372036854775808`, one more than the largest `Int`. It is a
    /// number only after a `-`, where the two write the smallest `Int`.
    IntLimit,
    /// A literal such as `1.5`. `Float` is not implemented yet, so the token
    /// only exists to say so.
    Float,
    Str(Vec<StrPiece>),
    /// A name that starts with a lowercase letter or `_`.
    Lower(String),
    /// A name that starts with an uppercase letter.
    Upper(String),

    Fn,
    Let,
    Mut,
    If,
    Else,
    For,
    In,
    While,
    Return,
    Record,
    Enum,
    Match,
    True,
    False,
    Unit,
    Break,
    Continue,

    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    DotDot,
    Question,
    Assign,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    AndAnd,
    OrOr,
    Bang,

    // Spellings from other languages. The parser answers each with the Muga
    // form.
    FatArrow,
    Arrow,
    ColonAssign,
    ColonColon,
    Pipe,
    Semicolon,
    /// `+=`, `-=`, `*=`, or `/=`, with the operator character.
    CompoundAssign(char),
    /// `++` or `--`, with the operator character.
    Increment(char),

    Eof,
}

impl TokenKind {
    /// How a message names this token.
    pub fn describe(&self) -> String {
        let text = match self {
            TokenKind::Int(value) => return format!("the number `{value}`"),
            TokenKind::IntLimit => return "a number".to_string(),
            TokenKind::Float => return "a number".to_string(),
            TokenKind::Str(_) => return "a string".to_string(),
            TokenKind::Lower(name) | TokenKind::Upper(name) => return format!("the name `{name}`"),
            TokenKind::Eof => return "the end of the code".to_string(),
            TokenKind::CompoundAssign(op) => return format!("`{op}=`"),
            TokenKind::Increment(op) => return format!("`{op}{op}`"),
            TokenKind::Fn => "fn",
            TokenKind::Let => "let",
            TokenKind::Mut => "mut",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::For => "for",
            TokenKind::In => "in",
            TokenKind::While => "while",
            TokenKind::Return => "return",
            TokenKind::Record => "record",
            TokenKind::Enum => "enum",
            TokenKind::Match => "match",
            TokenKind::True => "true",
            TokenKind::False => "false",
            TokenKind::Unit => "unit",
            TokenKind::Break => "break",
            TokenKind::Continue => "continue",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBrace => "{",
            TokenKind::RBrace => "}",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::Comma => ",",
            TokenKind::Colon => ":",
            TokenKind::Dot => ".",
            TokenKind::DotDot => "..",
            TokenKind::Question => "?",
            TokenKind::Assign => "=",
            TokenKind::EqEq => "==",
            TokenKind::NotEq => "!=",
            TokenKind::Lt => "<",
            TokenKind::LtEq => "<=",
            TokenKind::Gt => ">",
            TokenKind::GtEq => ">=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::AndAnd => "&&",
            TokenKind::OrOr => "||",
            TokenKind::Bang => "!",
            TokenKind::FatArrow => "=>",
            TokenKind::Arrow => "->",
            TokenKind::ColonAssign => ":=",
            TokenKind::ColonColon => "::",
            TokenKind::Pipe => "|",
            TokenKind::Semicolon => ";",
        };
        format!("`{text}`")
    }
}

/// One part of a string literal.
#[derive(Debug, Clone, PartialEq)]
pub enum StrPiece {
    Text(String),
    /// The tokens of one `${...}`. The list ends with `Eof`.
    Code {
        tokens: Vec<Token>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// A line break separates this token from the one before it.
    pub nl_before: bool,
}

/// Splits `text` into tokens. The list always ends with `Eof`.
pub fn lex(text: &str, diagnostics: &mut Vec<Diagnostic>) -> Vec<Token> {
    let mut lexer = Lexer {
        text,
        bytes: text.as_bytes(),
        pos: 0,
        depth: 0,
        diagnostics,
    };
    if text.starts_with(BYTE_ORDER_MARK) {
        lexer.pos = BYTE_ORDER_MARK.len_utf8();
        lexer.diagnostics.push(
            Diagnostic::new(
                Code::UnexpectedCharacter,
                Span::new(0, lexer.pos),
                "this file starts with a byte order mark, which is not part of a Muga file",
            )
            .with_fix("save the file as UTF-8 without a byte order mark"),
        );
    }
    lexer.tokens(false).0
}

struct Lexer<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    /// How many `${` are open around the current position.
    depth: usize,
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.pos + ahead).copied()
    }

    /// The character at the current position.
    fn peek_char(&self) -> Option<char> {
        self.text.get(self.pos..)?.chars().next()
    }

    fn report(&mut self, code: Code, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::new(code, span, message));
    }

    /// Reads tokens up to the end of the text. Inside `${...}` it stops at
    /// the closing `}` instead, and the flag says whether it found one.
    fn tokens(&mut self, interpolation: bool) -> (Vec<Token>, bool) {
        let mut tokens = Vec::new();
        let mut open_braces = 0usize;
        let mut nl_before = false;
        loop {
            let closed = match self.skip_blanks(interpolation) {
                Blank::LineBreak => {
                    nl_before = true;
                    continue;
                }
                Blank::None => match self.peek() {
                    Some(b'}') if interpolation && open_braces == 0 => Some(true),
                    Some(_) => None,
                    None => Some(false),
                },
                Blank::EndOfInterpolationLine => Some(false),
            };
            if let Some(closed) = closed {
                let end = Span::new(self.pos, self.pos);
                if closed {
                    self.pos += 1;
                }
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: end,
                    nl_before,
                });
                return (tokens, closed);
            }

            let start = self.pos;
            let Some(kind) = self.token() else {
                continue;
            };
            match kind {
                TokenKind::LBrace => open_braces += 1,
                TokenKind::RBrace => open_braces = open_braces.saturating_sub(1),
                _ => {}
            }
            tokens.push(Token {
                kind,
                span: Span::new(start, self.pos),
                nl_before,
            });
            nl_before = false;
        }
    }

    /// Skips spaces and comments, and at most one line break.
    fn skip_blanks(&mut self, interpolation: bool) -> Blank {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\r') => self.pos += 1,
                Some(b'\n') => {
                    if interpolation {
                        return Blank::EndOfInterpolationLine;
                    }
                    self.pos += 1;
                    return Blank::LineBreak;
                }
                Some(b'/') if self.peek_at(1) == Some(b'/') => {
                    while !matches!(self.peek(), None | Some(b'\n')) {
                        self.pos += 1;
                    }
                }
                Some(b'/') if self.peek_at(1) == Some(b'*') => self.block_comment(),
                _ => return Blank::None,
            }
        }
    }

    fn block_comment(&mut self) {
        let start = self.pos;
        self.pos += 2;
        loop {
            match self.peek() {
                None => break,
                Some(b'*') if self.peek_at(1) == Some(b'/') => {
                    self.pos += 2;
                    break;
                }
                Some(_) => self.pos += 1,
            }
        }
        self.diagnostics.push(
            Diagnostic::new(
                Code::BlockComment,
                Span::new(start, start + 2),
                "Muga has no block comments",
            )
            .with_fix("start each comment line with `//`"),
        );
    }

    /// Reads one token. Returns `None` after reporting a character that
    /// starts no token.
    fn token(&mut self) -> Option<TokenKind> {
        let byte = self.peek()?;
        if byte.is_ascii_digit() {
            return Some(self.number());
        }
        if byte.is_ascii_alphabetic() || byte == b'_' {
            return Some(self.name());
        }
        if byte == b'"' {
            return Some(self.string());
        }
        let next = self.peek_at(1);
        let (kind, length) = match (byte, next) {
            (b'(', _) => (TokenKind::LParen, 1),
            (b')', _) => (TokenKind::RParen, 1),
            (b'{', _) => (TokenKind::LBrace, 1),
            (b'}', _) => (TokenKind::RBrace, 1),
            (b'[', _) => (TokenKind::LBracket, 1),
            (b']', _) => (TokenKind::RBracket, 1),
            (b',', _) => (TokenKind::Comma, 1),
            (b'?', _) => (TokenKind::Question, 1),
            (b'%', _) => (TokenKind::Percent, 1),
            (b';', _) => (TokenKind::Semicolon, 1),
            (b':', Some(b'=')) => (TokenKind::ColonAssign, 2),
            (b':', Some(b':')) => (TokenKind::ColonColon, 2),
            (b':', _) => (TokenKind::Colon, 1),
            (b'.', Some(b'.')) => (TokenKind::DotDot, 2),
            (b'.', _) => (TokenKind::Dot, 1),
            (b'=', Some(b'=')) => (TokenKind::EqEq, 2),
            (b'=', Some(b'>')) => (TokenKind::FatArrow, 2),
            (b'=', _) => (TokenKind::Assign, 1),
            (b'!', Some(b'=')) => (TokenKind::NotEq, 2),
            (b'!', _) => (TokenKind::Bang, 1),
            (b'<', Some(b'=')) => (TokenKind::LtEq, 2),
            (b'<', _) => (TokenKind::Lt, 1),
            (b'>', Some(b'=')) => (TokenKind::GtEq, 2),
            (b'>', _) => (TokenKind::Gt, 1),
            (b'+', Some(b'=')) => (TokenKind::CompoundAssign('+'), 2),
            (b'+', Some(b'+')) => (TokenKind::Increment('+'), 2),
            (b'+', _) => (TokenKind::Plus, 1),
            (b'-', Some(b'>')) => (TokenKind::Arrow, 2),
            (b'-', Some(b'=')) => (TokenKind::CompoundAssign('-'), 2),
            (b'-', Some(b'-')) => (TokenKind::Increment('-'), 2),
            (b'-', _) => (TokenKind::Minus, 1),
            (b'*', Some(b'=')) => (TokenKind::CompoundAssign('*'), 2),
            (b'*', _) => (TokenKind::Star, 1),
            (b'/', Some(b'=')) => (TokenKind::CompoundAssign('/'), 2),
            (b'/', _) => (TokenKind::Slash, 1),
            (b'&', Some(b'&')) => (TokenKind::AndAnd, 2),
            (b'|', Some(b'|')) => (TokenKind::OrOr, 2),
            (b'|', _) => (TokenKind::Pipe, 1),
            _ => {
                self.unexpected_character();
                return None;
            }
        };
        self.pos += length;
        Some(kind)
    }

    /// Whether a name starts here.
    fn at_name_start(&self) -> bool {
        self.peek()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
    }

    fn unexpected_character(&mut self) {
        let start = self.pos;
        let ch = self.peek_char().unwrap_or('\u{fffd}');
        self.pos += ch.len_utf8();
        let span = Span::new(start, self.pos);
        let attribute = ch == '#' && self.peek() == Some(b'[');
        let annotation = ch == '@' && self.at_name_start();
        if attribute || annotation {
            // `#[test]` and `@Test`: the mark of another language on the
            // item that follows. The whole mark is one mistake.
            while let Some(byte) = self.peek() {
                let part_of_name = byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'.';
                if byte == b'\n' || (annotation && !part_of_name) {
                    break;
                }
                self.pos += 1;
                if attribute && byte == b']' {
                    break;
                }
            }
            let span = Span::new(start, self.pos);
            let mark = self.text.get(start..self.pos).unwrap_or_default();
            let diagnostic = Diagnostic::new(
                Code::UnexpectedCharacter,
                span,
                format!("Muga has no marks such as `{mark}` on an item"),
            );
            // `#[test]`, `#[tokio::test]`, `@Test`, `@ParameterizedTest`,
            // `@pytest.fixture`: a word of the mark is about tests.
            // `@latest` has no such word.
            let about_tests = mark
                .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                .any(|word| {
                    matches!(word, "test" | "tests" | "pytest" | "unittest")
                        || word.starts_with("test_")
                        || word.starts_with("Test")
                        || word.ends_with("Test")
                });
            self.diagnostics.push(if about_tests {
                diagnostic.with_fix(
                    "a test is written `test \"what it checks\" { ... }` at the top level",
                )
            } else {
                diagnostic.with_fix("remove it")
            });
        } else if ch == '&' {
            self.report(
                Code::UnexpectedCharacter,
                span,
                "Muga has no `&`; the boolean \"and\" is `&&`",
            );
        } else if ch.is_alphabetic() {
            self.report(
                Code::UnexpectedCharacter,
                span,
                format!(
                    "`{ch}` cannot be part of a name: names use ASCII letters, digits, and `_`"
                ),
            );
        } else if let Some(run) = self.diagnostics.last_mut()
            && run.code == Code::UnexpectedCharacter
            && run.span.end == span.start
            && run.message.starts_with(UNEXPECTED)
        {
            // One report for a run of characters that mean nothing.
            run.span.end = span.end;
            run.message = format!("{UNEXPECTED}s");
        } else {
            self.report(
                Code::UnexpectedCharacter,
                span,
                format!("{UNEXPECTED} `{}`", ch.escape_default()),
            );
        }
    }

    fn number(&mut self) -> TokenKind {
        let start = self.pos;
        self.skip_digits();
        let mut float = false;
        if self.peek() == Some(b'.') && self.peek_at(1).is_some_and(|b| b.is_ascii_digit()) {
            float = true;
            self.pos += 1;
            self.skip_digits();
        }
        if self
            .peek()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            while self
                .peek()
                .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                self.pos += 1;
            }
            let span = Span::new(start, self.pos);
            let written = &self.text[start..self.pos];
            self.report(
                Code::InvalidNumber,
                span,
                format!(
                    "`{written}` is not a number: a number is written with decimal digits only"
                ),
            );
            return TokenKind::Int(0);
        }
        if float {
            return TokenKind::Float;
        }
        let written = &self.text[start..self.pos];
        match written.parse::<i64>() {
            Ok(value) => TokenKind::Int(value),
            Err(_) if written.parse::<u64>() == Ok(i64::MIN.unsigned_abs()) => TokenKind::IntLimit,
            Err(_) => {
                self.report(
                    Code::InvalidNumber,
                    Span::new(start, self.pos),
                    "this number is too large for an `Int`, which holds 64 bits",
                );
                TokenKind::Int(0)
            }
        }
    }

    fn skip_digits(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
    }

    fn name(&mut self) -> TokenKind {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            self.pos += 1;
        }
        let name = &self.text[start..self.pos];
        match name {
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "while" => TokenKind::While,
            "return" => TokenKind::Return,
            "record" => TokenKind::Record,
            "enum" => TokenKind::Enum,
            "match" => TokenKind::Match,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "unit" => TokenKind::Unit,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            _ if name.starts_with(|c: char| c.is_ascii_uppercase()) => {
                TokenKind::Upper(name.to_string())
            }
            _ => TokenKind::Lower(name.to_string()),
        }
    }

    fn string(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1;
        let mut pieces = Vec::new();
        let mut text = String::new();
        loop {
            match self.peek() {
                None | Some(b'\n') => {
                    self.diagnostics.push(
                        Diagnostic::new(
                            Code::UnterminatedString,
                            Span::new(start, self.pos),
                            "this string is never closed",
                        )
                        .with_fix(
                            "close it with `\"` on the same line; write a line break as `\\n`",
                        ),
                    );
                    break;
                }
                Some(b'"') => {
                    self.pos += 1;
                    break;
                }
                Some(b'\\') => self.escape(&mut text),
                Some(b'$') if self.peek_at(1) == Some(b'{') => {
                    if !text.is_empty() {
                        pieces.push(StrPiece::Text(std::mem::take(&mut text)));
                    }
                    match self.interpolation() {
                        Some(piece) => pieces.push(piece),
                        // The string cannot be read past a `${` that is
                        // never closed.
                        None => return TokenKind::Str(pieces),
                    }
                }
                Some(_) => {
                    if let Some(ch) = self.peek_char() {
                        text.push(ch);
                        self.pos += ch.len_utf8();
                    }
                }
            }
        }
        if !text.is_empty() {
            pieces.push(StrPiece::Text(text));
        }
        TokenKind::Str(pieces)
    }

    fn escape(&mut self, text: &mut String) {
        let start = self.pos;
        self.pos += 1;
        let Some(ch) = self.peek_char().filter(|&ch| ch != '\n') else {
            // The caller reports the string that ends here.
            return;
        };
        self.pos += ch.len_utf8();
        match ch {
            '"' => text.push('"'),
            '\\' => text.push('\\'),
            'n' => text.push('\n'),
            't' => text.push('\t'),
            '$' => text.push('$'),
            _ => self.diagnostics.push(
                Diagnostic::new(
                    Code::UnknownEscape,
                    Span::new(start, self.pos),
                    format!("`\\{ch}` is not an escape"),
                )
                .with_fix("the escapes are `\\\"`, `\\\\`, `\\n`, `\\t`, and `\\$`"),
            ),
        }
    }

    /// Reads one `${...}`, starting at the `$`.
    fn interpolation(&mut self) -> Option<StrPiece> {
        let start = self.pos;
        self.pos += 2;
        if self.depth >= MAX_INTERPOLATION_DEPTH {
            self.report(
                Code::TooDeep,
                Span::new(start, self.pos),
                "strings are nested too deeply inside `${...}`",
            );
            self.skip_line();
            return None;
        }
        self.depth += 1;
        let reported_before = self.diagnostics.len();
        let (tokens, closed) = self.tokens(true);
        self.depth -= 1;
        if !closed {
            // What follows a `${` that is never closed was read as code, so
            // what was reported about it only repeats this problem. Nesting
            // that is too deep is the exception: it is why the inner `${`
            // was not read to its end.
            let inner = self.diagnostics.split_off(reported_before);
            if let Some(too_deep) = inner.into_iter().find(|d| d.code == Code::TooDeep) {
                self.diagnostics.push(too_deep);
                self.skip_line();
                return None;
            }
            self.diagnostics.push(
                Diagnostic::new(
                    Code::UnterminatedString,
                    Span::new(start, start + 2),
                    "this `${` is never closed",
                )
                .with_fix("close it with `}` on the same line; write a plain `$` followed by `{` as `\\${`"),
            );
            self.skip_line();
            return None;
        }
        Some(StrPiece::Code {
            tokens,
            span: Span::new(start, self.pos),
        })
    }

    fn skip_line(&mut self) {
        while !matches!(self.peek(), None | Some(b'\n')) {
            self.pos += 1;
        }
    }
}

enum Blank {
    None,
    LineBreak,
    /// A line break inside `${...}`, which cannot continue on the next line.
    EndOfInterpolationLine,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<TokenKind> {
        let mut diagnostics = Vec::new();
        let tokens = lex(text, &mut diagnostics);
        assert_eq!(diagnostics, Vec::new(), "{text}");
        tokens.into_iter().map(|token| token.kind).collect()
    }

    fn codes(text: &str) -> Vec<Code> {
        let mut diagnostics = Vec::new();
        lex(text, &mut diagnostics);
        diagnostics.iter().map(|d| d.code).collect()
    }

    #[test]
    fn a_run_of_characters_that_mean_nothing_is_one_report() {
        let mut diagnostics = Vec::new();
        lex("let x = 1 @@@@ 2 # 3\n", &mut diagnostics);
        let reports: Vec<(&str, Span)> = diagnostics
            .iter()
            .map(|d| (d.message.as_str(), d.span))
            .collect();
        assert_eq!(
            reports,
            [
                ("unexpected characters", Span::new(10, 14)),
                ("unexpected character `#`", Span::new(17, 18)),
            ]
        );
    }

    /// `#[test]` and `@Test`: the mark of another language is one report,
    /// and the one that marks a test is answered with the `test` block.
    #[test]
    fn a_mark_is_about_tests_when_a_word_of_it_is() {
        let fix_of = |text: &str| {
            let mut diagnostics = Vec::new();
            lex(text, &mut diagnostics);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic for {text}, found {diagnostics:#?}");
            };
            diagnostic.fix.clone().unwrap_or_default()
        };
        for mark in [
            "#[test]",
            "#[tokio::test]",
            "#[cfg(test)]",
            "@Test",
            "@ParameterizedTest",
            "@test_case",
            "@pytest.mark.parametrize",
        ] {
            assert!(
                fix_of(&format!("{mark}\nfn f(): Int {{\n  1\n}}\n"))
                    .contains("test \"what it checks\""),
                "{mark}"
            );
        }
        for mark in ["@latest", "@attested", "#[derive(Debug)]", "@Override"] {
            assert_eq!(
                fix_of(&format!("{mark}\nfn f(): Int {{\n  1\n}}\n")),
                "remove it",
                "{mark}"
            );
        }
    }

    #[test]
    fn a_mark_on_an_item_is_one_report() {
        for (text, mark, fix) in [
            (
                "#[test]\nfn f(): Int {\n  1\n}\n",
                "#[test]",
                "test \"what it checks\"",
            ),
            (
                "#[cfg(test)]\nfn f(): Int {\n  1\n}\n",
                "#[cfg(test)]",
                "test \"what it checks\"",
            ),
            (
                "@Test\nfn f(): Int {\n  1\n}\n",
                "@Test",
                "test \"what it checks\"",
            ),
            (
                "@pytest.fixture\nfn f(): Int {\n  1\n}\n",
                "@pytest.fixture",
                "test \"what it checks\"",
            ),
            (
                "#[derive(Debug)]\nrecord P { x: Int }\n",
                "#[derive(Debug)]",
                "remove it",
            ),
            (
                "@Override\nfn f(): Int {\n  1\n}\n",
                "@Override",
                "remove it",
            ),
        ] {
            let mut diagnostics = Vec::new();
            lex(text, &mut diagnostics);
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("expected one diagnostic, found {diagnostics:#?}");
            };
            assert_eq!(diagnostic.code, Code::UnexpectedCharacter);
            assert_eq!(diagnostic.span, Span::new(0, mark.len()), "{text}");
            assert!(
                diagnostic.message.contains(&format!("`{mark}`")),
                "{diagnostic:#?}"
            );
            let shown = diagnostic.fix.as_deref().unwrap_or_default();
            assert!(shown.contains(fix), "{diagnostic:#?}");
        }
    }

    #[test]
    fn a_byte_order_mark_is_reported_once_and_the_rest_is_read() {
        let mut diagnostics = Vec::new();
        let tokens = lex("\u{feff}let x = 1\n", &mut diagnostics);
        assert_eq!(tokens.len(), 5);
        let [diagnostic] = diagnostics.as_slice() else {
            panic!("expected one diagnostic, found {diagnostics:#?}");
        };
        assert!(diagnostic.message.contains("byte order mark"));
        assert!(diagnostic.fix.is_some());
    }

    #[test]
    fn strings_nested_too_deeply_are_reported_as_that() {
        // Each level opens a string inside `${`.
        let mut text = String::from("x");
        for _ in 0..(MAX_INTERPOLATION_DEPTH + 1) {
            text = format!("\"${{{text}}}\"");
        }
        assert_eq!(codes(&text), vec![Code::TooDeep]);
    }

    #[test]
    fn the_number_after_the_largest_int_is_its_own_token() {
        assert_eq!(
            kinds("9223372036854775807 9223372036854775808"),
            vec![
                TokenKind::Int(i64::MAX),
                TokenKind::IntLimit,
                TokenKind::Eof
            ]
        );
        assert_eq!(codes("9223372036854775809"), vec![Code::InvalidNumber]);
    }

    fn lower(name: &str) -> TokenKind {
        TokenKind::Lower(name.to_string())
    }

    #[test]
    fn names_keywords_and_numbers() {
        assert_eq!(
            kinds("let mut total_1 = 42"),
            vec![
                TokenKind::Let,
                TokenKind::Mut,
                lower("total_1"),
                TokenKind::Assign,
                TokenKind::Int(42),
                TokenKind::Eof,
            ]
        );
        assert_eq!(
            kinds("Result unit"),
            vec![
                TokenKind::Upper("Result".to_string()),
                TokenKind::Unit,
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn a_range_after_a_number_is_not_a_float() {
        assert_eq!(
            kinds("1..n"),
            vec![
                TokenKind::Int(1),
                TokenKind::DotDot,
                lower("n"),
                TokenKind::Eof
            ]
        );
        assert_eq!(kinds("1.5"), vec![TokenKind::Float, TokenKind::Eof]);
    }

    #[test]
    fn comments_run_to_the_end_of_the_line() {
        let mut diagnostics = Vec::new();
        let tokens = lex("a // b\nc", &mut diagnostics);
        assert_eq!(tokens.len(), 3);
        assert!(!tokens[0].nl_before);
        assert!(tokens[1].nl_before);
    }

    #[test]
    fn a_string_keeps_text_and_interpolations_apart() {
        let tokens = kinds(r#""a${b}\n\$c""#);
        let TokenKind::Str(pieces) = &tokens[0] else {
            panic!("expected a string, found {tokens:?}");
        };
        assert_eq!(pieces.len(), 3);
        assert_eq!(pieces[0], StrPiece::Text("a".to_string()));
        let StrPiece::Code { tokens, .. } = &pieces[1] else {
            panic!("expected an interpolation, found {pieces:?}");
        };
        assert_eq!(tokens[0].kind, lower("b"));
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(pieces[2], StrPiece::Text("\n$c".to_string()));
    }

    #[test]
    fn an_interpolation_can_hold_a_string_and_braces() {
        let tokens = kinds(r#""${names.join(", ")} ${ {} }""#);
        let TokenKind::Str(pieces) = &tokens[0] else {
            panic!("expected a string, found {tokens:?}");
        };
        let StrPiece::Code { tokens: first, .. } = &pieces[0] else {
            panic!("expected an interpolation, found {pieces:?}");
        };
        assert!(matches!(first[4].kind, TokenKind::Str(_)));
        let StrPiece::Code { tokens: second, .. } = &pieces[2] else {
            panic!("expected an interpolation, found {pieces:?}");
        };
        assert_eq!(second[0].kind, TokenKind::LBrace);
        assert_eq!(second[1].kind, TokenKind::RBrace);
    }

    #[test]
    fn a_dollar_without_a_brace_is_an_ordinary_character() {
        let tokens = kinds(r#""costs $5""#);
        assert_eq!(
            tokens[0],
            TokenKind::Str(vec![StrPiece::Text("costs $5".to_string())])
        );
    }

    #[test]
    fn lexical_errors_have_their_own_codes() {
        assert_eq!(codes("\"abc"), vec![Code::UnterminatedString]);
        assert_eq!(codes("\"a${b\""), vec![Code::UnterminatedString]);
        assert_eq!(codes(r#""\q""#), vec![Code::UnknownEscape]);
        assert_eq!(codes("0x1F"), vec![Code::InvalidNumber]);
        assert_eq!(codes("99999999999999999999"), vec![Code::InvalidNumber]);
        assert_eq!(codes("/* a */ b"), vec![Code::BlockComment]);
        assert_eq!(codes("a # b"), vec![Code::UnexpectedCharacter]);
    }
}
