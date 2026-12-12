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
    /// The compiler found itself in a state that it has no answer for.
    Internal = 53,
    /// `break` or `continue` where no loop is around it.
    OutsideLoop = 54,
    /// A pattern that `match` does not have.
    Pattern = 55,
    /// The arms of a `match` do not name every variant once.
    MatchArms = 56,
    /// A test, an assertion, or a fake in a form or a place that Muga does
    /// not have.
    TestForm = 57,
    /// An assertion whose report would not show what was compared: an
    /// `assert` of `==`, or an `assert_eq` of a type that it does not take.
    Assertion = 58,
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

/// The most characters of a source line that an excerpt shows. A longer
/// line is cut around the span, with `...` where text is left out.
const MAX_EXCERPT_WIDTH: usize = 120;

/// How many characters an excerpt of a long line shows before the span.
const EXCERPT_LEAD: usize = 40;

/// The most diagnostics that one file shows. The count of the others
/// follows them.
const MAX_SHOWN: usize = 50;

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

    // A long line is shown as a window around the start of the span.
    let first = if line_length > MAX_EXCERPT_WIDTH {
        (column - 1).saturating_sub(EXCERPT_LEAD)
    } else {
        0
    };
    let shown: String = line_text
        .chars()
        .skip(first)
        .take(MAX_EXCERPT_WIDTH)
        .collect();
    let before = if first > 0 { "..." } else { "" };
    let after = if first + MAX_EXCERPT_WIDTH < line_length {
        "..."
    } else {
        ""
    };
    let width = width.min(MAX_EXCERPT_WIDTH - (column - 1 - first).min(MAX_EXCERPT_WIDTH - 1));

    let mut text = format!("  --> {}:{line}:{column}\n", source.name);
    text.push_str(&format!(" {gutter} |\n"));
    text.push_str(&format!(" {number} | {before}{shown}{after}\n"));
    text.push_str(&format!(
        " {gutter} | {}{}\n",
        " ".repeat(before.len() + column - 1 - first),
        "^".repeat(width)
    ));
    text
}

/// Renders diagnostics in source order, with a blank line between them.
/// Only the first `MAX_SHOWN` are rendered.
pub fn render_all(diagnostics: &[Diagnostic], source: &Source) -> String {
    let mut ordered: Vec<&Diagnostic> = diagnostics.iter().collect();
    ordered.sort_by_key(|diagnostic| diagnostic.span.start);
    let mut rendered: Vec<String> = ordered
        .iter()
        .take(MAX_SHOWN)
        .map(|diagnostic| diagnostic.render(source))
        .collect();
    if let Some(more) = ordered.len().checked_sub(MAX_SHOWN)
        && more > 0
    {
        let errors = if more == 1 { "error" } else { "errors" };
        rendered.push(format!(
            "error: {more} more {errors} in {} are not shown; fix the ones above first\n",
            source.name
        ));
    }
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
    fn a_long_line_is_cut_around_the_span() {
        let line = format!("{}@{}", "a".repeat(300), "b".repeat(300));
        let source = Source::new("long.muga".to_string(), line);
        let text = excerpt(&source, Span::new(300, 301));
        assert_eq!(
            text,
            format!(
                "  --> long.muga:1:301\n   |\n 1 | ...{}@{}...\n   | {}^\n",
                "a".repeat(40),
                "b".repeat(79),
                " ".repeat(43)
            )
        );
    }

    #[test]
    fn only_the_first_diagnostics_of_a_file_are_shown() {
        let source = Source::new("many.muga".to_string(), "x\n".repeat(60));
        let diagnostics: Vec<Diagnostic> = (0..60)
            .map(|line| Diagnostic::new(Code::Syntax, Span::new(line * 2, line * 2 + 1), "wrong"))
            .collect();
        let text = render_all(&diagnostics, &source);
        assert_eq!(text.matches("error[E").count(), 50);
        assert!(text.contains("  --> many.muga:50:1\n"), "{text}");
        assert!(!text.contains("  --> many.muga:51:1\n"), "{text}");
        assert!(
            text.ends_with(
                "error: 10 more errors in many.muga are not shown; fix the ones above first\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_span_at_the_end_of_the_file_still_gets_a_marker() {
        let source = Source::new("a.muga".to_string(), "fn".to_string());
        let diagnostic = Diagnostic::new(Code::Syntax, Span::new(2, 2), "expected a name");
        assert!(diagnostic.render(&source).contains(" 1 | fn\n   |   ^\n"));
    }
}
