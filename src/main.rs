//! The `muga` command.

mod cli;

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = Vec::new();
    for arg in env::args_os().skip(1) {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(_) => return finish(&cli::argument_not_utf8()),
        }
    }
    finish(&cli::run(&args))
}

/// Writes what the invocation produced and turns its status into the exit
/// code of the process.
fn finish(outcome: &cli::Outcome) -> ExitCode {
    let written = io::stdout()
        .write_all(outcome.stdout.as_bytes())
        .and_then(|()| io::stderr().write_all(outcome.stderr.as_bytes()));
    match written {
        Ok(()) => ExitCode::from(outcome.status),
        Err(_) => ExitCode::from(cli::STATUS_FAILED),
    }
}
