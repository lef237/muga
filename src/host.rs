//! What the runtime gives a program: the capabilities that `main` asks for
//! reach the outside world only through this module (`redesign/SPEC.md`,
//! section 10).

use std::io::{self, Write};

/// Why a write to standard output did not happen.
pub enum OutputError {
    /// The reader closed the pipe, as in `tool | head`.
    Closed,
    Failed(String),
}

pub struct Host<'a> {
    /// The arguments after `--`.
    pub args: Vec<String>,
    out: &'a mut dyn Write,
    /// Whether each line is written at once, which a person at a terminal
    /// expects. Otherwise the output is written in larger pieces.
    flush_each_line: bool,
}

impl<'a> Host<'a> {
    pub fn new(args: Vec<String>, out: &'a mut dyn Write, flush_each_line: bool) -> Host<'a> {
        Host {
            args,
            out,
            flush_each_line,
        }
    }

    /// Writes a line to standard output.
    pub fn println(&mut self, text: &str) -> Result<(), OutputError> {
        let mut written = self
            .out
            .write_all(text.as_bytes())
            .and_then(|()| self.out.write_all(b"\n"));
        if self.flush_each_line {
            written = written.and_then(|()| self.out.flush());
        }
        written.map_err(output_error)
    }

    /// Writes out what is still buffered.
    pub fn finish(&mut self) -> Result<(), OutputError> {
        self.out.flush().map_err(output_error)
    }
}

fn output_error(error: io::Error) -> OutputError {
    if error.kind() == io::ErrorKind::BrokenPipe {
        OutputError::Closed
    } else {
        OutputError::Failed(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ClosedPipe;

    impl Write for ClosedPipe {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_ends_with_a_line_break() {
        let mut out = Vec::new();
        let mut host = Host::new(Vec::new(), &mut out, false);
        assert!(host.println("a").is_ok());
        assert!(host.println("").is_ok());
        assert!(host.finish().is_ok());
        assert_eq!(out, b"a\n\n");
    }

    #[test]
    fn a_closed_pipe_is_told_apart_from_other_failures() {
        let mut out = ClosedPipe;
        let mut host = Host::new(Vec::new(), &mut out, true);
        assert!(matches!(host.println("a"), Err(OutputError::Closed)));
    }
}
