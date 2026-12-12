//! What the runtime gives a program (`redesign/SPEC.md`, section 10).
//!
//! A program reaches files, other programs, the environment, its input,
//! and its output only through this module, and every access to a file, a
//! program, or an environment variable is checked here against the grants
//! of `muga run`. The evaluator has no other way out, so this is where
//! promise 3 is kept.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

use crate::types::Cap;
use crate::value::{ErrorKind, ErrorValue};

/// The grants of one `muga run`, as they are written on the command line
/// (section 10.3).
#[derive(Default)]
pub struct Grants {
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub exec: Vec<String>,
    /// The names of the environment variables.
    pub env: Vec<String>,
}

impl Grants {
    /// Whether the command line grants a capability.
    pub fn include(&self, cap: Cap) -> bool {
        match cap {
            Cap::Args | Cap::Stdout | Cap::Stderr | Cap::Stdin => true,
            Cap::ReadFiles => !self.read.is_empty(),
            Cap::WriteFiles => !self.write.is_empty(),
            Cap::Command => !self.exec.is_empty(),
            Cap::Env => !self.env.is_empty(),
        }
    }
}

/// What one run starts with.
pub struct Setup {
    /// The arguments after `--`.
    pub args: Vec<String>,
    pub grants: Grants,
    /// The working directory, which relative paths start from.
    pub cwd: PathBuf,
}

/// What the process around a run gives it.
pub struct Io<'a> {
    pub out: &'a mut dyn Write,
    /// Whether each line of standard output is written at once, which a
    /// person at a terminal expects. Otherwise the output is written in
    /// larger pieces.
    pub flush_each_line: bool,
    pub err: &'a mut dyn Write,
    pub input: &'a mut dyn Read,
    /// The value of an environment variable of the process, by its name.
    pub env: &'a dyn Fn(&str) -> Option<OsString>,
}

#[cfg(test)]
impl<'a> Io<'a> {
    /// Standard output alone, for a test: standard input is empty, no
    /// environment variable is set, and standard error leads nowhere.
    pub fn with_out(out: &'a mut dyn Write, flush_each_line: bool) -> Io<'a> {
        Io {
            out,
            flush_each_line,
            err: Box::leak(Box::new(io::sink())),
            input: Box::leak(Box::new(io::empty())),
            env: &no_variables,
        }
    }
}

/// An environment without variables, for a test.
#[cfg(test)]
pub fn no_variables(_: &str) -> Option<OsString> {
    None
}

/// Why a write to standard output or standard error did not happen.
pub enum OutputError {
    /// The reader closed the pipe, as in `tool | head`.
    Closed,
    /// What could not be written, and why.
    Failed(String),
}

/// A granted path, in the two forms that an access is checked against
/// (D-38).
#[derive(Clone)]
struct Grant {
    /// With `.` and `..` resolved.
    lexical: PathBuf,
    /// With symbolic links resolved as well.
    resolved: PathBuf,
}

impl Grant {
    fn new(cwd: &Path, path: &str) -> Grant {
        let full = cwd.join(path);
        let lexical = normalize(&full);
        // A granted path that cannot be resolved has nothing under it that
        // can be opened, so the form as written stands in for it.
        let resolved = resolve(&full).unwrap_or_else(|_| lexical.clone());
        Grant { lexical, resolved }
    }
}

impl Grant {
    /// Whether the path as written, with `.` and `..` resolved, is under
    /// this path.
    fn covers_as_written(&self, lexical: &Path) -> bool {
        lexical.starts_with(&self.lexical) || lexical.starts_with(&self.resolved)
    }

    /// Whether the path with its symbolic links resolved is under this
    /// path.
    fn covers_resolved(&self, resolved: &Path) -> bool {
        resolved.starts_with(&self.resolved)
    }
}

/// A limit that `only(path)` put on a file capability (section 10.1). An
/// access through the capability must lie under the path, in the same two
/// forms as it must lie under a grant.
#[derive(Clone)]
pub struct Scope {
    /// `None` for the empty path, which names no file and covers nothing.
    within: Option<Grant>,
    /// The path as the program gave it.
    shown: String,
}

/// Whether the last link of a path is followed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    /// The path stands for the file that it leads to.
    Followed,
    /// The path stands for the entry itself, which may be a link.
    Kept,
}

pub struct Host<'a> {
    /// The arguments after `--`.
    pub args: Vec<String>,
    io: Io<'a>,
    /// Standard input, once it is read.
    input: Option<Result<Rc<String>, ErrorValue>>,
    cwd: PathBuf,
    read: Vec<Grant>,
    write: Vec<Grant>,
    exec: Vec<String>,
    env: Vec<String>,
}

