//! Command-line dispatch for `muga`.
//!
//! The commands and exit statuses come from `redesign/SPEC.md`, section 12.
//! No command is implemented yet. This module is the skeleton that the
//! implementation grows from.

/// What one invocation produced: the text for each stream and the exit
/// status.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub status: u8,
    pub stdout: String,
    pub stderr: String,
}

/// The invocation succeeded.
pub const STATUS_OK: u8 = 0;

/// The invocation started and then failed.
pub const STATUS_FAILED: u8 = 1;

/// Nothing was started: the command line was wrong, the program had a
/// compile error, or a grant was missing.
pub const STATUS_NOT_STARTED: u8 = 2;

const COMMANDS: [&str; 4] = ["run", "check", "test", "fmt"];

const USAGE: &str = "\
usage: muga <command> [arguments]

commands:
  run <file> [grants] [-- args]   check and run a program
  check <file or dir>             report diagnostics without running
  test [file or dir]              run test blocks
  fmt [file or dir]               format source files

options:
  --help                          print this text
  --version                       print the version
";

/// Runs `muga` with the arguments that follow the program name.
pub fn run(args: &[String]) -> Outcome {
    match args.first().map(String::as_str) {
        None => not_started(format!("muga: no command given\n\n{USAGE}")),
        Some("--help") => succeeded(USAGE.to_string()),
        Some("--version") => succeeded(format!("muga {}\n", env!("CARGO_PKG_VERSION"))),
        Some(command) if COMMANDS.contains(&command) => {
            not_started(format!("muga: `{command}` is not implemented yet\n"))
        }
        Some(other) => not_started(format!("muga: unknown command `{other}`\n\n{USAGE}")),
    }
}

/// The outcome when an argument cannot be read as UTF-8 text.
pub fn argument_not_utf8() -> Outcome {
    not_started("muga: an argument is not valid UTF-8\n".to_string())
}

fn succeeded(stdout: String) -> Outcome {
    Outcome {
        status: STATUS_OK,
        stdout,
        stderr: String::new(),
    }
}

fn not_started(stderr: String) -> Outcome {
    Outcome {
        status: STATUS_NOT_STARTED,
        stdout: String::new(),
        stderr,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with(args: &[&str]) -> Outcome {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        run(&args)
    }

    #[test]
    fn no_command_prints_the_usage_and_does_not_start() {
        let outcome = run_with(&[]);
        assert_eq!(outcome.status, STATUS_NOT_STARTED);
        assert_eq!(outcome.stdout, "");
        assert!(outcome.stderr.starts_with("muga: no command given\n"));
        assert!(outcome.stderr.contains(USAGE));
    }

    #[test]
    fn help_prints_the_usage_to_standard_output() {
        let outcome = run_with(&["--help"]);
        assert_eq!(outcome, succeeded(USAGE.to_string()));
    }

    #[test]
    fn version_prints_the_package_version() {
        let outcome = run_with(&["--version"]);
        assert_eq!(outcome.status, STATUS_OK);
        assert_eq!(
            outcome.stdout,
            format!("muga {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(outcome.stderr, "");
    }

    #[test]
    fn every_command_of_the_specification_is_recognized() {
        for command in COMMANDS {
            let outcome = run_with(&[command, "tool.muga"]);
            assert_eq!(outcome.status, STATUS_NOT_STARTED);
            assert_eq!(
                outcome.stderr,
                format!("muga: `{command}` is not implemented yet\n")
            );
            assert!(USAGE.contains(&format!("\n  {command} ")));
        }
    }

    #[test]
    fn an_unknown_command_is_named_in_the_error() {
        let outcome = run_with(&["build"]);
        assert_eq!(outcome.status, STATUS_NOT_STARTED);
        assert_eq!(outcome.stdout, "");
        assert!(
            outcome
                .stderr
                .starts_with("muga: unknown command `build`\n")
        );
    }

    #[test]
    fn an_argument_that_is_not_utf8_does_not_start() {
        let outcome = argument_not_utf8();
        assert_eq!(outcome.status, STATUS_NOT_STARTED);
        assert_eq!(outcome.stderr, "muga: an argument is not valid UTF-8\n");
    }
}
