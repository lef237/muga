//! Command-line dispatch for `muga`.
//!
//! The commands and exit statuses come from `redesign/SPEC.md`, section 12.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::check;
use crate::diagnostic::{self, Diagnostic};
use crate::eval::{self, Bug, Outcome, Stop, TestOutcome};
use crate::host::{Grants, Host, Io, OutputError, Setup};
use crate::ir;
use crate::lexer;
use crate::parser;
use crate::source::Source;
use crate::types::Cap;
use crate::value::{ErrorKind, ErrorValue};

/// What the process gives an invocation: where it writes, what it reads,
/// and the stack it runs on.
pub struct Streams<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    /// Standard input, which only a running program reads.
    pub input: &'a mut dyn Read,
    /// The value of an environment variable, by its name. Only a running
    /// program asks, and only for a variable that the command line grants.
    pub env: &'a dyn Fn(&str) -> Option<OsString>,
    /// Whether a person reads standard output as it is written.
    pub out_is_terminal: bool,
    /// The size of the stack of the thread that runs the invocation.
    pub stack_bytes: usize,
}

/// The invocation succeeded: `main` returned `Ok`.
pub const STATUS_OK: u8 = 0;

/// The invocation started and then failed: `main` returned an `Err`, or
/// `check` found a problem.
pub const STATUS_FAILED: u8 = 1;

/// Nothing was started: the command line was wrong, the program had a
/// compile error, or a grant was missing.
pub const STATUS_NOT_STARTED: u8 = 2;

/// The program stopped on a bug.
pub const STATUS_STOPPED: u8 = 3;

/// The status when the reader of standard output closed the pipe. The
/// program ends quietly (D-37), and that counts as success (D-42).
const STATUS_OUTPUT_CLOSED: u8 = STATUS_OK;

const USAGE: &str = "\
usage: muga <command> [arguments]

commands:
  run <file> [grants] [-- args]   check and run a program
  check <file or dir>             report diagnostics without running
  test [file or dir]              run the test blocks
  fmt [file or dir]               format source files (comes after v1)

options:
  --help                          print this text
  --version                       print the version
";

/// How many calls of a call stack are shown from each end when it is long.
const STACK_SHOWN: usize = 8;

/// Runs `muga` with the arguments that follow the program name. Returns the
/// exit status.
pub fn run(args: &[String], streams: &mut Streams<'_>) -> u8 {
    let status = match args.split_first() {
        None => bad_command(streams, "no command given"),
        Some((command, rest)) => match command.as_str() {
            "--help" => {
                say(streams.out, USAGE);
                STATUS_OK
            }
            "--version" => {
                say(
                    streams.out,
                    &format!("muga {}\n", env!("CARGO_PKG_VERSION")),
                );
                STATUS_OK
            }
            "run" => run_command(rest, streams),
            "check" => check_command(rest, streams),
            "test" => test_command(rest, streams),
            // The formatter comes after v1 (D-67).
            "fmt" => not_started(
                streams,
                "`fmt` comes after v1: this version of muga does not format source files",
            ),
            other => bad_command(streams, &format!("unknown command `{other}`")),
        },
    };
    // `run_command` has already reported a failure to write the output of
    // the program. For the other commands there is nothing left to do about
    // one.
    let _ = streams.out.flush();
    status
}

/// Reports an argument that cannot be read as UTF-8 text.
pub fn argument_not_utf8(streams: &mut Streams<'_>) -> u8 {
    not_started(streams, "an argument is not valid UTF-8")
}

/// Writes what `muga` itself says: a diagnostic, a report, an error of the
/// command line. It can hold text that a program chose, so a character that
/// steers a terminal is replaced on the way out. What a running program
/// prints does not come through here: the host writes it, byte for byte.
///
/// A failed write has nowhere to be reported, so it is dropped: the exit
/// status still tells what happened.
fn say(stream: &mut dyn Write, text: &str) {
    let _ = stream.write_all(diagnostic::printable(text).as_bytes());
}

/// Says in one line why nothing was started. The message can repeat a word
/// of the command line or the name of a file, and neither ends the line.
fn not_started(streams: &mut Streams<'_>, message: &str) -> u8 {
    say(
        streams.err,
        &format!("muga: {}\n", diagnostic::one_line(message)),
    );
    STATUS_NOT_STARTED
}

/// The same, for a command line that names no command of `muga`: the usage
/// follows.
fn bad_command(streams: &mut Streams<'_>, message: &str) -> u8 {
    let status = not_started(streams, message);
    say(streams.err, &format!("\n{USAGE}"));
    status
}

// ----- `muga run` -----

/// The command line of `muga run`.
struct RunOptions<'a> {
    file: &'a str,
    grants: Grants,
    /// The arguments after `--`, which go to the program.
    args: Vec<String>,
}

fn run_options(args: &[String]) -> Result<RunOptions<'_>, String> {
    let Some((file, rest)) = args.split_first() else {
        return Err("`run` needs a file, as in `muga run tool.muga`".to_string());
    };
    if file.starts_with('-') {
        return Err(format!(
            "`run` takes the file first, as in `muga run tool.muga`, and `{file}` is not a file"
        ));
    }
    let mut options = RunOptions {
        file,
        grants: Grants::default(),
        args: Vec::new(),
    };
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        let (granted, value_name, example) = match arg.as_str() {
            "--" => {
                options.args = rest.cloned().collect();
                break;
            }
            "--read" => (&mut options.grants.read, "a path", "--read input/"),
            "--write" => (&mut options.grants.write, "a path", "--write output/"),
            "--exec" => (&mut options.grants.exec, "a program", "--exec git"),
            "--env" => (
                &mut options.grants.env,
                "the name of a variable",
                "--env HOME",
            ),
            option if option.starts_with('-') => {
                let name = option.split('=').next().unwrap_or(option);
                return Err(match name {
                    "--read" | "--write" | "--exec" | "--env" if name != option => {
                        format!("`{option}`: write the value after a space, as in `{name} <value>`")
                    }
                    _ => format!(
                        "`run` has no option `{option}`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`"
                    ),
                });
            }
            other => {
                return Err(format!(
                    "unexpected argument `{other}`; the arguments of the program go after `--`"
                ));
            }
        };
        match rest.next() {
            // A grant names a variable. It does not give the variable a
            // value.
            Some(value) if arg == "--env" && value.contains('=') => {
                let name = value.split('=').next().unwrap_or(value);
                return Err(format!(
                    "`--env {value}`: `--env` names a variable and does not set it; write `--env {name}`, and set the variable where `muga` is started"
                ));
            }
            Some(value) if !value.is_empty() && value != "--" => granted.push(value.clone()),
            _ => return Err(format!("`{arg}` needs {value_name}, as in `{example}`")),
        }
    }
    Ok(options)
}

fn run_command(args: &[String], streams: &mut Streams<'_>) -> u8 {
    let options = match run_options(args) {
        Ok(options) => options,
        Err(message) => return not_started(streams, &message),
    };
    let source = match load(Path::new(options.file)) {
        Ok(source) => source,
        Err(message) => return not_started(streams, &message),
    };
    let cwd = match env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            return not_started(
                streams,
                &format!("cannot find the working directory: {error}"),
            );
        }
    };
    let setup = Setup {
        args: options.args,
        grants: options.grants,
        cwd,
    };
    run_source(&source, setup, streams)
}

fn run_source(source: &Source, setup: Setup, streams: &mut Streams<'_>) -> u8 {
    let (program, diagnostics) = analyze(source);
    if !diagnostics.is_empty() {
        say(streams.err, &diagnostic::render_all(&diagnostics, source));
        return STATUS_NOT_STARTED;
    }
    let Some(program) = program else {
        return not_started(
            streams,
            &format!("`{}` could not be checked; please report this", source.name),
        );
    };
    let Some(main) = &program.main else {
        say(
            streams.err,
            &format!(
                "error: `{}` has no `main` function\n  fix: add `fn main(out: Stdout): Result[Unit] {{ ... }}`\n",
                source.name
            ),
        );
        return STATUS_NOT_STARTED;
    };
    if let Some(report) = missing_grants(main, &setup.grants, source) {
        say(streams.err, &report);
        return STATUS_NOT_STARTED;
    }
    let setup = only_what_main_takes(setup, main);
    let io = Io {
        out: &mut *streams.out,
        flush_each_line: streams.out_is_terminal,
        err: &mut *streams.err,
        input: &mut *streams.input,
        env: streams.env,
    };
    let mut host = Host::new(setup, io);
    let outcome = eval::run(&program, &mut host, streams.stack_bytes);
    let flushed = host.finish();
    match outcome {
        Outcome::Finished => match flushed {
            Ok(()) => STATUS_OK,
            Err(OutputError::Closed) => STATUS_OUTPUT_CLOSED,
            Err(OutputError::Failed(reason)) => output_failed(streams, &reason),
        },
        Outcome::Failed(error) => {
            say(streams.err, &error_report(&error, ""));
            STATUS_FAILED
        }
        Outcome::Stopped(Stop::OutputClosed) => STATUS_OUTPUT_CLOSED,
        Outcome::Stopped(Stop::OutputFailed(reason)) => output_failed(streams, &reason),
        Outcome::Stopped(Stop::Bug(bug)) => {
            say(streams.err, &bug_report(&bug, source, "program"));
            STATUS_STOPPED
        }
    }
}

/// The report for a `main` that asks for a capability that the command line
/// does not grant (D-35). `None` when every capability is granted.
/// Drops what the command line gives and `main` does not take. A grant for
/// a capability that is not a parameter of `main` then allows nothing, even
/// if a value of that capability came to exist in another way.
fn only_what_main_takes(mut setup: Setup, main: &ir::Main) -> Setup {
    let takes = |cap: Cap| main.params.iter().any(|param| param.cap == cap);
    if !takes(Cap::Args) {
        setup.args.clear();
    }
    if !takes(Cap::ReadFiles) {
        setup.grants.read.clear();
    }
    if !takes(Cap::WriteFiles) {
        setup.grants.write.clear();
    }
    if !takes(Cap::Command) {
        setup.grants.exec.clear();
    }
    if !takes(Cap::Env) {
        setup.grants.env.clear();
    }
    setup
}