impl<'a> Host<'a> {
    pub fn new(setup: Setup, io: Io<'a>) -> Host<'a> {
        let grants = |paths: &[String]| -> Vec<Grant> {
            paths
                .iter()
                .map(|path| Grant::new(&setup.cwd, path))
                .collect()
        };
        Host {
            read: grants(&setup.grants.read),
            write: grants(&setup.grants.write),
            exec: setup.grants.exec,
            env: setup.grants.env,
            args: setup.args,
            io,
            input: None,
            cwd: setup.cwd,
        }
    }

    // ----- Stdout and Stderr -----

    /// Writes a line to standard output.
    pub fn println(&mut self, text: &str) -> Result<(), OutputError> {
        let out = &mut self.io.out;
        let mut written = out
            .write_all(text.as_bytes())
            .and_then(|()| out.write_all(b"\n"));
        if self.io.flush_each_line {
            written = written.and_then(|()| out.flush());
        }
        written.map_err(|error| output_error("standard output", &error))
    }

    /// Writes a line to standard error, at once. What the program printed
    /// before it is written out first, so that the two streams keep the
    /// order of the program where they lead to one place.
    pub fn eprintln(&mut self, text: &str) -> Result<(), OutputError> {
        self.finish()?;
        let mut line = String::with_capacity(text.len() + 1);
        line.push_str(text);
        line.push('\n');
        let err = &mut self.io.err;
        err.write_all(line.as_bytes())
            .and_then(|()| err.flush())
            .map_err(|error| output_error("standard error", &error))
    }

    /// Writes out what is still buffered.
    pub fn finish(&mut self) -> Result<(), OutputError> {
        self.io
            .out
            .flush()
            .map_err(|error| output_error("standard output", &error))
    }

    // ----- Stdin -----

    /// All of standard input as text. It is read once, and every call gives
    /// the same text.
    pub fn read_input(&mut self) -> Result<Rc<String>, ErrorValue> {
        let text = match self.input.take() {
            Some(text) => text,
            None => {
                let mut bytes = Vec::new();
                match self.io.input.read_to_end(&mut bytes) {
                    Ok(_) => String::from_utf8(bytes).map(Rc::new).map_err(|_| {
                        ErrorValue::of(
                            ErrorKind::InvalidData,
                            "cannot read standard input: it is not valid UTF-8",
                        )
                    }),
                    Err(error) => Err(ErrorValue::of(
                        ErrorKind::Other,
                        format!("cannot read standard input: {error}"),
                    )),
                }
            }
        };
        self.input = Some(text.clone());
        text
    }

    // ----- Env -----

    /// The value of an environment variable, or `None` when it is not set.
    /// A variable that no `--env` grant names is refused, and its value is
    /// not looked up (D-50).
    pub fn env(&self, name: &str) -> Result<Option<String>, ErrorValue> {
        if name.is_empty() {
            return Err(ErrorValue::new(
                "cannot read an environment variable whose name is empty",
            ));
        }
        if !self.env.iter().any(|granted| granted == name) {
            return Err(denied(format!(
                "cannot read the environment variable `{name}`: no `--env` grant names it; `--env {name}` would allow it"
            )));
        }
        match (self.io.env)(name) {
            None => Ok(None),
            Some(value) => value.into_string().map(Some).map_err(|_| {
                ErrorValue::of(
                    ErrorKind::InvalidData,
                    format!("cannot read the environment variable `{name}`: its value is not valid UTF-8"),
                )
            }),
        }
    }

    // ----- ReadFiles and WriteFiles -----

    /// The limit of one `only(path)`. The path is resolved now, so the
    /// limit stays where it is when a link changes later.
    pub fn scope(&self, path: &str) -> Scope {
        Scope {
            within: (!path.is_empty()).then(|| Grant::new(&self.cwd, path)),
            shown: path.to_string(),
        }
    }

    /// The whole file as text.
    pub fn read(&self, limits: &[Scope], path: &str) -> Result<String, ErrorValue> {
        let file = self.locate(&self.read, limits, "--read", "read", path, Last::Followed)?;
        let bytes = fs::read(&file).map_err(|error| io_error("read", path, &error))?;
        String::from_utf8(bytes).map_err(|_| {
            ErrorValue::of(
                ErrorKind::InvalidData,
                format!("cannot read `{path}`: it is not valid UTF-8"),
            )
        })
    }

    /// Every regular file under a directory, in ascending path order. Each
    /// path starts with `dir` as it was given.
    pub fn walk(&self, limits: &[Scope], dir: &str) -> Result<Vec<String>, ErrorValue> {
        let root = self.locate(&self.read, limits, "--read", "list", dir, Last::Followed)?;
        let metadata = fs::metadata(&root).map_err(|error| io_error("list", dir, &error))?;
        if !metadata.is_dir() {
            return Err(ErrorValue::of(
                ErrorKind::Other,
                format!("cannot list `{dir}`: it is not a directory"),
            ));
        }
        let mut files = Vec::new();
        let mut directories = vec![(root, dir.to_string())];
        while let Some((directory, shown)) = directories.pop() {
            let failed = |error: io::Error| io_error("list", &shown, &error);
            for entry in fs::read_dir(&directory).map_err(failed)? {
                let entry = entry.map_err(failed)?;
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
                    return Err(ErrorValue::of(
                        ErrorKind::InvalidData,
                        format!("cannot list `{shown}`: a name in it is not valid UTF-8"),
                    ));
                };
                let path = if shown.is_empty() || shown.ends_with('/') {
                    format!("{shown}{name}")
                } else {
                    format!("{shown}/{name}")
                };
                let file_type = entry.file_type().map_err(failed)?;
                if file_type.is_dir() {
                    directories.push((entry.path(), path));
                } else if file_type.is_file() {
                    files.push(path);
                } else if file_type.is_symlink()
                    && fs::metadata(entry.path()).is_ok_and(|target| target.is_file())
                {
                    // A link to a file is listed under its own name. A link
                    // to a directory is not followed, so the walk stays
                    // inside `dir`.
                    files.push(path);
                }
            }
        }
        files.sort();
        Ok(files)
    }

    /// The size of a file in bytes.
    pub fn size(&self, limits: &[Scope], path: &str) -> Result<u64, ErrorValue> {
        let action = "read the size of";
        let file = self.locate(&self.read, limits, "--read", action, path, Last::Followed)?;
        let metadata = fs::metadata(&file).map_err(|error| io_error(action, path, &error))?;
        if metadata.is_dir() {
            return Err(ErrorValue::of(
                ErrorKind::Other,
                format!("cannot {action} `{path}`: it is a directory"),
            ));
        }
        Ok(metadata.len())
    }

