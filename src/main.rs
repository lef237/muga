//! The `muga` command.

mod ast;
mod builtins;
mod check;
mod cli;
mod diagnostic;
mod eval;
mod fake;
mod host;
mod ir;
mod json;
mod lexer;
mod parser;
mod source;
mod types;
mod value;

use std::env;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::process::ExitCode;
use std::thread;

/// The stack of the thread that does the work. The evaluator calls itself
/// for every level of nesting in the program it runs, up to
/// `eval::MAX_DEPTH`, and this holds that many levels. The memory is used
/// only as far as the nesting goes.
const STACK_BYTES: usize = 512 * 1024 * 1024;

/// The status when `muga` itself fails in a way it has no report for.
const STATUS_CRASHED: u8 = 101;

fn main() -> ExitCode {
    let worker = thread::Builder::new()
        .name("muga".to_string())
        .stack_size(STACK_BYTES)
        .spawn(work);
    let status = match worker.map(thread::JoinHandle::join) {
        Ok(Ok(status)) => status,
        // The worker has already written why it failed.
        Ok(Err(_)) => STATUS_CRASHED,
        Err(error) => {
            // Nothing can be done when this write fails too.
            let _ = writeln!(io::stderr(), "muga: cannot start: {error}");
            cli::STATUS_NOT_STARTED
        }
    };
    ExitCode::from(status)
}

/// Runs the command line and returns the exit status.
fn work() -> u8 {
    let stdout = io::stdout();
    let out_is_terminal = stdout.is_terminal();
    let mut out = BufWriter::new(stdout.lock());
    let mut err = io::stderr().lock();
    let mut input = io::stdin().lock();
    let variable = |name: &str| env::var_os(name);
    let mut streams = cli::Streams {
        out: &mut out,
        err: &mut err,
        input: &mut input,
        env: &variable,
        out_is_terminal,
        stack_bytes: STACK_BYTES,
    };
    let mut args = Vec::new();
    for arg in env::args_os().skip(1) {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(_) => return cli::argument_not_utf8(&mut streams),
        }
    }
    cli::run(&args, &mut streams)
}