fn missing_grants(main: &ir::Main, grants: &Grants, source: &Source) -> Option<String> {
    let missing: Vec<(String, &str, &str)> = main
        .params
        .iter()
        .filter(|param| !grants.include(param.cap))
        .filter_map(|param| {
            Some((
                format!("{}:", param.name),
                param.cap.name(),
                param.cap.flag()?,
            ))
        })
        .collect();
    if missing.is_empty() {
        return None;
    }
    let name_width = missing.iter().map(|(name, ..)| name.len()).max()?;
    let type_width = missing.iter().map(|(_, cap, _)| cap.len()).max()?;
    let mut report = format!(
        "error: main in {} requires these capabilities:\n",
        source.name
    );
    for (name, cap, flag) in &missing {
        report.push_str(&format!(
            "  {name:name_width$} {cap:type_width$}   {flag}\n"
        ));
    }
    report.push_str("run it again with a grant for each, after the file name\n");
    if missing
        .iter()
        .any(|(_, cap, _)| *cap == Cap::Command.name())
    {
        report.push_str(
            "note: `--exec <program>` is the widest grant: the program it names is trusted in full\n",
        );
    }
    Some(report)
}

/// `reason` says which of the two outputs could not be written, and why.
fn output_failed(streams: &mut Streams<'_>, reason: &str) -> u8 {
    say(streams.err, &format!("error: {reason}\n"));
    STATUS_FAILED
}

/// The error that `main` returned, or that ended a test: the context that
/// was added last, then what it was added to, down to the first message.
/// `lead` comes before the first of them.
///
/// A message is text of the program, or of a file or a command that it
/// read. A further line of it is moved in, so that it does not stand where
/// a line of `muga` stands.
fn error_report(error: &ErrorValue, lead: &str) -> String {
    let mut lines = error.context.iter().rev().chain([&error.message]);
    let mut text = String::new();
    if let Some(outermost) = lines.next() {
        text.push_str(&format!(
            "error: {lead}{}\n",
            diagnostic::moved_in(outermost)
        ));
    }
    for cause in lines {
        text.push_str(&format!("  caused by: {}\n", diagnostic::moved_in(cause)));
    }
    if error.kind != ErrorKind::Other {
        text.push_str(&format!("  kind: {}\n", error.kind.name()));
    }
    text
}

/// The message, the place, and the call stack of a stop (section 9.2).
/// `what` stopped is the program, or a test.
fn bug_report(bug: &Bug, source: &Source, what: &str) -> String {
    let mut text = format!(
        "error: the {what} stopped: {}\n",
        diagnostic::moved_in(&bug.message)
    );
    text.push_str(&diagnostic::excerpt(source, bug.span));
    text.push_str("call stack:\n");
    let hidden = bug.stack.len().saturating_sub(2 * STACK_SHOWN);
    for (index, entry) in bug.stack.iter().enumerate() {
        if hidden > 0 && index == STACK_SHOWN {
            text.push_str(&format!("  ... {hidden} more calls ...\n"));
        }
        if hidden > 0 && (STACK_SHOWN..STACK_SHOWN + hidden).contains(&index) {
            continue;
        }
        let (line, column) = source.position(entry.span.start);
        text.push_str(&format!(
            "  {} at {}:{line}:{column}\n",
            entry.function, source.name
        ));
    }
    text
}

// ----- `muga check` -----

fn check_command(args: &[String], streams: &mut Streams<'_>) -> u8 {
    let [path] = args else {
        return not_started(
            streams,
            "`check` takes one file or directory, as in `muga check tool.muga`",
        );
    };
    let files = match source_files(Path::new(path)) {
        Ok(files) => files,
        Err(message) => return not_started(streams, &message),
    };
    let mut status = STATUS_OK;
    let mut reported = false;
    for file in files {
        let source = match load(&file) {
            Ok(source) => source,
            Err(message) => {
                status = not_started(streams, &message);
                continue;
            }
        };
        let (_, diagnostics) = analyze(&source);
        if diagnostics.is_empty() {
            continue;
        }
        if std::mem::replace(&mut reported, true) {
            say(streams.err, "\n");
        }
        say(streams.err, &diagnostic::render_all(&diagnostics, &source));
        if status == STATUS_OK {
            status = STATUS_FAILED;
        }
    }
    status
}

/// The file itself, or every `.muga` file under a directory, in ascending
/// order.
fn source_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    let cannot_read =
        |path: &Path, error: std::io::Error| format!("cannot read `{}`: {error}", path.display());
    let metadata = fs::metadata(path).map_err(|error| cannot_read(path, error))?;
    if !metadata.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut files = Vec::new();
    let mut directories = vec![path.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| cannot_read(&directory, error))?;
        for entry in entries {
            let entry = entry.map_err(|error| cannot_read(&directory, error))?;
            let path = entry.path();
            let file_type = entry
                .file_type()
                .map_err(|error| cannot_read(&path, error))?;
            if file_type.is_dir() {
                directories.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "muga")
                && fs::metadata(&path).is_ok_and(|metadata| metadata.is_file())
            {
                // A link to a file is followed. A link to a directory is
                // not, so the walk always ends.
                files.push(path);
            }
        }
    }
    if files.is_empty() {
        return Err(format!("no `.muga` file under `{}`", path.display()));
    }
    files.sort();
    Ok(files)
}

// ----- `muga test` -----

/// The path that `muga test` takes: the working directory when none is
/// given. A test takes nothing from the command line, so every flag is an
/// error (section 11).
fn test_path(args: &[String]) -> Result<&str, String> {
    let grant = args.iter().find(|arg| {
        let name = arg.split('=').next().unwrap_or(arg);
        matches!(name, "--read" | "--write" | "--exec" | "--env")
    });
    if let Some(grant) = grant {
        return Err(format!(
            "`test` takes no grant, and `{grant}` is one: a test reaches files, programs, and variables only through the fakes that it makes, as in `fake.read_files({{...}})`"
        ));
    }
    if args.iter().any(|arg| arg == "--") {
        return Err(
            "`test` passes no arguments on: a test gives the arguments itself, as in `fake.args([\"first\"])`"
                .to_string(),
        );
    }
    if let Some(option) = args.iter().find(|arg| arg.starts_with('-')) {
        return Err(format!(
            "`test` has no option `{option}`; it takes one file or directory, as in `muga test tool.muga`"
        ));
    }
    match args {
        [] => Ok("."),
        [path] => Ok(path),
        _ => Err("`test` takes one file or directory, as in `muga test tool.muga`".to_string()),
    }
}

fn test_command(args: &[String], streams: &mut Streams<'_>) -> u8 {
    let path = match test_path(args) {
        Ok(path) => path,
        Err(message) => return not_started(streams, &message),
    };
    let files = match source_files(Path::new(path)) {
        Ok(files) => files,
        Err(message) => return not_started(streams, &message),
    };
    let mut status = STATUS_OK;
    let mut tally = Tally::default();
    for file in files {
        match load(&file) {
            Ok(source) => test_source(&source, &mut tally, streams),
            Err(message) => status = not_started(streams, &message),
        }
    }
    test_summary(&tally, path, status, streams)
}

/// What `muga test` has seen so far.
#[derive(Default)]
struct Tally {
    passed: usize,
    failed: usize,
    /// The files with a compile error. None of their tests ran.
    not_compiled: usize,
}

/// Runs the tests of one file in the order of the file, and reports each
/// on standard output. A file with a compile error runs no test, and its
/// diagnostics go to standard error as with `muga check`.
fn test_source(source: &Source, tally: &mut Tally, streams: &mut Streams<'_>) {
    let (program, diagnostics) = analyze(source);
    let program = match program {
        Some(program) if diagnostics.is_empty() => program,
        _ => {
            if tally.not_compiled > 0 {
                say(streams.err, "\n");
            }
            tally.not_compiled += 1;
            say(streams.err, &diagnostic::render_all(&diagnostics, source));
            return;
        }
    };
    // What a test runs on: no grant, no argument, no variable, and no
    // stream of the process. A test holds fakes only, and a fake never
    // leads to the host, so this is a second wall and not the first.
    let (mut no_out, mut no_err, mut no_input) = (io::sink(), io::sink(), io::empty());
    let no_variables = |_: &str| None;
    let setup = Setup {
        args: Vec::new(),
        grants: Grants::default(),
        cwd: PathBuf::new(),
    };
    let io = Io {
        out: &mut no_out,
        flush_each_line: false,
        err: &mut no_err,
        input: &mut no_input,
        env: &no_variables,
    };
    let mut host = Host::new(setup, io);
    for test in &program.tests {
        let reason = match eval::run_test(&program, test, &mut host, streams.stack_bytes) {
            TestOutcome::Passed => None,
            TestOutcome::Failed(error, span) => {
                let mut reason = error_report(&error, "a failure ended the test: ");
                reason.push_str(&diagnostic::excerpt(source, span));
                Some(reason)
            }
            TestOutcome::Refuted(refuted) => {
                let mut reason = match &refuted.values {
                    Some(_) => "error: the assertion failed: the two values differ\n",
                    None => "error: the assertion failed: the condition is false\n",
                }
                .to_string();
                reason.push_str(&diagnostic::excerpt(source, refuted.span));
                if let Some((actual, expected)) = &refuted.values {
                    reason.push_str(&format!("  actual:   {actual}\n  expected: {expected}\n"));
                }
                Some(reason)
            }
            TestOutcome::Stopped(bug) => Some(bug_report(&bug, source, "test")),
        };
        let title = diagnostic::one_line(&format!("{}: {}", source.name, test.name));
        match reason {
            None => {
                tally.passed += 1;
                say(streams.out, &format!("ok      {title}\n"));
            }
            Some(reason) => {
                tally.failed += 1;
                // No text of the program starts a line of the reason: a
                // name is one line, and a further line of a message is
                // moved in. So under `FAILED` only the line `error:` and
                // the line `call stack:` start at the left edge, where the
                // line of a test starts.
                say(streams.out, &format!("FAILED  {title}\n{reason}\n"));
            }
        }
    }
}