    /// Creates the file, or replaces all of it.
    pub fn write(&self, limits: &[Scope], path: &str, text: &str) -> Result<(), ErrorValue> {
        let file = self.locate(
            &self.write,
            limits,
            "--write",
            "write",
            path,
            Last::Followed,
        )?;
        // `locate` resolves every link that leads to a file. A link that is
        // left leads to no file, and the write would create one at a place
        // that was never checked.
        if fs::symlink_metadata(&file).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err(denied(format!(
                "cannot write `{path}`: it is a symbolic link that leads to no file, so no `--write` grant can cover where it leads"
            )));
        }
        fs::write(&file, text).map_err(|error| io_error("write", path, &error))
    }

    /// Gives a file another name. Neither path is read, and the file that
    /// `to` names must not exist yet. A link is renamed itself, whatever it
    /// leads to.
    pub fn rename(&self, limits: &[Scope], from: &str, to: &str) -> Result<(), ErrorValue> {
        let grants = &self.write;
        let source = self.locate(grants, limits, "--write", "rename", from, Last::Kept)?;
        let target = self.locate(grants, limits, "--write", "rename", to, Last::Kept)?;
        let metadata =
            fs::symlink_metadata(&source).map_err(|error| io_error("rename", from, &error))?;
        if metadata.is_dir() {
            return Err(ErrorValue::of(
                ErrorKind::Other,
                format!("cannot rename `{from}`: it is a directory"),
            ));
        }
        match fs::symlink_metadata(&target) {
            Ok(_) => {
                return Err(ErrorValue::of(
                    ErrorKind::Other,
                    format!("cannot rename `{from}` to `{to}`: `{to}` exists already"),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error("rename", to, &error)),
        }
        fs::rename(&source, &target).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                // The file itself exists, so what is missing is the
                // directory of the new name.
                ErrorValue::of(
                    ErrorKind::NotFound,
                    format!(
                        "cannot rename `{from}` to `{to}`: the directory of `{to}` does not exist"
                    ),
                )
            } else {
                io_error("rename", from, &error)
            }
        })
    }

    /// Checks a path against the limits of the capability and against the
    /// grants of one kind. Returns the path to open, with its symbolic
    /// links resolved.
    ///
    /// The check runs twice (D-38): on the path as written, with `.` and
    /// `..` resolved, and on the path after symbolic links are resolved.
    /// Every limit must cover the path, and so must some grant: a limit
    /// narrows what the grants allow, and never adds to it.
    fn locate(
        &self,
        grants: &[Grant],
        limits: &[Scope],
        flag: &str,
        action: &str,
        path: &str,
        last: Last,
    ) -> Result<PathBuf, ErrorValue> {
        if path.is_empty() {
            return Err(ErrorValue::new(format!(
                "cannot {action} a file whose path is empty"
            )));
        }
        let full = self.cwd.join(path);
        let lexical = normalize(&full);
        for limit in limits {
            let covered = limit
                .within
                .as_ref()
                .is_some_and(|within| within.covers_as_written(&lexical));
            if !covered {
                return Err(denied(format!(
                    "cannot {action} `{path}`: it is outside `{}`, which `only` limits this capability to",
                    limit.shown
                )));
            }
        }
        if !grants.iter().any(|grant| grant.covers_as_written(&lexical)) {
            return Err(denied(format!(
                "cannot {action} `{path}`: no `{flag}` grant covers it; `{flag} {path}` would allow it"
            )));
        }
        let resolved = match last {
            Last::Followed => resolve(&full),
            Last::Kept => resolve_entry(&full),
        }
        .map_err(|error| io_error(action, path, &error))?;
        for limit in limits {
            let covered = limit
                .within
                .as_ref()
                .is_some_and(|within| within.covers_resolved(&resolved));
            if !covered {
                return Err(denied(format!(
                    "cannot {action} `{path}`: it leads through a symbolic link to a place outside `{}`, which `only` limits this capability to",
                    limit.shown
                )));
            }
        }
        // Each of the two checks asks for a granted path, and it need not be
        // the same one: a link inside one grant may lead into another.
        if grants.iter().any(|grant| grant.covers_resolved(&resolved)) {
            Ok(resolved)
        } else {
            Err(denied(format!(
                "cannot {action} `{path}`: it leads through a symbolic link to a place that no `{flag}` grant covers"
            )))
        }
    }

    // ----- Command -----

    /// Runs a program and returns its standard output.
    pub fn run(&self, program: &str, args: &[String]) -> Result<String, ErrorValue> {
        // The name must be the one that was granted, as the code writes it
        // (D-38).
        if !self.exec.iter().any(|granted| granted == program) {
            return Err(denied(format!(
                "cannot run `{program}`: no `--exec` grant names it; `--exec {program}` would allow it"
            )));
        }
        let output = Command::new(program)
            .args(args)
            .current_dir(&self.cwd)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| io_error("run", program, &error))?;
        if !output.status.success() {
            let mut message = match output.status.code() {
                Some(status) => format!("`{program}` exited with status {status}"),
                None => format!("`{program}` was stopped by a signal"),
            };
            let said = String::from_utf8_lossy(&output.stderr);
            if !said.trim().is_empty() {
                message.push_str(": ");
                message.push_str(said.trim());
            }
            return Err(ErrorValue::of(ErrorKind::Other, message));
        }
        String::from_utf8(output.stdout).map_err(|_| {
            ErrorValue::of(
                ErrorKind::InvalidData,
                format!("the output of `{program}` is not valid UTF-8"),
            )
        })
    }
}

fn output_error(stream: &str, error: &io::Error) -> OutputError {
    if error.kind() == io::ErrorKind::BrokenPipe {
        OutputError::Closed
    } else {
        OutputError::Failed(format!("cannot write to {stream}: {error}"))
    }
}

fn denied(message: String) -> ErrorValue {
    ErrorValue::of(ErrorKind::PermissionDenied, message)
}

fn io_error(action: &str, subject: &str, error: &io::Error) -> ErrorValue {
    let (kind, reason) = match error.kind() {
        io::ErrorKind::NotFound => (ErrorKind::NotFound, "it does not exist".to_string()),
        io::ErrorKind::PermissionDenied => (
            ErrorKind::PermissionDenied,
            "the operating system does not allow it".to_string(),
        ),
        io::ErrorKind::InvalidData => (ErrorKind::InvalidData, error.to_string()),
        _ => (ErrorKind::Other, error.to_string()),
    };
    ErrorValue::of(kind, format!("cannot {action} `{subject}`: {reason}"))
}

/// The path with `.` and `..` resolved, without looking at the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            // The parent of the root is the root.
            Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other.as_os_str()),
        }
    }
    normal
}

