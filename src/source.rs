//! Source text and positions in it.

use crate::diagnostic;

/// A range of bytes in a source file, from `start` up to but not including
/// `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Span {
        Span { start, end }
    }

    /// The span from the start of `self` to the end of `other`.
    pub fn to(self, other: Span) -> Span {
        Span {
            start: self.start,
            end: other.end,
        }
    }
}

/// One source file.
pub struct Source {
    /// The path as the person running `muga` wrote it, for what `muga`
    /// prints. It is one line: the name of a file can hold any character,
    /// and a control character in it is replaced by a mark.
    pub name: String,
    pub text: String,
    line_starts: Vec<usize>,
}

impl Source {
    pub fn new(name: String, text: String) -> Source {
        let mut line_starts = vec![0];
        for (offset, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(offset + 1);
            }
        }
        Source {
            name: diagnostic::one_line(&name),
            text,
            line_starts,
        }
    }

    /// The line and column of a byte offset. Both count from 1, and the
    /// column counts characters.
    pub fn position(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.text.len());
        let line = match self.line_starts.binary_search(&offset) {
            Ok(line) => line,
            Err(next) => next.saturating_sub(1),
        };
        let start = self.line_starts[line];
        let column = match self.text.get(start..offset) {
            Some(before) => before.chars().count() + 1,
            None => 1,
        };
        (line + 1, column)
    }

    /// The text of a line, counted from 1, without its line break.
    pub fn line_text(&self, line: usize) -> &str {
        let Some(&start) = self.line_starts.get(line.wrapping_sub(1)) else {
            return "";
        };
        let end = match self.line_starts.get(line) {
            Some(&next) => next,
            None => self.text.len(),
        };
        let text = self.text.get(start..end).unwrap_or("");
        text.trim_end_matches(['\n', '\r'])
    }

    /// The text that a span covers.
    pub fn slice(&self, span: Span) -> &str {
        self.text.get(span.start..span.end).unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_lines_and_characters_from_one() {
        let source = Source::new("a.muga".to_string(), "ab\nçd\n".to_string());
        assert_eq!(source.position(0), (1, 1));
        assert_eq!(source.position(2), (1, 3));
        assert_eq!(source.position(3), (2, 1));
        // `ç` takes two bytes and one column.
        assert_eq!(source.position(5), (2, 2));
        assert_eq!(source.position(7), (3, 1));
    }

    #[test]
    fn the_name_of_a_file_is_one_line() {
        let source = Source::new("a\u{1b}[2K\r\n\tb.muga".to_string(), String::new());
        assert_eq!(source.name, "a\u{fffd}[2K\u{fffd}\u{fffd}\u{fffd}b.muga");
    }

    #[test]
    fn line_text_leaves_out_the_line_break() {
        let source = Source::new("a.muga".to_string(), "one\r\ntwo".to_string());
        assert_eq!(source.line_text(1), "one");
        assert_eq!(source.line_text(2), "two");
        assert_eq!(source.line_text(3), "");
    }
}