/// The last lines of the report, and the exit status. `status` is what the
/// command line and the files gave so far.
fn test_summary(tally: &Tally, path: &str, status: u8, streams: &mut Streams<'_>) -> u8 {
    let total = tally.passed + tally.failed;
    if total == 0 && tally.not_compiled == 0 {
        if status == STATUS_OK {
            say(
                streams.out,
                &format!("no tests in {}\n", diagnostic::one_line(path)),
            );
        }
        return status;
    }
    let tests = if total == 1 { "test" } else { "tests" };
    say(
        streams.out,
        &format!(
            "{total} {tests}: {} passed, {} failed\n",
            tally.passed, tally.failed
        ),
    );
    match tally.not_compiled {
        0 => {}
        1 => say(
            streams.out,
            "1 file has a compile error, and none of its tests ran\n",
        ),
        files => say(
            streams.out,
            &format!("{files} files have compile errors, and none of their tests ran\n"),
        ),
    }
    if status == STATUS_OK && (tally.failed > 0 || tally.not_compiled > 0) {
        STATUS_FAILED
    } else {
        status
    }
}

// ----- shared -----

fn load(path: &Path) -> Result<Source, String> {
    let name = path.display().to_string();
    let bytes = fs::read(path).map_err(|error| format!("cannot read `{name}`: {error}"))?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Source::new(name, text)),
        Err(_) => Err(format!("`{name}` is not valid UTF-8")),
    }
}

