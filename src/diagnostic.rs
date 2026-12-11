//! Diagnostics: what the compiler tells the author of a program.
//!
//! The layout follows `redesign/SPEC.md`, section 12: a code, a message, the
//! location, the source line, and a `fix:` line when a fix exists.

use std::fmt;

use crate::source::{Source, Span};

/// The code of a diagnostic.
///
/// Codes are numbered in order of creation (D-37). Never renumber or reuse
/// one: give a new diagnostic the next free number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    UnexpectedCharacter = 1,
    UnterminatedString = 2,
    UnknownEscape = 3,
    InvalidNumber = 4,
    BlockComment = 5,
    Semicolon = 6,
    /// The general "expected this, found that".
    Syntax = 7,
    /// Part of the language that this build does not implement yet.
    NotSupportedYet = 8,
    ConstKeyword = 9,
    VarKeyword = 10,
    NullValue = 11,
    ReassignedLet = 12,
    Tuple = 13,
    ArrowFunction = 14,
    IfLet = 15,
    PrefixTry = 16,
    DiscardedValue = 17,
    CallStyle = 18,
    VariantSpelling = 19,
    QualifiedVariant = 20,
    EmptyCollectionSpelling = 21,
    LocalTypeAnnotation = 22,
    AlreadyDeclared = 23,
    FlowInAnonymousFunction = 24,
    ImportStandardModule = 25,
    NameCase = 26,
    StringPlus = 27,
    CompoundAssignment = 28,
    ReturnType = 29,
    UnknownName = 30,
    UnknownType = 31,
    UnknownMember = 32,
    TypeMismatch = 33,
    ArgumentCount = 34,
    UnusedBinding = 35,
    NeverReassigned = 36,
    UndeterminedType = 37,
    Interpolation = 38,
    TryOnOption = 39,
    TryNeedsResult = 40,
    NotAssignable = 41,
    MainSignature = 42,
    Duplicate = 43,
    RecordFields = 44,
    MapKeyType = 45,
    Comparison = 46,
    RecursiveRecord = 47,
    TooDeep = 48,
    Layout = 49,
    WrongOperation = 50,
    MissingValue = 51,
    JsonValue = 52,
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{:03}", *self as u16)
    }
}

/// One problem in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: Code,
    pub span: Span,
    pub message: String,
    pub fix: Option<String>,
}

impl Diagnostic {
    pub fn new(code: Code, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            code,
            span,
            message: message.into(),
            fix: None,
        }
    }

    pub fn with_fix(mut self, fix: impl Into<String>) -> Diagnostic {
        self.fix = Some(fix.into());
        self
    }

    /// The text shown to the author, ending with a line break.
    pub fn render(&self, source: &Source) -> String {
        let mut text = format!("error[{}]: {}\n", self.code, self.message);
        text.push_str(&excerpt(source, self.span));
        if let Some(fix) = &self.fix {
            text.push_str(&format!("  fix: {fix}\n"));
        }
        text
    }
}

/// The location line, the source line, and the marker under the span.
pub fn excerpt(source: &Source, span: Span) -> String {
    let (line, column) = source.position(span.start);
    let line_text = source.line_text(line).replace('\t', " ");
    let number = line.to_string();
    let gutter = " ".repeat(number.len());

    // The marker covers the span, cut off at the end of its first line.
    let line_length = line_text.chars().count();
    let (end_line, end_column) = source.position(span.end);
    let end_column = if end_line == line {
        end_column
    } else {
        line_length + 1
    };
    let width = end_column.saturating_sub(column).max(1);

    let mut text = format!("  --> {}:{line}:{column}\n", source.name);
    text.push_str(&format!(" {gutter} |\n"));
    text.push_str(&format!(" {number} | {line_text}\n"));
    text.push_str(&format!(
        " {gutter} | {}{}\n",
        " ".repeat(column - 1),
        "^".repeat(width)
    ));
    text
}

/// Renders diagnostics in source order, with a blank line between them.
pub fn render_all(diagnostics: &[Diagnostic], source: &Source) -> String {
    let mut ordered: Vec<&Diagnostic> = diagnostics.iter().collect();
    ordered.sort_by_key(|diagnostic| diagnostic.span.start);
    let rendered: Vec<String> = ordered
        .iter()
        .map(|diagnostic| diagnostic.render(source))
        .collect();
    rendered.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diagnostic_shows_the_code_the_line_and_the_fix() {
        let source = Source::new(
            "tool.muga".to_string(),
            "fn main(): Unit {\n  total = total + 1\n}\n".to_string(),
        );
        let diagnostic = Diagnostic::new(
            Code::ReassignedLet,
            Span::new(20, 25),
            "`total` is reassigned, but it was declared with `let`",
        )
        .with_fix("declare it with `let mut`");
        assert_eq!(
            diagnostic.render(&source),
            "\
error[E012]: `total` is reassigned, but it was declared with `let`
  --> tool.muga:2:3
   |
 2 |   total = total + 1
   |   ^^^^^
  fix: declare it with `let mut`
"
        );
    }

    #[test]
    fn a_span_at_the_end_of_the_file_still_gets_a_marker() {
        let source = Source::new("a.muga".to_string(), "fn".to_string());
        let diagnostic = Diagnostic::new(Code::Syntax, Span::new(2, 2), "expected a name");
        assert!(diagnostic.render(&source).contains(" 1 | fn\n   |   ^\n"));
    }
}