/// The path with its symbolic links resolved. The part that does not exist
/// is kept as written, after the part that does.
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let mut missing: Vec<&OsStr> = Vec::new();
    let mut existing = path;
    loop {
        match fs::canonicalize(existing) {
            Ok(mut resolved) => {
                resolved.extend(missing.iter().rev());
                return Ok(resolved);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // A path that ends in `..` has no name. Going up from a
                // directory that does not exist fails, as it does when the
                // operating system opens the path.
                let (Some(parent), Some(name)) = (existing.parent(), existing.file_name()) else {
                    return Err(error);
                };
                missing.push(name);
                existing = parent;
            }
            Err(error) => return Err(error),
        }
    }
}

/// The path of an entry of a directory: the links on the way to the
/// directory are resolved, and the entry keeps its name, so a link is the
/// link itself.
fn resolve_entry(path: &Path) -> io::Result<PathBuf> {
    // A path that ends in `..`, and the root, name no entry.
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it does not end in the name of a file",
        ));
    };
    Ok(resolve(parent)?.join(name))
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

    fn setup(cwd: &Path, grants: Grants) -> Setup {
        Setup {
            args: Vec::new(),
            grants,
            cwd: cwd.to_path_buf(),
        }
    }

    #[test]
    fn a_line_ends_with_a_line_break() {
        let mut out = Vec::new();
        let mut host = Host::new(
            setup(Path::new("/"), Grants::default()),
            Io::with_out(&mut out, false),
        );
        assert!(host.println("a").is_ok());
        assert!(host.println("").is_ok());
        assert!(host.finish().is_ok());
        assert_eq!(out, b"a\n\n");
    }

    #[test]
    fn a_closed_pipe_is_told_apart_from_other_failures() {
        let mut out = ClosedPipe;
        let mut host = Host::new(
            setup(Path::new("/"), Grants::default()),
            Io::with_out(&mut out, true),
        );
        assert!(matches!(host.println("a"), Err(OutputError::Closed)));
    }

    #[test]
    fn dots_are_resolved_without_the_file_system() {
        assert_eq!(normalize(Path::new("/a/./b/../c")), Path::new("/a/c"));
        assert_eq!(normalize(Path::new("/../a/")), Path::new("/a"));
    }

    #[test]
    fn files_commands_and_the_environment_need_a_grant() {
        let grants = Grants {
            read: vec!["input".to_string()],
            ..Grants::default()
        };
        assert!(grants.include(Cap::Args));
        assert!(grants.include(Cap::Stdout));
        assert!(grants.include(Cap::Stderr));
        assert!(grants.include(Cap::Stdin));
        assert!(grants.include(Cap::ReadFiles));
        assert!(!grants.include(Cap::WriteFiles));
        assert!(!grants.include(Cap::Command));
        assert!(!grants.include(Cap::Env));
        let grants = Grants {
            env: vec!["HOME".to_string()],
            ..Grants::default()
        };
        assert!(grants.include(Cap::Env));
        assert!(!grants.include(Cap::ReadFiles));
    }

    fn env_grant(names: &[&str]) -> Grants {
        Grants {
            env: names.iter().map(ToString::to_string).collect(),
            ..Grants::default()
        }
    }

    #[test]
    fn a_variable_is_looked_up_only_when_it_is_granted() {
        let asked = std::cell::RefCell::new(Vec::new());
        let variable = |name: &str| {
            asked.borrow_mut().push(name.to_string());
            (name != "UNSET").then(|| OsString::from(format!("value of {name}")))
        };
        let mut out = Vec::new();
        let io = Io {
            env: &variable,
            ..Io::with_out(&mut out, false)
        };
        let host = Host::new(setup(Path::new("/"), env_grant(&["HOME", "UNSET"])), io);
        assert_eq!(
            host.env("HOME").ok(),
            Some(Some("value of HOME".to_string()))
        );
        assert_eq!(host.env("UNSET").ok(), Some(None));
        let refused = host.env("SECRET").expect_err("the variable is refused");
        assert_eq!(refused.kind, ErrorKind::PermissionDenied);
        assert!(refused.message.contains("`--env SECRET` would allow it"));
        // A grant names one variable: not a prefix, and not another case.
        for name in ["HOM", "HOME2", "home", "", "HOME=x"] {
            assert!(host.env(name).is_err(), "{name}");
        }
        assert_eq!(*asked.borrow(), ["HOME", "UNSET"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_variable_that_is_not_text_is_a_failure() {
        use std::os::unix::ffi::OsStringExt;
        let variable = |_: &str| Some(OsString::from_vec(vec![b'a', 0xff]));
        let mut out = Vec::new();
        let io = Io {
            env: &variable,
            ..Io::with_out(&mut out, false)
        };
        let host = Host::new(setup(Path::new("/"), env_grant(&["HOME"])), io);
        let failure = host.env("HOME").expect_err("the value is not text");
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert!(failure.message.contains("`HOME`"));
    }

    #[test]
    fn standard_input_is_read_once() {
        let mut out = Vec::new();
        let mut input: &[u8] = b"one\ntwo\n";
        let io = Io {
            input: &mut input,
            ..Io::with_out(&mut out, false)
        };
        let mut host = Host::new(setup(Path::new("/"), Grants::default()), io);
        let first = host.read_input().ok().expect("the input is text");
        assert_eq!(*first, "one\ntwo\n");
        // The stream is at its end now, and the text is still there.
        let second = host.read_input().ok().expect("the input is text");
        assert!(Rc::ptr_eq(&first, &second));
    }
}

/// These tests build real directories with symbolic links, which needs a
/// Unix file system.
#[cfg(all(test, unix))]
mod file_tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn setup(cwd: &Path, grants: Grants) -> Setup {
        Setup {
            args: Vec::new(),
            grants,
            cwd: cwd.to_path_buf(),
        }
    }

    /// A directory that is removed when the test ends:
    ///
    /// ```text
    /// input/a.txt            "alpha\n"
    /// input/sub/b.txt        "beta"
    /// input/to-secret        -> ../secret.txt
    /// input/to-outside       -> ../outside
    /// input/nowhere          -> ../missing.txt
    /// input2/c.txt           "gamma\n"
    /// outside/d.txt          "delta\n"
    /// output/
    /// output/to-secret       -> ../secret.txt
    /// output/nowhere         -> ../created.txt
    /// secret.txt             "secret\n"
    /// ```
    struct Tree {
        root: PathBuf,
    }

    impl Tree {
        fn new() -> Tree {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let name = format!(
                "muga-host-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let root = std::env::temp_dir().join(name);
            let tree = Tree { root };
            let made = tree.build();
            assert!(made.is_ok(), "{made:?}");
            tree
        }

        fn build(&self) -> io::Result<()> {
            let root = &self.root;
            fs::create_dir_all(root.join("input/sub"))?;
            fs::create_dir_all(root.join("input2"))?;
            fs::create_dir_all(root.join("outside"))?;
            fs::create_dir_all(root.join("output"))?;
            fs::write(root.join("input/a.txt"), "alpha\n")?;
            fs::write(root.join("input/sub/b.txt"), "beta")?;
            fs::write(root.join("input2/c.txt"), "gamma\n")?;
            fs::write(root.join("outside/d.txt"), "delta\n")?;
            fs::write(root.join("secret.txt"), "secret\n")?;
            symlink("../secret.txt", root.join("input/to-secret"))?;
            symlink("../outside", root.join("input/to-outside"))?;
            symlink("../missing.txt", root.join("input/nowhere"))?;
            symlink("../secret.txt", root.join("output/to-secret"))?;
            symlink("../created.txt", root.join("output/nowhere"))
        }

        fn host<'a>(&self, out: &'a mut Vec<u8>, grants: Grants) -> Host<'a> {
            Host::new(setup(&self.root, grants), Io::with_out(out, false))
        }

        fn text(&self, path: &str) -> Option<String> {
            fs::read_to_string(self.root.join(path)).ok()
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            // Nothing depends on the directory after the test.
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn read_grant(paths: &[&str]) -> Grants {
        Grants {
            read: paths.iter().map(ToString::to_string).collect(),
            ..Grants::default()
        }
    }

    fn write_grant(paths: &[&str]) -> Grants {
        Grants {
            write: paths.iter().map(ToString::to_string).collect(),
            ..Grants::default()
        }
    }

    fn exec_grant(programs: &[&str]) -> Grants {
        Grants {
            exec: programs.iter().map(ToString::to_string).collect(),
            ..Grants::default()
        }
    }

    /// Checks that an access was refused, and that the message names the
    /// flag that would allow it (D-35).
    fn assert_denied<T>(result: Result<T, ErrorValue>, flag: &str) {
        match result {
            Ok(_) => panic!("the access was allowed"),
            Err(error) => {
                assert_eq!(error.kind, ErrorKind::PermissionDenied, "{}", error.message);
                assert!(error.message.contains(flag), "{}", error.message);
            }
        }
    }

    fn kind_of<T>(result: Result<T, ErrorValue>) -> Option<ErrorKind> {
        result.err().map(|error| error.kind)
    }

    #[test]
    fn a_file_under_a_granted_directory_is_read() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            host.read(&[], "input/a.txt").ok().as_deref(),
            Some("alpha\n")
        );
        assert_eq!(
            host.read(&[], "./input/sub/../a.txt").ok().as_deref(),
            Some("alpha\n")
        );
        let absolute = tree.root.join("input/sub/b.txt");
        let absolute = absolute.to_str().expect("the test path is UTF-8");
        assert_eq!(host.read(&[], absolute).ok().as_deref(), Some("beta"));
    }

    #[test]
    fn a_grant_means_the_same_with_and_without_a_final_slash() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input/"]));
        assert!(host.read(&[], "input/a.txt").is_ok());
        assert!(host.walk(&[], "input").is_ok());
    }

    #[test]
    fn a_grant_for_one_file_covers_that_file_only() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input/a.txt"]));
        assert!(host.read(&[], "input/a.txt").is_ok());
        assert_denied(host.read(&[], "input/sub/b.txt"), "--read");
    }

    #[test]
    fn a_path_outside_every_grant_is_refused() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read(&[], "secret.txt"), "--read secret.txt");
        assert_denied(host.read(&[], "/etc/hosts"), "--read");
        // A name that only starts like the granted one is another path.
        assert_denied(host.read(&[], "input2/c.txt"), "--read");
        assert_denied(host.walk(&[], "."), "--read");
        assert_denied(host.walk(&[], "outside"), "--read");
    }

    #[test]
    fn two_dots_do_not_leave_a_grant() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read(&[], "input/../secret.txt"), "--read");
        assert_denied(host.read(&[], "input/sub/../../secret.txt"), "--read");
        assert_denied(host.walk(&[], "input/.."), "--read");
    }

    #[test]
    fn a_symbolic_link_does_not_leave_a_grant() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read(&[], "input/to-secret"), "--read");
        assert_denied(host.read(&[], "input/to-outside/d.txt"), "--read");
        assert_denied(host.walk(&[], "input/to-outside"), "--read");
    }

    /// The path as written and the path it leads to must each lie under a
    /// granted path, and that may be two grants.
    #[test]
    fn a_link_from_one_grant_into_another_is_followed() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input", "outside"]));
        assert_eq!(
            host.read(&[], "input/to-outside/d.txt").ok().as_deref(),
            Some("delta\n")
        );
        assert_denied(host.read(&[], "input/to-secret"), "--read");
    }

    #[test]
    fn an_empty_path_names_no_file() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["."]));
        let error = host.read(&[], "").expect_err("an empty path is refused");
        assert_eq!(error.message, "cannot read a file whose path is empty");
    }

    #[test]
    fn a_link_into_a_grant_from_outside_is_refused_as_written() {
        let tree = Tree::new();
        let mut out = Vec::new();
        // `input/to-outside` is not under `outside` as it is written, even
        // though it leads there.
        let host = tree.host(&mut out, read_grant(&["outside"]));
        assert!(host.read(&[], "outside/d.txt").is_ok());
        assert_denied(host.read(&[], "input/to-outside/d.txt"), "--read");
    }

    #[test]
    fn a_missing_file_under_a_grant_is_not_found() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            kind_of(host.read(&[], "input/none.txt")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(
            kind_of(host.read(&[], "input/none/../a.txt")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(
            kind_of(host.read(&[], "input/nowhere")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(
            kind_of(host.walk(&[], "input/none")),
            Some(ErrorKind::NotFound)
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_is_invalid_data() {
        let tree = Tree::new();
        assert!(fs::write(tree.root.join("input/bytes.bin"), [0xff, 0xfe]).is_ok());
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            kind_of(host.read(&[], "input/bytes.bin")),
            Some(ErrorKind::InvalidData)
        );
    }

    #[test]
    fn a_write_grant_does_not_allow_reading() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["input"]));
        assert_denied(host.read(&[], "input/a.txt"), "--read");
        assert_denied(host.walk(&[], "input"), "--read");
    }

    #[test]
    fn walk_lists_regular_files_in_path_order_and_stays_inside() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        // `to-secret` is a link to a file, so it is listed. `to-outside` is
        // a link to a directory, so the walk does not go through it.
        // `nowhere` leads to no file.
        let expected = ["input/a.txt", "input/sub/b.txt", "input/to-secret"];
        assert_eq!(
            host.walk(&[], "input").ok(),
            Some(expected.map(str::to_string).to_vec())
        );
        assert_eq!(
            host.walk(&[], "input/").ok(),
            Some(expected.map(str::to_string).to_vec())
        );
        let sub = host.walk(&[], "./input/sub").ok();
        assert_eq!(sub, Some(vec!["./input/sub/b.txt".to_string()]));
        // Reading what the walk listed is still checked.
        assert_denied(host.read(&[], "input/to-secret"), "--read");
    }

    #[test]
    fn walk_needs_a_directory() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            kind_of(host.walk(&[], "input/a.txt")),
            Some(ErrorKind::Other)
        );
    }

    #[test]
    fn a_file_under_a_write_grant_is_created_and_replaced() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert!(host.write(&[], "output/new.txt", "one").is_ok());
        assert_eq!(tree.text("output/new.txt").as_deref(), Some("one"));
        assert!(host.write(&[], "output/new.txt", "two").is_ok());
        assert_eq!(tree.text("output/new.txt").as_deref(), Some("two"));
        let missing_parent = host.write(&[], "output/none/new.txt", "x");
        assert_eq!(kind_of(missing_parent), Some(ErrorKind::NotFound));
    }

    #[test]
    fn a_write_outside_every_grant_is_refused() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert_denied(
            host.write(&[], "secret.txt", "changed"),
            "--write secret.txt",
        );
        assert_denied(
            host.write(&[], "output/../secret.txt", "changed"),
            "--write",
        );
        assert_denied(host.write(&[], "output/to-secret", "changed"), "--write");
        assert_eq!(tree.text("secret.txt").as_deref(), Some("secret\n"));
        assert_denied(host.write(&[], "new.txt", "x"), "--write");
        assert_eq!(tree.text("new.txt"), None);
    }

    #[test]
    fn a_write_does_not_create_a_file_through_a_link() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert_denied(host.write(&[], "output/nowhere", "x"), "--write");
        assert_eq!(tree.text("created.txt"), None);
    }

    #[test]
    fn a_read_grant_does_not_allow_writing() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.write(&[], "input/a.txt", "changed"), "--write");
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
    }

    fn both_grants(paths: &[&str]) -> Grants {
        Grants {
            read: paths.iter().map(ToString::to_string).collect(),
            write: paths.iter().map(ToString::to_string).collect(),
            ..Grants::default()
        }
    }

    /// Checks that a limit of `only` refused an access, and that the
    /// message names the path of the limit.
    fn assert_limited<T>(result: Result<T, ErrorValue>, shown: &str) {
        match result {
            Ok(_) => panic!("the access was allowed"),
            Err(error) => {
                assert_eq!(error.kind, ErrorKind::PermissionDenied, "{}", error.message);
                let named = format!("outside `{shown}`, which `only` limits this capability to");
                assert!(error.message.contains(&named), "{}", error.message);
            }
        }
    }

    #[test]
    fn a_limit_narrows_what_the_grants_allow() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, both_grants(&["."]));
        let limits = [host.scope("input/sub")];
        assert_eq!(
            host.read(&limits, "input/sub/b.txt").ok().as_deref(),
            Some("beta")
        );
        assert_eq!(
            host.walk(&limits, "input/sub").ok(),
            Some(vec!["input/sub/b.txt".to_string()])
        );
        assert_eq!(host.size(&limits, "input/sub/b.txt").ok(), Some(4));
        // The grant covers all of these, and the limit does not.
        assert_limited(host.read(&limits, "input/a.txt"), "input/sub");
        assert_limited(host.read(&limits, "secret.txt"), "input/sub");
        assert_limited(host.read(&limits, "input/sub/../a.txt"), "input/sub");
        assert_limited(host.walk(&limits, "input"), "input/sub");
        assert_limited(host.walk(&limits, "."), "input/sub");
        assert_limited(host.size(&limits, "input/a.txt"), "input/sub");
        assert_limited(host.write(&limits, "output/new.txt", "x"), "input/sub");
        assert_limited(
            host.rename(&limits, "input/sub/b.txt", "input/b.txt"),
            "input/sub",
        );
        assert_limited(
            host.rename(&limits, "input/a.txt", "input/sub/a.txt"),
            "input/sub",
        );
        assert_eq!(tree.text("output/new.txt"), None);
        assert_eq!(tree.text("input/sub/b.txt").as_deref(), Some("beta"));
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
        // A name that only starts like the path of the limit is another
        // path.
        let limits = [host.scope("input")];
        assert_limited(host.read(&limits, "input2/c.txt"), "input");
    }

    #[test]
    fn a_limit_never_adds_to_the_grants() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        // A limit that is wider than the grant, and one beside it.
        for scope in [".", "/", "outside", ""] {
            let limits = [host.scope(scope)];
            let result = host.read(&limits, "outside/d.txt");
            assert_eq!(
                kind_of(result),
                Some(ErrorKind::PermissionDenied),
                "{scope}"
            );
            let result = host.read(&limits, "secret.txt");
            assert_eq!(
                kind_of(result),
                Some(ErrorKind::PermissionDenied),
                "{scope}"
            );
        }
        let wide = [host.scope(".")];
        assert_denied(host.read(&wide, "secret.txt"), "--read secret.txt");
        assert!(host.read(&wide, "input/a.txt").is_ok());
    }

    #[test]
    fn every_limit_must_cover_the_path() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["."]));
        // The order of the limits does not matter.
        for limits in [
            [host.scope("input"), host.scope("input/sub")],
            [host.scope("input/sub"), host.scope("input")],
        ] {
            assert!(host.read(&limits, "input/sub/b.txt").is_ok());
            assert_limited(host.read(&limits, "input/a.txt"), "input/sub");
        }
        // Two limits that share nothing leave nothing.
        let apart = [host.scope("input"), host.scope("outside")];
        assert_limited(host.read(&apart, "input/a.txt"), "outside");
        assert_limited(host.read(&apart, "outside/d.txt"), "input");
    }

    #[test]
    fn a_limit_on_the_empty_path_covers_nothing() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["."]));
        let limits = [host.scope("")];
        assert_limited(host.read(&limits, "input/a.txt"), "");
        assert_limited(host.walk(&limits, "."), "");
    }

    #[test]
    fn a_symbolic_link_does_not_leave_a_limit() {
        let tree = Tree::new();
        let mut out = Vec::new();
        // The grant covers where the links lead. The limit does not.
        let host = tree.host(&mut out, both_grants(&["."]));
        let limits = [host.scope("input")];
        for path in ["input/to-secret", "input/to-outside/d.txt"] {
            let error = host
                .read(&limits, path)
                .expect_err("the link leads out of the limit");
            assert_eq!(error.kind, ErrorKind::PermissionDenied);
            assert!(
                error.message.contains(
                    "it leads through a symbolic link to a place outside `input`, which `only` limits this capability to"
                ),
                "{}",
                error.message
            );
        }
        assert!(host.walk(&limits, "input/to-outside").is_err());
        assert!(host.size(&limits, "input/to-secret").is_err());
        let limits = [host.scope("output")];
        assert!(host.write(&limits, "output/to-secret", "changed").is_err());
        assert!(host.write(&limits, "output/nowhere", "x").is_err());
        assert_eq!(tree.text("secret.txt").as_deref(), Some("secret\n"));
        assert_eq!(tree.text("created.txt"), None);
        // Without the limit the same accesses are allowed.
        assert!(host.read(&[], "input/to-secret").is_ok());
    }

    /// A limit is the place that the path named when `only` ran.
    #[test]
    fn a_limit_on_a_link_covers_what_the_link_led_to() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["."]));
        let limits = [host.scope("input/to-outside")];
        assert_eq!(
            host.read(&limits, "input/to-outside/d.txt").ok().as_deref(),
            Some("delta\n")
        );
        assert_limited(host.read(&limits, "input/a.txt"), "input/to-outside");
    }

    #[test]
    fn the_size_of_a_file_is_counted_in_bytes() {
        let tree = Tree::new();
        assert!(fs::write(tree.root.join("input/bytes.bin"), [0xff, 0xfe, 0x00]).is_ok());
        assert!(fs::write(tree.root.join("input/wide.txt"), "é日").is_ok());
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(host.size(&[], "input/a.txt").ok(), Some(6));
        assert_eq!(host.size(&[], "input/bytes.bin").ok(), Some(3));
        assert_eq!(host.size(&[], "input/wide.txt").ok(), Some(5));
        assert_eq!(
            kind_of(host.size(&[], "input/none.txt")),
            Some(ErrorKind::NotFound)
        );
        let directory = host
            .size(&[], "input/sub")
            .expect_err("a directory has no size");
        assert_eq!(directory.kind, ErrorKind::Other);
        assert_eq!(
            directory.message,
            "cannot read the size of `input/sub`: it is a directory"
        );
    }

    #[test]
    fn the_size_of_a_file_outside_every_grant_is_not_told() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.size(&[], "secret.txt"), "--read secret.txt");
        assert_denied(host.size(&[], "input/../secret.txt"), "--read");
        // The size is the size of the file that a link leads to.
        assert_denied(host.size(&[], "input/to-secret"), "--read");
        let write_only = tree.host(&mut out, write_grant(&["input"]));
        assert_denied(write_only.size(&[], "input/a.txt"), "--read");
    }

    #[test]
    fn a_file_is_renamed_under_a_write_grant() {
        let tree = Tree::new();
        let mut out = Vec::new();
        // A rename needs no read grant.
        let host = tree.host(&mut out, write_grant(&["input", "output"]));
        assert!(host.rename(&[], "input/a.txt", "input/sub/c.txt").is_ok());
        assert_eq!(tree.text("input/a.txt"), None);
        assert_eq!(tree.text("input/sub/c.txt").as_deref(), Some("alpha\n"));
        // From one granted directory to another.
        assert!(host.rename(&[], "input/sub/c.txt", "output/c.txt").is_ok());
        assert_eq!(tree.text("output/c.txt").as_deref(), Some("alpha\n"));
    }

    #[test]
    fn a_rename_outside_every_write_grant_is_refused() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert!(host.write(&[], "output/mine.txt", "mine").is_ok());
        // Each of the two paths needs the grant.
        assert_denied(
            host.rename(&[], "secret.txt", "output/taken.txt"),
            "--write secret.txt",
        );
        assert_denied(
            host.rename(&[], "output/mine.txt", "moved.txt"),
            "--write moved.txt",
        );
        assert_denied(
            host.rename(&[], "output/mine.txt", "output/../moved.txt"),
            "--write",
        );
        assert_denied(
            host.rename(&[], "output/mine.txt", "input/a.txt"),
            "--write",
        );
        assert_eq!(tree.text("secret.txt").as_deref(), Some("secret\n"));
        assert_eq!(tree.text("output/taken.txt"), None);
        assert_eq!(tree.text("moved.txt"), None);
        assert_eq!(tree.text("output/mine.txt").as_deref(), Some("mine"));
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
        // A read grant does not allow a rename.
        let reader = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(reader.rename(&[], "input/a.txt", "input/b.txt"), "--write");
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
    }

    #[test]
    fn a_rename_does_not_replace_what_exists() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["input"]));
        let taken = host
            .rename(&[], "input/a.txt", "input/sub/b.txt")
            .expect_err("the new name is taken");
        assert_eq!(taken.kind, ErrorKind::Other);
        assert_eq!(
            taken.message,
            "cannot rename `input/a.txt` to `input/sub/b.txt`: `input/sub/b.txt` exists already"
        );
        // A directory and a link that leads nowhere also take a name.
        for to in ["input/sub", "input/nowhere", "input/a.txt"] {
            let result = host.rename(&[], "input/a.txt", to);
            assert_eq!(kind_of(result), Some(ErrorKind::Other), "{to}");
        }
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
        assert_eq!(tree.text("input/sub/b.txt").as_deref(), Some("beta"));
    }

    #[test]
    fn a_rename_needs_a_file_and_a_directory_for_the_new_name() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["input"]));
        assert_eq!(
            kind_of(host.rename(&[], "input/none.txt", "input/new.txt")),
            Some(ErrorKind::NotFound)
        );
        let directory = host
            .rename(&[], "input/sub", "input/sub2")
            .expect_err("a directory is not renamed");
        assert_eq!(
            directory.message,
            "cannot rename `input/sub`: it is a directory"
        );
        let missing = host
            .rename(&[], "input/a.txt", "input/none/a.txt")
            .expect_err("the directory of the new name does not exist");
        assert_eq!(missing.kind, ErrorKind::NotFound);
        assert_eq!(
            missing.message,
            "cannot rename `input/a.txt` to `input/none/a.txt`: the directory of `input/none/a.txt` does not exist"
        );
        assert!(host.rename(&[], "input/..", "input/x").is_err());
        assert!(host.rename(&[], "", "input/x").is_err());
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
        assert!(tree.root.join("input/sub/b.txt").is_file());
    }

    /// A rename acts on the entry of the directory. A link is moved itself,
    /// and the file that it leads to is not touched.
    #[test]
    fn a_rename_moves_a_link_and_not_what_it_leads_to() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert!(host.rename(&[], "output/to-secret", "output/moved").is_ok());
        assert_eq!(tree.text("secret.txt").as_deref(), Some("secret\n"));
        let moved = fs::symlink_metadata(tree.root.join("output/moved"));
        assert!(moved.is_ok_and(|metadata| metadata.file_type().is_symlink()));
        assert!(fs::symlink_metadata(tree.root.join("output/to-secret")).is_err());
    }

    #[test]
    fn a_rename_does_not_go_through_a_linked_directory() {
        let tree = Tree::new();
        assert!(symlink("../outside", tree.root.join("output/to-outside")).is_ok());
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert!(host.write(&[], "output/mine.txt", "mine").is_ok());
        // Into the directory that the link leads to, and out of it.
        assert_denied(
            host.rename(&[], "output/mine.txt", "output/to-outside/mine.txt"),
            "--write",
        );
        assert_denied(
            host.rename(&[], "output/to-outside/d.txt", "output/d.txt"),
            "--write",
        );
        assert_eq!(tree.text("outside/mine.txt"), None);
        assert_eq!(tree.text("outside/d.txt").as_deref(), Some("delta\n"));
        assert_eq!(tree.text("output/mine.txt").as_deref(), Some("mine"));
    }

    #[test]
    fn a_granted_program_runs_with_empty_input_in_the_working_directory() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, exec_grant(&["sh"]));
        let args = |script: &str| vec!["-c".to_string(), script.to_string()];
        assert_eq!(
            host.run("sh", &args("printf hello")).ok().as_deref(),
            Some("hello")
        );
        // Standard input is empty, so `cat` ends at once.
        assert_eq!(host.run("sh", &args("cat")).ok().as_deref(), Some(""));
        let listed = host.run("sh", &args("ls input2")).ok();
        assert_eq!(listed.as_deref(), Some("c.txt\n"));
    }

    #[test]
    fn a_program_that_fails_gives_its_status_and_what_it_said() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, exec_grant(&["sh"]));
        let args = vec!["-c".to_string(), "echo broken >&2; exit 3".to_string()];
        let error = host.run("sh", &args).expect_err("the program fails");
        assert_eq!(error.kind, ErrorKind::Other);
        assert_eq!(error.message, "`sh` exited with status 3: broken");
    }

    #[test]
    fn a_program_that_was_not_granted_does_not_run() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, exec_grant(&["git"]));
        let touch = vec!["created.txt".to_string()];
        assert_denied(host.run("touch", &touch), "--exec touch");
        assert_eq!(tree.text("created.txt"), None);
        // The name is matched as the code writes it.
        assert_denied(host.run("/usr/bin/git", &[]), "--exec");
        assert_denied(host.run("./git", &[]), "--exec");
        let none = tree.host(&mut out, Grants::default());
        assert_denied(none.run("git", &[]), "--exec git");
    }

    #[test]
    fn a_granted_program_that_does_not_exist_is_not_found() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, exec_grant(&["muga-no-such-program"]));
        let result = host.run("muga-no-such-program", &[]);
        assert_eq!(kind_of(result), Some(ErrorKind::NotFound));
    }
}