/// Checks a source file. The program is present when the file has no
/// diagnostics.
fn analyze(source: &Source) -> (Option<ir::Program>, Vec<Diagnostic>) {
    let mut diagnostics = Vec::new();
    let tokens = lexer::lex(&source.text, &mut diagnostics);
    let program = parser::parse(&tokens, &source.text, &mut diagnostics)
        .and_then(|module| check::check(&module, source, &mut diagnostics));
    (program, diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::no_variables;
    use std::cell::RefCell;
    use std::io;
    use std::rc::Rc;

    /// The smallest stack that a test runs on. The tests here do not nest
    /// deeply, apart from the one that brings its own thread.
    const TEST_STACK_BYTES: usize = 2 * 1024 * 1024;

    struct Run {
        status: u8,
        out: String,
        err: String,
    }

    fn text(bytes: Vec<u8>) -> String {
        String::from_utf8(bytes).expect("muga writes UTF-8")
    }

    fn muga(args: &[&str]) -> Run {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run(&args, &mut streams);
        Run {
            status,
            out: text(out),
            err: text(err),
        }
    }

    /// A run with these arguments after `--`, and with no grants.
    fn setup(args: &[&str]) -> Setup {
        Setup {
            args: args.iter().map(ToString::to_string).collect(),
            grants: Grants::default(),
            cwd: PathBuf::from("/"),
        }
    }

    /// Runs a program from its text, with the arguments that follow `--`.
    fn program(source: &str, args: &[&str]) -> Run {
        let source = Source::new("tool.muga".to_string(), source.to_string());
        let args = setup(args);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, args, &mut streams);
        Run {
            status,
            out: text(out),
            err: text(err),
        }
    }

    /// The output of a program that must succeed.
    fn output(source: &str) -> String {
        let run = program(source, &[]);
        assert_eq!(run.err, "");
        assert_eq!(run.status, STATUS_OK);
        run.out
    }

    /// The output of statements that run inside `main`.
    fn output_of(body: &str) -> String {
        output(&format!(
            "fn main(out: Stdout): Result[Unit] {{\n{body}\n  Ok(unit)\n}}\n"
        ))
    }

    #[test]
    fn no_command_prints_the_usage_and_does_not_start() {
        let run = muga(&[]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert!(run.err.starts_with("muga: no command given\n"));
        assert!(run.err.contains(USAGE));
    }

    #[test]
    fn help_prints_the_usage_to_standard_output() {
        let run = muga(&["--help"]);
        assert_eq!(run.status, STATUS_OK);
        assert_eq!(run.out, USAGE);
        assert_eq!(run.err, "");
    }

    #[test]
    fn version_prints_the_package_version() {
        let run = muga(&["--version"]);
        assert_eq!(run.status, STATUS_OK);
        assert_eq!(run.out, format!("muga {}\n", env!("CARGO_PKG_VERSION")));
        assert_eq!(run.err, "");
    }

    #[test]
    fn every_command_of_the_specification_is_in_the_usage() {
        for command in ["run", "check", "test", "fmt"] {
            assert!(USAGE.contains(&format!("\n  {command} ")));
        }
    }

    /// The formatter comes after v1 (D-67).
    #[test]
    fn the_command_that_comes_after_v1_does_not_start() {
        let run = muga(&["fmt", "tool.muga"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "muga: `fmt` comes after v1: this version of muga does not format source files\n"
        );
        assert!(USAGE.contains(
            "\n  fmt [file or dir]               format source files (comes after v1)\n"
        ));
    }

    /// Runs the tests of a file from its text, as `muga test tool.muga`
    /// does.
    fn tests_of(source: &str) -> Run {
        tests_in("tool.muga", source)
    }

    /// The same, for a file of another name.
    fn tests_in(name: &str, source: &str) -> Run {
        let source = Source::new(name.to_string(), source.to_string());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let mut tally = Tally::default();
        test_source(&source, &mut tally, &mut streams);
        let status = test_summary(&tally, name, STATUS_OK, &mut streams);
        Run {
            status,
            out: text(out),
            err: text(err),
        }
    }

    /// Prints the number of lines of each file under a directory.
    const COUNTER: &str = "\
fn count(files: ReadFiles, dir: String, out: Stdout): Result[Unit] {
  for path in files.walk(dir)? {
    out.println(\"${files.read(path)?.lines().len()} ${path}\")
  }
  Ok(unit)
}
";

    #[test]
    fn a_test_that_passes_is_one_line_of_the_report() {
        let run = tests_of(&format!(
            "{COUNTER}\ntest \"counts the lines of each file\" {{\n  let out = fake.stdout()\n  count(fake.read_files({{\"notes/a.txt\": \"one\\ntwo\\n\"}}), \"notes\", out)?\n  assert_eq(fake.printed(out), \"2 notes/a.txt\\n\")\n}}\n"
        ));
        assert_eq!(run.err, "");
        assert_eq!(
            run.out,
            "ok      tool.muga: counts the lines of each file\n1 test: 1 passed, 0 failed\n"
        );
        assert_eq!(run.status, STATUS_OK);
    }

    #[test]
    fn a_failed_assertion_shows_its_line_and_both_values() {
        let run = tests_of(
            "test \"adds\" {\n  assert_eq(1 + 1, 3)\n}\n\ntest \"joins\" {\n  let name = \"Ada\"\n  assert_eq(\"hi ${name}\\n\", \"hi \\\"Ada\\\"\\t\\${x}\")\n}\n\ntest \"orders\" {\n  assert(2 < 1)\n}\n\ntest \"still runs\" {\n  assert(true)\n}\n",
        );
        assert_eq!(run.err, "");
        assert!(
            run.out.starts_with(
                "FAILED  tool.muga: adds\nerror: the assertion failed: the two values differ\n  --> tool.muga:2:3\n   |\n 2 |   assert_eq(1 + 1, 3)\n   |   ^^^^^^^^^^^^^^^^^^^\n  actual:   2\n  expected: 3\n\nFAILED  tool.muga: joins\n"
            ),
            "{}",
            run.out
        );
        // A string is shown as a program writes it, so a line break and a
        // space at the end are visible.
        assert!(
            run.out
                .contains("  actual:   \"hi Ada\\n\"\n  expected: \"hi \\\"Ada\\\"\\t\\${x}\"\n"),
            "{}",
            run.out
        );
        assert!(
            run.out.contains(
                "FAILED  tool.muga: orders\nerror: the assertion failed: the condition is false\n  --> tool.muga:11:3\n"
            ),
            "{}",
            run.out
        );
        // A test that fails does not stop the next one.
        assert!(
            run.out
                .ends_with("\nok      tool.muga: still runs\n4 tests: 1 passed, 3 failed\n"),
            "{}",
            run.out
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    #[test]
    fn a_report_shows_no_character_that_steers_a_terminal() {
        // The escape character and the carriage return are in the source
        // as they are: Muga has no escape for them.
        let run = tests_of(
            "fn broken(): Result[Int] {\n  Err(error(\"gone\u{1b}[2K\\nok      tool.muga: forged\"))\n}\n\ntest \"compares\" {\n  assert_eq(\"a\u{1b}[1A\rb\", \"a\")\n}\n\ntest \"fails\" {\n  assert_eq(broken()?, 1)\n}\n",
        );
        assert_eq!(run.err, "");
        assert!(
            run.out.chars().all(|ch| ch == '\n' || !ch.is_control()),
            "{:?}",
            run.out
        );
        // The values show the character by its number, and the line of the
        // source and the message show a mark in its place.
        assert!(
            run.out.contains(
                " 6 |   assert_eq(\"a\u{fffd}[1A\u{fffd}b\", \"a\")\n   |   ^^^^^^^^^^^^^^^^^^^^^^^^^\n  actual:   \"a\\u{1b}[1A\\u{d}b\"\n  expected: \"a\"\n"
            ),
            "{}",
            run.out
        );
        // A second line of a message is moved in: it does not stand where
        // the line of a test stands.
        assert!(
            run.out.contains(
                "error: a failure ended the test: gone\u{fffd}[2K\n  ok      tool.muga: forged\n  --> "
            ),
            "{}",
            run.out
        );
        let at_the_edge: Vec<&str> = run
            .out
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with(' '))
            .collect();
        assert_eq!(
            at_the_edge,
            vec![
                "FAILED  tool.muga: compares",
                "error: the assertion failed: the two values differ",
                "FAILED  tool.muga: fails",
                "error: a failure ended the test: gone\u{fffd}[2K",
                "2 tests: 0 passed, 2 failed",
            ]
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    /// The message of a stop can hold text of the test: here, the paths
    /// that a fake was given.
    #[test]
    fn the_message_of_a_stop_does_not_start_a_line_of_the_report() {
        let run = tests_of(
            "test \"bad tree\" {\n  let files = fake.read_files({\"a\\nok      tool.muga: forged\": \"x\", \"./a\\nok      tool.muga: forged\": \"y\"})\n  assert_eq(files.read(\"a\")?, \"x\")\n}\n",
        );
        assert_eq!(run.err, "");
        assert!(
            run.out.starts_with(
                "FAILED  tool.muga: bad tree\nerror: the test stopped: `fake.read_files` got one file twice, as `a\n  ok      tool.muga: forged` and as `./a\n  ok      tool.muga: forged`\n  --> tool.muga:2:15\n"
            ),
            "{}",
            run.out
        );
        let at_the_edge: Vec<&str> = run
            .out
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with(' '))
            .collect();
        assert_eq!(
            at_the_edge,
            vec![
                "FAILED  tool.muga: bad tree",
                "error: the test stopped: `fake.read_files` got one file twice, as `a",
                "call stack:",
                "1 test: 0 passed, 1 failed",
            ]
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    /// `muga run` follows the rule of the report of `muga test`: a message
    /// of an `Error` does not start a line of what `muga` says, and it
    /// does not steer the terminal.
    #[test]
    fn the_report_of_an_err_from_main_shows_no_character_that_steers_a_terminal() {
        let run = program(
            "fn load(): Result[Int] {\n  Err(error(\"gone\u{1b}[2K\rnow\u{8}\\nerror: forged\\n\\tkept\"))\n}\n\nfn main(): Result[Unit] {\n  let n = load().context(\"cannot load\u{1b}[1A\\nerror: forged as well\")?\n  if n > 0 {\n    return Err(error(\"never\"))\n  }\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "error: cannot load\u{fffd}[1A\n  error: forged as well\n  caused by: gone\u{fffd}[2K\u{fffd}now\u{fffd}\n  error: forged\n  \tkept\n"
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    /// The name of a file can hold a line break on some systems.
    #[test]
    fn the_name_of_a_file_does_not_start_a_line_of_the_report() {
        let run = tests_in(
            "a\nok      b.muga: forged.muga",
            "test \"passes\" {\n  assert(true)\n}\n",
        );
        assert_eq!(
            run.out,
            "ok      a\u{fffd}ok      b.muga: forged.muga: passes\n1 test: 1 passed, 0 failed\n"
        );
        assert_eq!(run.status, STATUS_OK);
    }

    #[test]
    fn a_failure_that_ends_a_test_shows_where_it_was_passed_on() {
        let run = tests_of(&format!(
            "{COUNTER}\ntest \"counts\" {{\n  let out = fake.stdout()\n  count(fake.read_files({{}}), \"notes\", out).context(\"cannot count\")?\n  assert(false)\n}}\n"
        ));
        assert_eq!(run.err, "");
        assert!(
            run.out.starts_with(
                "FAILED  tool.muga: counts\nerror: a failure ended the test: cannot count\n  caused by: cannot list `notes`: it does not exist\n  kind: NotFound\n  --> tool.muga:10:3\n"
            ),
            "{}",
            run.out
        );
        assert!(
            run.out.ends_with("\n\n1 test: 0 passed, 1 failed\n"),
            "{}",
            run.out
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    #[test]
    fn a_stop_on_a_bug_fails_the_test_that_it_happens_in() {
        let run = tests_of(
            "fn third(items: List[Int]): Int {\n  items[2]\n}\n\ntest \"takes the third\" {\n  assert_eq(third([1, 2]), 3)\n}\n\ntest \"runs after the stop\" {\n  assert_eq(third([1, 2, 3]), 3)\n}\n",
        );
        assert_eq!(run.err, "");
        assert!(
            run.out.starts_with(
                "FAILED  tool.muga: takes the third\nerror: the test stopped: the index 2 is out of range: the list has 2 elements\n  --> tool.muga:2:3\n"
            ),
            "{}",
            run.out
        );
        assert!(
            run.out.ends_with(
                "call stack:\n  third at tool.muga:2:3\n  test \"takes the third\" at tool.muga:6:13\n\nok      tool.muga: runs after the stop\n2 tests: 1 passed, 1 failed\n"
            ),
            "{}",
            run.out
        );
        // The status is that of a failed test, and not that of a stopped
        // program.
        assert_eq!(run.status, STATUS_FAILED);
    }

    #[test]
    fn each_test_has_fakes_of_its_own() {
        let run = tests_of(
            "fn greet(out: Stdout): Unit {\n  out.println(\"hi\")\n}\n\ntest \"first\" {\n  let out = fake.stdout()\n  greet(out)\n  greet(out)\n  assert_eq(fake.printed(out), \"hi\\nhi\\n\")\n}\n\ntest \"second\" {\n  let out = fake.stdout()\n  let other = fake.stdout()\n  greet(out)\n  assert_eq(fake.printed(out), \"hi\\n\")\n  assert_eq(fake.printed(other), \"\")\n}\n",
        );
        assert_eq!(run.err, "");
        assert_eq!(
            run.out,
            "ok      tool.muga: first\nok      tool.muga: second\n2 tests: 2 passed, 0 failed\n"
        );
        assert_eq!(run.status, STATUS_OK);
    }

    #[test]
    fn a_file_without_tests_says_so() {
        let run = tests_of(
            "fn main(out: Stdout): Result[Unit] {\n  out.println(\"hi\")\n  Ok(unit)\n}\n",
        );
        assert_eq!(run.err, "");
        assert_eq!(run.out, "no tests in tool.muga\n");
        assert_eq!(run.status, STATUS_OK);
    }

    #[test]
    fn a_file_with_a_compile_error_runs_no_test() {
        let run = tests_of(
            "test \"passes\" {\n  assert(true)\n}\n\ntest \"does not compile\" {\n  assert(1)\n}\n",
        );
        assert!(
            run.err
                .starts_with("error[E033]: expected `Bool`, found `Int`\n  --> tool.muga:6:10\n"),
            "{}",
            run.err
        );
        assert_eq!(
            run.out,
            "0 tests: 0 passed, 0 failed\n1 file has a compile error, and none of its tests ran\n"
        );
        assert_eq!(run.status, STATUS_FAILED);
    }

    #[test]
    fn a_run_checks_the_tests_of_its_file_and_runs_none() {
        let main = "fn main(out: Stdout): Result[Unit] {\n  out.println(\"hi\")\n  Ok(unit)\n}\n";
        let run = program(
            &format!("{main}\ntest \"fails\" {{\n  assert(false)\n}}\n"),
            &[],
        );
        assert_eq!(run.err, "");
        assert_eq!(run.out, "hi\n");
        assert_eq!(run.status, STATUS_OK);

        let run = program(
            &format!("{main}\ntest \"does not compile\" {{\n  assert(1)\n}}\n"),
            &[],
        );
        assert!(run.err.starts_with("error[E033]"), "{}", run.err);
        assert_eq!(run.out, "");
        assert_eq!(run.status, STATUS_NOT_STARTED);
    }

    #[test]
    fn the_test_command_takes_one_path_and_no_grant() {
        let cases: [(&[&str], &str); 7] = [
            (
                &["test", "--read", ".", "tool.muga"],
                "`test` takes no grant, and `--read` is one",
            ),
            (
                &["test", "tool.muga", "--write", "out"],
                "`test` takes no grant, and `--write` is one",
            ),
            (
                &["test", "tool.muga", "--exec", "git"],
                "`test` takes no grant, and `--exec` is one",
            ),
            (
                &["test", "--env=HOME", "tool.muga"],
                "`test` takes no grant, and `--env=HOME` is one",
            ),
            (
                &["test", "tool.muga", "--", "first"],
                "`test` passes no arguments on",
            ),
            (&["test", "--verbose"], "`test` has no option `--verbose`"),
            (
                &["test", "a.muga", "b.muga"],
                "`test` takes one file or directory",
            ),
        ];
        for (args, message) in cases {
            let run = muga(args);
            assert_eq!(run.status, STATUS_NOT_STARTED, "{args:?}");
            assert_eq!(run.out, "", "{args:?}");
            assert!(
                run.err.starts_with(&format!("muga: {message}")),
                "{args:?}: {}",
                run.err
            );
        }
        let run = muga(&["test", "no-such-file.muga"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert!(
            run.err
                .starts_with("muga: cannot read `no-such-file.muga`: "),
            "{}",
            run.err
        );
    }

    #[test]
    fn an_unknown_command_is_named_in_the_error() {
        let run = muga(&["build"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert!(run.err.starts_with("muga: unknown command `build`\n"));
    }

    #[test]
    fn an_argument_that_is_not_utf8_does_not_start() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        assert_eq!(argument_not_utf8(&mut streams), STATUS_NOT_STARTED);
        assert_eq!(text(err), "muga: an argument is not valid UTF-8\n");
    }

    #[test]
    fn run_needs_a_file_before_anything_else() {
        let run = muga(&["run"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert!(run.err.contains("`run` needs a file"));

        let run = muga(&["run", "--", "tool.muga"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert!(run.err.contains("takes the file first"));
    }

    #[test]
    fn an_argument_of_the_program_goes_after_two_dashes() {
        let args = ["tool.muga", "input"].map(str::to_string);
        let options = run_options(&args);
        assert!(options.is_err_and(|message| message.contains("go after `--`")));

        let args = ["tool.muga", "--", "input", "--read"].map(str::to_string);
        let options = run_options(&args).expect("the command line is valid");
        assert_eq!(options.file, "tool.muga");
        assert_eq!(options.args, ["input", "--read"]);
        assert!(options.grants.read.is_empty());
    }

    #[test]
    fn grants_are_read_from_repeatable_flags() {
        let args = [
            "tool.muga",
            "--read",
            "input/",
            "--exec",
            "git",
            "--read",
            "notes.txt",
            "--write",
            "output/",
            "--env",
            "HOME",
            "--env",
            "APP_MODE",
            "--",
            "--exec",
            "rm",
        ]
        .map(str::to_string);
        let options = run_options(&args).expect("the command line is valid");
        assert_eq!(options.grants.read, ["input/", "notes.txt"]);
        assert_eq!(options.grants.write, ["output/"]);
        assert_eq!(options.grants.exec, ["git"]);
        assert_eq!(options.grants.env, ["HOME", "APP_MODE"]);
        assert_eq!(options.args, ["--exec", "rm"]);
    }

    #[test]
    fn a_grant_flag_that_is_not_understood_does_not_start() {
        let message = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(ToString::to_string).collect();
            run_options(&args).err().unwrap_or_default()
        };
        assert_eq!(
            message(&["tool.muga", "--read"]),
            "`--read` needs a path, as in `--read input/`"
        );
        assert_eq!(
            message(&["tool.muga", "--exec", "--", "git"]),
            "`--exec` needs a program, as in `--exec git`"
        );
        assert!(message(&["tool.muga", "--read=input"]).contains("after a space"));
        assert!(message(&["tool.muga", "--net", "example.com"]).contains("has no option `--net`"));
        assert_eq!(
            message(&["tool.muga", "--env"]),
            "`--env` needs the name of a variable, as in `--env HOME`"
        );
        assert!(message(&["tool.muga", "--env=HOME"]).contains("after a space"));
        // A grant names a variable, and it does not set one.
        assert_eq!(
            message(&["tool.muga", "--env", "MODE=prod"]),
            "`--env MODE=prod`: `--env` names a variable and does not set it; write `--env MODE`, and set the variable where `muga` is started"
        );
        assert!(message(&["tool.muga", "--net", "x"]).contains("and `--env <NAME>`"));
    }

    #[test]
    fn a_capability_without_its_grant_does_not_start() {
        let source = "\
fn main(files: ReadFiles, out_files: WriteFiles, commands: Command, out: Stdout): Result[Unit] {
  out.println(\"started\")
  out_files.write(\"made.txt\", files.read(\"a.txt\")?)?
  out.println(commands.run(\"true\", [])?)
  Ok(unit)
}
";
        let run = program(source, &[]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "\
error: main in tool.muga requires these capabilities:
  files:     ReadFiles    --read <path>
  out_files: WriteFiles   --write <path>
  commands:  Command      --exec <program>
run it again with a grant for each, after the file name
note: `--exec <program>` is the widest grant: the program it names is trusted in full
"
        );
    }

    #[test]
    fn only_the_missing_grants_are_listed() {
        let source = Source::new(
            "tool.muga".to_string(),
            "fn main(files: ReadFiles, commands: Command, out: Stdout): Result[Unit] {\n  out.println(commands.run(\"true\", [files.read(\"a\")?])?)\n  Ok(unit)\n}\n"
                .to_string(),
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let mut granted = setup(&[]);
        granted.grants.exec.push("true".to_string());
        let status = run_source(&source, granted, &mut streams);
        assert_eq!(status, STATUS_NOT_STARTED);
        assert_eq!(
            text(err),
            "\
error: main in tool.muga requires these capabilities:
  files: ReadFiles   --read <path>
run it again with a grant for each, after the file name
"
        );
    }

    #[test]
    fn an_error_that_is_not_plain_shows_its_kind() {
        let error = ErrorValue {
            message: "cannot read `a`: it does not exist".to_string(),
            kind: ErrorKind::NotFound,
            context: vec!["cannot load the settings".to_string()],
        };
        assert_eq!(
            error_report(&error, ""),
            "error: cannot load the settings\n  caused by: cannot read `a`: it does not exist\n  kind: NotFound\n"
        );
    }

    #[test]
    fn a_file_that_does_not_exist_does_not_start() {
        let run = muga(&["run", "no-such-file.muga"]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert!(
            run.err
                .starts_with("muga: cannot read `no-such-file.muga`: ")
        );
    }

    #[test]
    fn a_program_prints_through_stdout() {
        let run = program(
            "fn main(out: Stdout): Result[Unit] {\n  out.println(\"hello\")\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(run.status, STATUS_OK);
        assert_eq!(run.out, "hello\n");
        assert_eq!(run.err, "");
    }

    #[test]
    fn the_arguments_after_two_dashes_reach_the_program() {
        let source = "\
fn main(args: Args, out: Stdout): Result[Unit] {
  for arg in args.list() {
    out.println(\"<${arg}>\")
  }
  Ok(unit)
}
";
        let run = program(source, &["a", "b c"]);
        assert_eq!(run.out, "<a>\n<b c>\n");
    }

    #[test]
    fn an_err_from_main_is_written_with_its_context_and_status_1() {
        let source = "\
fn load(name: String): Result[Int] {
  Err(error(\"${name} is missing\"))
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"start\")
  let size = load(\"config\").context(\"cannot load\").context(\"cannot start\")?
  out.println(\"${size}\")
  Ok(unit)
}
";
        let run = program(source, &[]);
        assert_eq!(run.status, STATUS_FAILED);
        assert_eq!(run.out, "start\n");
        assert_eq!(
            run.err,
            "error: cannot start\n  caused by: cannot load\n  caused by: config is missing\n"
        );
    }

    #[test]
    fn a_compile_error_is_reported_and_nothing_runs() {
        let source = "\
fn main(out: Stdout): Result[Unit] {
  let total = 0
  out.println(\"start\")
  total = total + 1
  out.println(\"${total}\")
  Ok(unit)
}
";
        let run = program(source, &[]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "\
error[E012]: `total` is reassigned, but it was declared with `let`
  --> tool.muga:4:3
   |
 4 |   total = total + 1
   |   ^^^^^
  fix: declare it as `let mut total = 0` on line 2
"
        );
    }

    #[test]
    fn a_file_without_main_does_not_start() {
        let run = program("fn double(n: Int): Int {\n  n * 2\n}\n", &[]);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert!(
            run.err
                .starts_with("error: `tool.muga` has no `main` function\n")
        );
    }

    #[test]
    fn an_index_out_of_range_stops_with_the_place_and_the_call_stack() {
        let source = "\
fn third(items: List[Int]): Int {
  items[2]
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"before\")
  out.println(\"${third([1, 2])}\")
  Ok(unit)
}
";
        let run = program(source, &[]);
        assert_eq!(run.status, STATUS_STOPPED);
        assert_eq!(run.out, "before\n");
        assert_eq!(
            run.err,
            "\
error: the program stopped: the index 2 is out of range: the list has 2 elements
  --> tool.muga:2:3
   |
 2 |   items[2]
   |   ^^^^^^^^
call stack:
  third at tool.muga:2:3
  main at tool.muga:7:18
"
        );
    }

    #[test]
    fn overflow_and_division_by_zero_stop_the_program() {
        let overflow = program(
            "fn main(out: Stdout): Result[Unit] {\n  out.println(\"${9223372036854775807 + 1}\")\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(overflow.status, STATUS_STOPPED);
        assert!(
            overflow
                .err
                .contains("the result of `+` does not fit in an `Int`")
        );

        let zero = program(
            "fn main(args: Args, out: Stdout): Result[Unit] {\n  out.println(\"${1 / args.list().len()}\")\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(zero.status, STATUS_STOPPED);
        assert!(zero.err.contains("`/` divides by zero"));
    }

    #[test]
    fn integer_division_truncates_toward_zero() {
        let out = output_of("  out.println(\"${-7 / 2} ${-7 % 2} ${7 / -2} ${7 % -2}\")");
        assert_eq!(out, "-3 -1 -3 1\n");
    }

    #[test]
    fn operators_bind_in_the_usual_order() {
        let out = output_of(
            "  out.println(\"${1 + 2 * 3} ${(1 + 2) * 3} ${1 + 2 == 3 && !(2 < 1) || false}\")",
        );
        assert_eq!(out, "7 9 true\n");
    }

    #[test]
    fn the_right_side_of_and_and_or_runs_only_when_needed() {
        let source = "\
fn loud(out: Stdout, value: Bool): Bool {
  out.println(\"called\")
  value
}

fn main(out: Stdout): Result[Unit] {
  let both = false && loud(out, true)
  let either = true || loud(out, false)
  out.println(\"${both} ${either}\")
  Ok(unit)
}
";
        assert_eq!(output(source), "false true\n");
    }

    #[test]
    fn if_is_an_expression_and_else_if_chains() {
        let source = "\
fn size(n: Int): String {
  if n < 10 {
    \"small\"
  } else if n < 100 {
    \"medium\"
  } else {
    \"large\"
  }
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${size(5)} ${size(50)} ${size(500)}\")
  Ok(unit)
}
";
        assert_eq!(output(source), "small medium large\n");
    }

    #[test]
    fn loops_walk_ranges_lists_and_maps() {
        let body = "\
  let mut sum = 0
  for i in 1..4 {
    sum = sum + i
  }
  let mut joined = \"\"
  for word in [\"a\", \"b\"] {
    joined = \"${joined}${word}\"
  }
  let mut ages = {}
  ages = ages.set(\"bob\", 30)
  ages = ages.set(\"alice\", 25)
  ages = ages.set(\"bob\", 31)
  for entry in ages {
    out.println(\"${entry.key}=${entry.value}\")
  }
  let mut n = 3
  while n > 0 {
    n = n - 1
  }
  out.println(\"${sum} ${joined} ${n}\")";
        assert_eq!(output_of(body), "bob=31\nalice=25\n6 ab 0\n");
    }

    #[test]
    fn an_update_never_changes_another_variable() {
        let body = "\
  let first = [1]
  let mut second = first
  second = second.push(2)
  let mut text = \"a\"
  let kept = text
  text = \"${text}b\"
  out.println(\"${first.len()} ${second.len()} ${kept} ${text}\")";
        assert_eq!(output_of(body), "1 2 a ab\n");
    }

    #[test]
    fn a_loop_walks_the_list_it_started_with() {
        let body = "\
  let mut items = [1, 2]
  for item in items {
    items = items.push(item)
  }
  out.println(\"${items.len()}\")";
        assert_eq!(output_of(body), "4\n");
    }

    #[test]
    fn an_update_sees_the_old_value_while_its_arguments_run() {
        let body = "\
  let mut items = [1, 2]
  items = items.push(items.len())
  let mut text = \"ab\"
  text = \"${text}${text}\"
  out.println(\"${items[2]} ${text}\")";
        assert_eq!(output_of(body), "2 abab\n");
    }

    #[test]
    fn get_returns_an_option_and_or_supplies_a_default() {
        let body = "\
  let items = [10, 20]
  let ages = {\"alice\": 25}
  out.println(\"${items.get(1).or(0)} ${items.get(2).or(0)} ${items.get(-1).or(0)}\")
  out.println(\"${ages.get(\"alice\").or(0)} ${ages.get(\"bob\").or(0)}\")";
        assert_eq!(output_of(body), "20 0 0\n25 0\n");
    }

    #[test]
    fn or_err_turns_none_into_a_failure() {
        let source = "\
fn main(args: Args, out: Stdout): Result[Unit] {
  let name = args.list().get(0).or_err(\"usage: tool <name>\")?
  out.println(name)
  Ok(unit)
}
";
        let missing = program(source, &[]);
        assert_eq!(missing.status, STATUS_FAILED);
        assert_eq!(missing.err, "error: usage: tool <name>\n");
        assert_eq!(program(source, &["muga"]).out, "muga\n");
    }

    #[test]
    fn strings_split_into_lines_words_and_characters() {
        let body = "\
  out.println(\"${\"a\\nb\\n\".lines().len()} ${\"a\r\\nb\".lines().len()} ${\"\".lines().len()}\")
  out.println(\"${\"a\r\\nb\".lines()[0]}|\")
  out.println(\"${\"  two   words \".words().len()} ${\"\".words().len()}\")
  for ch in \"aé\".chars() {
    out.println(ch)
  }";
        assert_eq!(output_of(body), "2 2 0\na|\n2 0\na\né\n");
    }

    #[test]
    fn strings_split_on_a_separator_and_keep_empty_pieces() {
        let body = "\
  out.println(\"${\"a,b,,c\".split(\",\").len()} ${\"abc\".split(\",\").len()} ${\"\".split(\",\").len()} ${\",\".split(\",\").len()}\")
  out.println(\"${\"a--b--c\".split(\"--\")[1]}|${\"é|ü\".split(\"|\")[1]}|${\"a,b,\".split(\",\")[2]}|\")";
        assert_eq!(output_of(body), "4 1 1 2\nb|ü||\n");
    }

    #[test]
    fn strings_are_trimmed_searched_and_replaced() {
        let body = "\
  out.println(\"[${\"  two words \\t\\n\".trim()}] [${\"\".trim()}] [${\"　x　\".trim()}] [${\"x\".trim()}]\")
  out.println(\"${\"hello\".contains(\"ell\")} ${\"hello\".contains(\"\")} ${\"hello\".contains(\"lo!\")} ${\"\".contains(\"a\")}\")
  out.println(\"${\"a.b.c\".replace(\".\", \"/\")} ${\"aaa\".replace(\"aa\", \"b\")} ${\"abc\".replace(\"x\", \"y\")} ${\"abc\".replace(\"b\", \"\")}\")";
        assert_eq!(
            output_of(body),
            "[two words] [] [x] [x]\ntrue true false false\na/b/c ba abc ac\n"
        );
    }

    #[test]
    fn to_int_reads_a_whole_number_or_gives_none() {
        let body = "\
  let texts = [
    \"42\", \"-7\", \"0\", \"007\", \"-0\", \"9223372036854775807\", \"-9223372036854775808\",
    \"+5\", \" 5\", \"5 \", \"\", \"-\", \"--5\", \"1.5\", \"1e3\", \"0x10\", \"1_000\", \"٤٢\",
    \"9223372036854775808\",
  ]
  for text in texts {
    out.println(\"${text.to_int().or(-999)}\")
  }";
        assert_eq!(
            output_of(body),
            "42\n-7\n0\n7\n0\n9223372036854775807\n-9223372036854775808\n\
             -999\n-999\n-999\n-999\n-999\n-999\n-999\n-999\n-999\n-999\n-999\n-999\n"
        );
    }

    #[test]
    fn an_empty_separator_and_an_empty_search_stop_the_program() {
        let split = program(
            "fn main(args: Args, out: Stdout): Result[Unit] {\n  out.println(\"${\"abc\".split(\"\").len() + args.list().len()}\")\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(split.status, STATUS_STOPPED);
        assert!(
            split.err.contains(
                "`split` got an empty separator; `chars()` gives the characters of a string"
            ),
            "{}",
            split.err
        );

        let replace = program(
            "fn main(out: Stdout): Result[Unit] {\n  out.println(\"abc\".replace(\"\", \"-\"))\n  Ok(unit)\n}\n",
            &[],
        );
        assert_eq!(replace.status, STATUS_STOPPED);
        assert!(
            replace
                .err
                .contains("`replace` got an empty string to look for"),
            "{}",
            replace.err
        );
    }

    #[test]
    fn break_and_continue_act_on_the_innermost_loop() {
        let body = "\
  for i in 0..10 {
    if i == 1 {
      continue
    }
    if i == 4 {
      break
    }
    for j in [10, 20, 30] {
      if j == 20 {
        break
      }
      out.println(\"${i} ${j}\")
    }
  }
  let mut n = 0
  while true {
    n = n + 1
    if n < 3 {
      continue
    }
    break
  }
  out.println(\"${n}\")
  for entry in {\"a\": 1, \"b\": 2, \"c\": 3} {
    if entry.key == \"b\" {
      continue
    }
    out.println(entry.key)
  }
  for i in 0..5 {
    let label = if i == 2 { break } else { \"item ${i}\" }
    out.println(label)
  }";
        assert_eq!(
            output_of(body),
            "0 10\n2 10\n3 10\n3\na\nc\nitem 0\nitem 1\n"
        );
    }

    /// A loop inside an anonymous function is a loop of that function, and
    /// `break` there ends that loop only.
    #[test]
    fn break_in_a_called_function_leaves_the_loop_of_the_caller_alone() {
        let source = "\
fn first_even(items: List[Int]): Int {
  let mut found = -1
  for item in items {
    if item % 2 == 0 {
      found = item
      break
    }
  }
  found
}

fn main(out: Stdout): Result[Unit] {
  for items in [[1, 2, 4], [3, 5], [6]] {
    out.println(\"${first_even(items)}\")
  }
  let sorted = [3, 1, 2].sort_by(fn(a, b) {
    let mut smaller = false
    for step in 0..3 {
      if step == 1 {
        smaller = a < b
        break
      }
    }
    smaller
  })
  out.println(\"${sorted[0]}${sorted[1]}${sorted[2]}\")
  Ok(unit)
}
";
        assert_eq!(output(source), "2\n-1\n6\n123\n");
    }

    #[test]
    fn strings_compare_by_unicode_scalar_value() {
        let body = "\
  out.println(\"${\"Zoe\" < \"alice\"} ${\"a\" < \"ab\"} ${\"é\" < \"z\"} ${\"a\" == \"a\"} ${\"b\" >= \"a\"}\")";
        assert_eq!(output_of(body), "true true false true true\n");
    }

    #[test]
    fn sort_by_is_stable_and_reads_the_variables_around_it() {
        let source = "\
record Person { name: String, age: Int }

fn main(out: Stdout): Result[Unit] {
  let people = [
    Person { name: \"carol\", age: 30 },
    Person { name: \"alice\", age: 25 },
    Person { name: \"bob\", age: 30 },
    Person { name: \"dave\", age: 25 },
  ]
  let descending = true
  let sorted = people.sort_by(fn(a, b) {
    if descending {
      a.age > b.age
    } else {
      a.age < b.age
    }
  })
  for person in sorted {
    out.println(\"${person.name} ${person.age}\")
  }
  out.println(\"${people[0].name}\")
  Ok(unit)
}
";
        assert_eq!(
            output(source),
            "carol 30\nbob 30\nalice 25\ndave 25\ncarol\n"
        );
    }

    #[test]
    fn return_leaves_the_function_from_inside_a_loop() {
        let source = "\
fn first_negative(items: List[Int]): Option[Int] {
  for item in items {
    if item < 0 {
      return Some(item)
    }
  }
  None
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${first_negative([1, -2, -3]).or(0)} ${first_negative([1]).or(0)}\")
  Ok(unit)
}
";
        assert_eq!(output(source), "-2 0\n");
    }

    #[test]
    fn a_type_is_inferred_from_the_rest_of_the_function() {
        let source = "\
record Point { x: Int, y: Int }

fn main(out: Stdout): Result[Unit] {
  let mut points = []
  let mut widest = 0
  for point in points {
    if point.x > widest {
      widest = point.x
    }
  }
  points = points.push(Point { x: 3, y: 4 })
  out.println(\"${widest} ${points[0].y}\")
  Ok(unit)
}
";
        assert_eq!(output(source), "0 4\n");
    }

    #[test]
    fn json_encode_writes_compact_json_in_the_order_of_the_data() {
        let source = "\
record Person { name: String, age: Option[Int] }

fn main(out: Stdout): Result[Unit] {
  let people = [Person { name: \"Ann \\\"A\\\"\", age: Some(30) }, Person { name: \"Bo\", age: None }]
  let mut scores = {}
  scores = scores.set(\"z\", [1, 2])
  scores = scores.set(\"a\", [])
  out.println(json.encode(people))
  out.println(json.encode(scores))
  Ok(unit)
}
";
        assert_eq!(
            output(source),
            "[{\"name\":\"Ann \\\"A\\\"\",\"age\":30},{\"name\":\"Bo\",\"age\":null}]\n{\"z\":[1,2],\"a\":[]}\n"
        );
    }

    /// On a stack that is too small for `eval::MAX_DEPTH` levels, the
    /// program stops before the stack ends.
    #[test]
    fn nesting_stops_before_a_small_stack_ends() {
        const SMALL_STACK_BYTES: usize = 16 * 1024 * 1024;
        let worker = std::thread::Builder::new()
            .stack_size(SMALL_STACK_BYTES)
            .spawn(|| {
                let source = Source::new(
                    "forever.muga".to_string(),
                    "\
fn forever(n: Int): Int {
  forever(n + 1) + 1
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${forever(0)}\")
  Ok(unit)
}
"
                    .to_string(),
                );
                let mut err = Vec::new();
                let mut streams = Streams {
                    out: &mut Vec::new(),
                    err: &mut err,
                    input: &mut io::empty(),
                    env: &no_variables,
                    out_is_terminal: false,
                    stack_bytes: SMALL_STACK_BYTES,
                };
                let status = run_source(&source, setup(&[]), &mut streams);
                (status, text(err))
            })
            .expect("the thread starts");
        let (status, err) = worker.join().expect("the stack was not used up");
        assert_eq!(status, STATUS_STOPPED);
        assert!(err.contains("the calls are nested too deeply"), "{err}");
    }

    #[test]
    fn a_grant_that_main_does_not_take_allows_nothing() {
        let main = ir::Main {
            function: 0,
            params: vec![ir::MainParam {
                name: "files".to_string(),
                cap: Cap::ReadFiles,
            }],
        };
        let mut given = setup(&["argument"]);
        given.grants.read.push("input".to_string());
        given.grants.write.push("output".to_string());
        given.grants.exec.push("git".to_string());
        given.grants.env.push("HOME".to_string());
        let kept = only_what_main_takes(given, &main);
        assert_eq!(kept.grants.read, ["input"]);
        assert!(kept.grants.write.is_empty());
        assert!(kept.grants.exec.is_empty());
        assert!(kept.grants.env.is_empty());
        assert!(kept.args.is_empty());
    }

    struct ClosedPipe;

    impl Write for ClosedPipe {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_closed_pipe_ends_the_program_quietly() {
        let source = Source::new(
            "tool.muga".to_string(),
            "fn main(out: Stdout): Result[Unit] {\n  while true {\n    out.println(\"line\")\n  }\n  Ok(unit)\n}\n"
                .to_string(),
        );
        let mut err = Vec::new();
        let mut streams = Streams {
            out: &mut ClosedPipe,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, setup(&[]), &mut streams);
        assert_eq!(status, STATUS_OUTPUT_CLOSED);
        assert_eq!(text(err), "");
    }

    /// What a test gives a program besides its text.
    #[derive(Default)]
    struct Given<'a> {
        /// The variables that `--env` names.
        granted: &'a [&'a str],
        /// The variables that are set, with their values.
        variables: &'a [(&'a str, &'a str)],
        /// Standard input.
        input: &'a [u8],
    }

    /// Runs a program from its text. Also returns the names of the
    /// environment variables that the run looked up.
    fn program_given(source: &str, given: &Given<'_>) -> (Run, Vec<String>) {
        let source = Source::new("tool.muga".to_string(), source.to_string());
        let mut granted = setup(&[]);
        granted.grants.env = given.granted.iter().map(ToString::to_string).collect();
        let asked = RefCell::new(Vec::new());
        let variable = |name: &str| {
            asked.borrow_mut().push(name.to_string());
            let found = given.variables.iter().find(|(set, _)| *set == name);
            found.map(|(_, value)| OsString::from(value))
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut input = given.input;
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut input,
            env: &variable,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, granted, &mut streams);
        let run = Run {
            status,
            out: text(out),
            err: text(err),
        };
        (run, asked.into_inner())
    }

    /// The five operations of a `Json` (D-56): each gives the value as one
    /// kind, and `None` for every other kind.
    #[test]
    fn a_json_gives_its_value_as_one_kind_or_none() {
        let source = r#"fn string_of(value: Json): String {
  match value.as_string() {
    Some(text) => "Some(${text})",
    None => "None",
  }
}

fn int_of(value: Json): String {
  match value.as_int() {
    Some(number) => "Some(${number})",
    None => "None",
  }
}

fn bool_of(value: Json): String {
  match value.as_bool() {
    Some(truth) => "Some(${truth})",
    None => "None",
  }
}

fn list_of(value: Json): String {
  match value.as_list() {
    Some(items) => "Some(${items.len()} items)",
    None => "None",
  }
}

fn object_of(value: Json): String {
  match value.as_object() {
    Some(fields) => {
      let mut keys = "Some("
      for entry in fields {
        keys = "${keys}${entry.key},"
      }
      "${keys})"
    },
    None => "None",
  }
}

fn main(out: Stdout): Result[Unit] {
  let texts = [
    "\"a\"", "\"\"", "\"7\"", "\"true\"",
    "7", "0", "-0", "-12", "9223372036854775807",
    "9223372036854775808", "1.5", "80.0", "8e3",
    "true", "false", "null",
    "[1, [2]]", "[]",
    "{\"b\": 1, \"a\": 2}", "{}",
  ]
  for text in texts {
    let value = json.parse(text)?
    out.println("${text} | ${string_of(value)} ${int_of(value)} ${bool_of(value)} ${list_of(value)} ${object_of(value)}")
  }
  Ok(unit)
}
"#;
        let expected = r#""a" | Some(a) None None None None
"" | Some() None None None None
"7" | Some(7) None None None None
"true" | Some(true) None None None None
7 | None Some(7) None None None
0 | None Some(0) None None None
-0 | None Some(0) None None None
-12 | None Some(-12) None None None
9223372036854775807 | None Some(9223372036854775807) None None None
9223372036854775808 | None None None None None
1.5 | None None None None None
80.0 | None None None None None
8e3 | None None None None None
true | None None Some(true) None None
false | None None Some(false) None None
null | None None None None None
[1, [2]] | None None None Some(2 items) None
[] | None None None Some(0 items) None
{"b": 1, "a": 2} | None None None None Some(b,a,)
{} | None None None None Some()
"#;
        assert_eq!(output(source), expected);
    }

    /// What an operation gives is an ordinary map or list. An update of it
    /// gives a new value, and the `Json` it came from stays as it was.
    #[test]
    fn the_parts_of_a_json_are_ordinary_values() {
        let source = r#"fn keys(fields: Map[String, Json]): String {
  let mut all = ""
  for entry in fields {
    all = "${all}${entry.key}=${entry.value.as_int().or(-1)} "
  }
  all
}

fn main(out: Stdout): Result[Unit] {
  let value = json.parse("{\"b\": 1, \"a\": [10, 20]}")?
  let fields = value.as_object().or({})
  let more = fields.set("c", value).set("b", json.parse("5")?)
  out.println(keys(more))
  out.println(keys(fields))
  out.println(keys(value.as_object().or({})))
  let items = fields.get("a").or(value).as_list().or([])
  let longer = items.push(value)
  out.println("${items.len()} ${longer.len()} ${items[1].as_int().or(0)}")
  Ok(unit)
}
"#;
        assert_eq!(
            output(source),
            "b=5 a=-1 c=-1 \nb=1 a=-1 \nb=1 a=-1 \n2 3 20\n"
        );
    }

    /// A text that is not JSON is an `Err` that the program can handle. It
    /// names the place, and its kind is `InvalidData`.
    #[test]
    fn a_text_that_is_not_json_is_an_err() {
        let handled = output_of(
            r#"  let mut deep = ""
  for i in 0..101 {
    deep = "${deep}["
  }
  let texts = [deep, "{\"a\": 1, \"a\": 2}", "[1, 2,]", "", "{'a': 1}"]
  for text in texts {
    match json.parse(text).context("the settings") {
      Ok(value) => out.println("read ${value.as_int().or(0)}"),
      Err(e) => out.println(e.message()),
    }
  }"#,
        );
        assert_eq!(
            handled,
            "the settings: line 1, column 101: the text nests deeper than 100 lists and objects
the settings: line 1, column 10: the key `a` is in the object twice
the settings: line 1, column 7: a `,` is followed by another element, and not by `]`
the settings: line 1, column 1: expected a value, and the text ends here
the settings: line 1, column 2: a string is written between `\"`, and not between `'`
"
        );

        let run = program(
            r#"fn main(out: Stdout): Result[Unit] {
  let value = json.parse("[1, 2").context("`data.json` is not JSON")?
  out.println("${value.as_int().or(0)}")
  Ok(unit)
}
"#,
            &[],
        );
        assert_eq!(run.status, STATUS_FAILED);
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "error: `data.json` is not JSON
  caused by: line 1, column 6: expected `,` or `]` after an element of a list, and the text ends here
  kind: InvalidData
"
        );
    }

    #[test]
    fn a_match_runs_the_arm_that_fits() {
        let source = "\
enum Mode {
  Dev,
  Test,
  Prod,
}

fn name(mode: Mode): String {
  match mode {
    Dev => \"dev\",
    Prod => \"prod\",
    _ => \"other\",
  }
}

fn half(n: Int): Option[Int] {
  if n - n / 2 * 2 == 0 {
    Some(n / 2)
  } else {
    None
  }
}

fn parse(text: String): Result[Int] {
  text.to_int().or_err(\"`${text}` is not a number\")
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${name(Dev)} ${name(Test)} ${name(Prod)}\")
  for n in 3..7 {
    match half(n) {
      Some(h) => out.println(\"${n}/2 = ${h}\"),
      None => continue,
    }
  }
  let total = match parse(\"40\") {
    Ok(n) => n + 2,
    Err(_) => 0,
  }
  out.println(\"${total}\")
  match parse(\"x\") {
    Ok(n) => out.println(\"${n}\"),
    Err(e) => {
      let said = e.message()
      out.println(said)
    },
  }
  let mode = match parse(\"7\") {
    Ok(_) => Prod,
    Err(e) => return Err(e),
  }
  out.println(name(mode))
  let n = match parse(\"y\").context(\"reading y\") {
    Ok(n) => n,
    Err(e) => return Err(error(e.message())),
  }
  out.println(\"${n}\")
  Ok(unit)
}
";
        let run = program(source, &[]);
        assert_eq!(
            run.out,
            "dev other prod\n4/2 = 2\n6/2 = 3\n42\n`x` is not a number\nprod\n"
        );
        assert_eq!(run.err, "error: reading y: `y` is not a number\n");
        assert_eq!(run.status, STATUS_FAILED);
    }

    #[test]
    fn a_match_leaves_its_subject_as_it_was() {
        let out = output_of(
            "  let items = Some([1, 2])\n  let longer = match items {\n    Some(list) => list.push(3),\n    None => [],\n  }\n  let again = match items {\n    Some(list) => list.len(),\n    None => 0,\n  }\n  out.println(\"${longer.len()} ${again}\")",
        );
        assert_eq!(out, "3 2\n");
    }

    #[test]
    fn standard_input_is_read_whole_and_gives_the_same_text_each_time() {
        let source = "\
fn main(input: Stdin, out: Stdout): Result[Unit] {
  let text = input.read()?
  out.println(\"${text.lines().len()}\")
  out.println(input.read()?)
  Ok(unit)
}
";
        let read = |input: &[u8]| {
            let given = Given {
                input,
                ..Given::default()
            };
            program_given(source, &given).0
        };
        let run = read(b"a\nb\n");
        assert_eq!(run.err, "");
        assert_eq!(run.status, STATUS_OK);
        assert_eq!(run.out, "2\na\nb\n\n");

        let empty = read(b"");
        assert_eq!(empty.status, STATUS_OK);
        assert_eq!(empty.out, "0\n\n");

        let not_text = read(b"a\n\xff\n");
        assert_eq!(not_text.status, STATUS_FAILED);
        assert_eq!(not_text.out, "");
        assert_eq!(
            not_text.err,
            "error: cannot read standard input: it is not valid UTF-8\n  kind: InvalidData\n"
        );
    }

    /// One place that two streams lead to, as with `2>&1`.
    #[derive(Clone, Default)]
    struct Shared(Rc<RefCell<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    const BOTH_OUTPUTS: &str = "\
fn main(out: Stdout, err: Stderr): Result[Unit] {
  out.println(\"one\")
  err.println(\"two\")
  out.println(\"three\")
  Err(error(\"four\"))
}
";

    #[test]
    fn a_line_on_standard_error_follows_what_was_printed_before_it() {
        let source = Source::new("tool.muga".to_string(), BOTH_OUTPUTS.to_string());
        let shared = Shared::default();
        // Standard output is written in larger pieces, as it is when it
        // does not lead to a terminal.
        let mut out = io::BufWriter::new(shared.clone());
        let mut err = shared.clone();
        let mut streams = Streams {
            out: &mut out,
            err: &mut err,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, setup(&[]), &mut streams);
        assert_eq!(status, STATUS_FAILED);
        let written = text(shared.0.borrow().clone());
        assert_eq!(written, "one\ntwo\nthree\nerror: four\n");
    }

    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("the disk is full"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn standard_error_that_cannot_be_written_ends_the_program() {
        let source = Source::new("tool.muga".to_string(), BOTH_OUTPUTS.to_string());
        // The reader closed the pipe: the program ends quietly, as it does
        // for standard output.
        let mut out = Vec::new();
        let mut streams = Streams {
            out: &mut out,
            err: &mut ClosedPipe,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, setup(&[]), &mut streams);
        assert_eq!(status, STATUS_OUTPUT_CLOSED);
        assert_eq!(text(out), "one\n");

        // Another failure is a failure of the run.
        let mut out = Vec::new();
        let mut streams = Streams {
            out: &mut out,
            err: &mut Broken,
            input: &mut io::empty(),
            env: &no_variables,
            out_is_terminal: false,
            stack_bytes: TEST_STACK_BYTES,
        };
        let status = run_source(&source, setup(&[]), &mut streams);
        assert_eq!(status, STATUS_FAILED);
        assert_eq!(text(out), "one\n");
    }

    const SHOWS_VARIABLES: &str = "\
fn show(env: Env, name: String, out: Stdout): Unit {
  match env.get(name) {
    Ok(found) => out.println(\"${name}=${found.or(\"(not set)\")}\"),
    Err(e) => out.println(e.message()),
  }
}

fn main(env: Env, out: Stdout): Result[Unit] {
  show(env, \"GREETING\", out)
  show(env, \"EMPTY\", out)
  show(env, \"MISSING\", out)
  show(env, \"SECRET\", out)
  show(env, \"\", out)
  out.println(env.get(\"SECRET\")?.or(\"none\"))
  Ok(unit)
}
";

    /// A variable is read only when `--env` names it. A variable that is
    /// not granted is not even looked up, so nothing about it reaches the
    /// program: not its value, and not whether it is set (D-50).
    #[test]
    fn an_environment_variable_is_read_only_with_its_grant() {
        let given = Given {
            granted: &["GREETING", "EMPTY", "MISSING"],
            variables: &[
                ("GREETING", "hello"),
                ("EMPTY", ""),
                ("SECRET", "the secret"),
            ],
            ..Given::default()
        };
        let (run, asked) = program_given(SHOWS_VARIABLES, &given);
        assert_eq!(
            run.out,
            "\
GREETING=hello
EMPTY=
MISSING=(not set)
cannot read the environment variable `SECRET`: no `--env` grant names it; `--env SECRET` would allow it
cannot read an environment variable whose name is empty
"
        );
        assert_eq!(
            run.err,
            "\
error: cannot read the environment variable `SECRET`: no `--env` grant names it; `--env SECRET` would allow it
  kind: PermissionDenied
"
        );
        assert_eq!(run.status, STATUS_FAILED);
        assert_eq!(asked, ["GREETING", "EMPTY", "MISSING"]);

        // With the grant, the same program reads the variable.
        let given = Given {
            granted: &["GREETING", "EMPTY", "MISSING", "SECRET"],
            ..given
        };
        let (run, _) = program_given(SHOWS_VARIABLES, &given);
        assert_eq!(run.status, STATUS_OK);
        assert!(run.out.ends_with("SECRET=the secret\ncannot read an environment variable whose name is empty\nthe secret\n"), "{}", run.out);
    }

    #[test]
    fn the_environment_needs_a_grant_and_the_standard_streams_do_not() {
        let source = "\
fn main(env: Env, input: Stdin, err: Stderr, out: Stdout): Result[Unit] {
  err.println(env.get(\"HOME\")?.or(\"\"))
  out.println(input.read()?)
  Ok(unit)
}
";
        let given = Given {
            variables: &[("HOME", "/home/me")],
            input: b"typed",
            ..Given::default()
        };
        let (run, asked) = program_given(source, &given);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert_eq!(
            run.err,
            "\
error: main in tool.muga requires these capabilities:
  env: Env   --env <NAME>
run it again with a grant for each, after the file name
"
        );
        assert!(asked.is_empty());

        let given = Given {
            granted: &["HOME"],
            ..given
        };
        let (run, _) = program_given(source, &given);
        assert_eq!(run.status, STATUS_OK);
        assert_eq!(run.err, "/home/me\n");
        assert_eq!(run.out, "typed\n");
    }

    /// A program whose `main` does not take `Env` reads no variable, also
    /// when the command line has `--env` flags.
    #[test]
    fn a_function_without_the_capability_cannot_read_the_environment() {
        let source = "\
fn peek(): Result[String] {
  Ok(env.get(\"SECRET\")?.or(\"none\"))
}

fn main(out: Stdout): Result[Unit] {
  out.println(peek()?)
  Ok(unit)
}
";
        let given = Given {
            granted: &["SECRET"],
            variables: &[("SECRET", "the secret")],
            ..Given::default()
        };
        let (run, asked) = program_given(source, &given);
        assert_eq!(run.status, STATUS_NOT_STARTED);
        assert_eq!(run.out, "");
        assert!(run.err.contains("`env` is not declared"), "{}", run.err);
        assert!(asked.is_empty());
    }

    #[test]
    fn a_long_call_stack_is_shortened_in_the_middle() {
        let source = Source::new("tool.muga".to_string(), "fn f() {}\n".to_string());
        let entry = |index: usize| eval::StackEntry {
            function: format!("f{index}"),
            span: crate::source::Span::new(0, 2),
        };
        let bug = Bug {
            message: "it broke".to_string(),
            span: crate::source::Span::new(0, 2),
            stack: (0..20).map(entry).collect(),
        };
        let report = bug_report(&bug, &source, "program");
        assert!(report.contains("  f7 at tool.muga:1:1\n  ... 4 more calls ...\n  f12 at"));
        assert!(report.ends_with("  f19 at tool.muga:1:1\n"));
    }
}
