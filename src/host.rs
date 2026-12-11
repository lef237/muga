//! What the runtime gives a program (`redesign/SPEC.md`, section 10).
//!
//! A program reaches files, other programs, and its output only through
//! this module, and every access to a file or a program is checked here
//! against the grants of `muga run`. The evaluator has no other way out, so
//! this is where promise 3 is kept.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use crate::types::Cap;
use crate::value::{ErrorKind, ErrorValue};

/// The grants of one `muga run`, as they are written on the command line
/// (section 10.3).
#[derive(Default)]
pub struct Grants {
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub exec: Vec<String>,
}

impl Grants {
    /// Whether the command line grants a capability.
    pub fn include(&self, cap: Cap) -> bool {
        match cap {
            Cap::Args | Cap::Stdout => true,
            Cap::ReadFiles => !self.read.is_empty(),
            Cap::WriteFiles => !self.write.is_empty(),
            Cap::Command => !self.exec.is_empty(),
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

/// Why a write to standard output did not happen.
pub enum OutputError {
    /// The reader closed the pipe, as in `tool | head`.
    Closed,
    Failed(String),
}

/// A granted path, in the two forms that an access is checked against
/// (D-38).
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

pub struct Host<'a> {
    /// The arguments after `--`.
    pub args: Vec<String>,
    out: &'a mut dyn Write,
    /// Whether each line is written at once, which a person at a terminal
    /// expects. Otherwise the output is written in larger pieces.
    flush_each_line: bool,
    cwd: PathBuf,
    read: Vec<Grant>,
    write: Vec<Grant>,
    exec: Vec<String>,
}

impl<'a> Host<'a> {
    pub fn new(setup: Setup, out: &'a mut dyn Write, flush_each_line: bool) -> Host<'a> {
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
            args: setup.args,
            out,
            flush_each_line,
            cwd: setup.cwd,
        }
    }

    // ----- Stdout -----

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

    // ----- ReadFiles and WriteFiles -----

    /// The whole file as text.
    pub fn read(&self, path: &str) -> Result<String, ErrorValue> {
        let file = self.locate(&self.read, "--read", "read", path)?;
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
    pub fn walk(&self, dir: &str) -> Result<Vec<String>, ErrorValue> {
        let root = self.locate(&self.read, "--read", "list", dir)?;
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

    /// Creates the file, or replaces all of it.
    pub fn write(&self, path: &str, text: &str) -> Result<(), ErrorValue> {
        let file = self.locate(&self.write, "--write", "write", path)?;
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

    /// Checks a path against the grants of one kind. Returns the path to
    /// open, with its symbolic links resolved.
    ///
    /// The check runs twice (D-38): on the path as written, with `.` and
    /// `..` resolved, and on the path after symbolic links are resolved.
    fn locate(
        &self,
        grants: &[Grant],
        flag: &str,
        action: &str,
        path: &str,
    ) -> Result<PathBuf, ErrorValue> {
        if path.is_empty() {
            return Err(ErrorValue::new(format!(
                "cannot {action} a file whose path is empty"
            )));
        }
        let full = self.cwd.join(path);
        let lexical = normalize(&full);
        let covered = grants.iter().any(|grant| {
            lexical.starts_with(&grant.lexical) || lexical.starts_with(&grant.resolved)
        });
        if !covered {
            return Err(denied(format!(
                "cannot {action} `{path}`: no `{flag}` grant covers it; `{flag} {path}` would allow it"
            )));
        }
        let resolved = resolve(&full).map_err(|error| io_error(action, path, &error))?;
        // Each of the two checks asks for a granted path, and it need not be
        // the same one: a link inside one grant may lead into another.
        if grants
            .iter()
            .any(|grant| resolved.starts_with(&grant.resolved))
        {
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

fn output_error(error: io::Error) -> OutputError {
    if error.kind() == io::ErrorKind::BrokenPipe {
        OutputError::Closed
    } else {
        OutputError::Failed(error.to_string())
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
        let mut host = Host::new(setup(Path::new("/"), Grants::default()), &mut out, false);
        assert!(host.println("a").is_ok());
        assert!(host.println("").is_ok());
        assert!(host.finish().is_ok());
        assert_eq!(out, b"a\n\n");
    }

    #[test]
    fn a_closed_pipe_is_told_apart_from_other_failures() {
        let mut out = ClosedPipe;
        let mut host = Host::new(setup(Path::new("/"), Grants::default()), &mut out, true);
        assert!(matches!(host.println("a"), Err(OutputError::Closed)));
    }

    #[test]
    fn dots_are_resolved_without_the_file_system() {
        assert_eq!(normalize(Path::new("/a/./b/../c")), Path::new("/a/c"));
        assert_eq!(normalize(Path::new("/../a/")), Path::new("/a"));
    }

    #[test]
    fn only_file_and_command_capabilities_need_a_grant() {
        let grants = Grants {
            read: vec!["input".to_string()],
            ..Grants::default()
        };
        assert!(grants.include(Cap::Args));
        assert!(grants.include(Cap::Stdout));
        assert!(grants.include(Cap::ReadFiles));
        assert!(!grants.include(Cap::WriteFiles));
        assert!(!grants.include(Cap::Command));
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
            Host::new(setup(&self.root, grants), out, false)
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
        assert_eq!(host.read("input/a.txt").ok().as_deref(), Some("alpha\n"));
        assert_eq!(
            host.read("./input/sub/../a.txt").ok().as_deref(),
            Some("alpha\n")
        );
        let absolute = tree.root.join("input/sub/b.txt");
        let absolute = absolute.to_str().expect("the test path is UTF-8");
        assert_eq!(host.read(absolute).ok().as_deref(), Some("beta"));
    }

    #[test]
    fn a_grant_means_the_same_with_and_without_a_final_slash() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input/"]));
        assert!(host.read("input/a.txt").is_ok());
        assert!(host.walk("input").is_ok());
    }

    #[test]
    fn a_grant_for_one_file_covers_that_file_only() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input/a.txt"]));
        assert!(host.read("input/a.txt").is_ok());
        assert_denied(host.read("input/sub/b.txt"), "--read");
    }

    #[test]
    fn a_path_outside_every_grant_is_refused() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read("secret.txt"), "--read secret.txt");
        assert_denied(host.read("/etc/hosts"), "--read");
        // A name that only starts like the granted one is another path.
        assert_denied(host.read("input2/c.txt"), "--read");
        assert_denied(host.walk("."), "--read");
        assert_denied(host.walk("outside"), "--read");
    }

    #[test]
    fn two_dots_do_not_leave_a_grant() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read("input/../secret.txt"), "--read");
        assert_denied(host.read("input/sub/../../secret.txt"), "--read");
        assert_denied(host.walk("input/.."), "--read");
    }

    #[test]
    fn a_symbolic_link_does_not_leave_a_grant() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.read("input/to-secret"), "--read");
        assert_denied(host.read("input/to-outside/d.txt"), "--read");
        assert_denied(host.walk("input/to-outside"), "--read");
    }

    /// The path as written and the path it leads to must each lie under a
    /// granted path, and that may be two grants.
    #[test]
    fn a_link_from_one_grant_into_another_is_followed() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input", "outside"]));
        assert_eq!(
            host.read("input/to-outside/d.txt").ok().as_deref(),
            Some("delta\n")
        );
        assert_denied(host.read("input/to-secret"), "--read");
    }

    #[test]
    fn an_empty_path_names_no_file() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["."]));
        let error = host.read("").expect_err("an empty path is refused");
        assert_eq!(error.message, "cannot read a file whose path is empty");
    }

    #[test]
    fn a_link_into_a_grant_from_outside_is_refused_as_written() {
        let tree = Tree::new();
        let mut out = Vec::new();
        // `input/to-outside` is not under `outside` as it is written, even
        // though it leads there.
        let host = tree.host(&mut out, read_grant(&["outside"]));
        assert!(host.read("outside/d.txt").is_ok());
        assert_denied(host.read("input/to-outside/d.txt"), "--read");
    }

    #[test]
    fn a_missing_file_under_a_grant_is_not_found() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            kind_of(host.read("input/none.txt")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(
            kind_of(host.read("input/none/../a.txt")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(
            kind_of(host.read("input/nowhere")),
            Some(ErrorKind::NotFound)
        );
        assert_eq!(kind_of(host.walk("input/none")), Some(ErrorKind::NotFound));
    }

    #[test]
    fn a_file_that_is_not_utf8_is_invalid_data() {
        let tree = Tree::new();
        assert!(fs::write(tree.root.join("input/bytes.bin"), [0xff, 0xfe]).is_ok());
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(
            kind_of(host.read("input/bytes.bin")),
            Some(ErrorKind::InvalidData)
        );
    }

    #[test]
    fn a_write_grant_does_not_allow_reading() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["input"]));
        assert_denied(host.read("input/a.txt"), "--read");
        assert_denied(host.walk("input"), "--read");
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
            host.walk("input").ok(),
            Some(expected.map(str::to_string).to_vec())
        );
        assert_eq!(
            host.walk("input/").ok(),
            Some(expected.map(str::to_string).to_vec())
        );
        let sub = host.walk("./input/sub").ok();
        assert_eq!(sub, Some(vec!["./input/sub/b.txt".to_string()]));
        // Reading what the walk listed is still checked.
        assert_denied(host.read("input/to-secret"), "--read");
    }

    #[test]
    fn walk_needs_a_directory() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_eq!(kind_of(host.walk("input/a.txt")), Some(ErrorKind::Other));
    }

    #[test]
    fn a_file_under_a_write_grant_is_created_and_replaced() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert!(host.write("output/new.txt", "one").is_ok());
        assert_eq!(tree.text("output/new.txt").as_deref(), Some("one"));
        assert!(host.write("output/new.txt", "two").is_ok());
        assert_eq!(tree.text("output/new.txt").as_deref(), Some("two"));
        let missing_parent = host.write("output/none/new.txt", "x");
        assert_eq!(kind_of(missing_parent), Some(ErrorKind::NotFound));
    }

    #[test]
    fn a_write_outside_every_grant_is_refused() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert_denied(host.write("secret.txt", "changed"), "--write secret.txt");
        assert_denied(host.write("output/../secret.txt", "changed"), "--write");
        assert_denied(host.write("output/to-secret", "changed"), "--write");
        assert_eq!(tree.text("secret.txt").as_deref(), Some("secret\n"));
        assert_denied(host.write("new.txt", "x"), "--write");
        assert_eq!(tree.text("new.txt"), None);
    }

    #[test]
    fn a_write_does_not_create_a_file_through_a_link() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, write_grant(&["output"]));
        assert_denied(host.write("output/nowhere", "x"), "--write");
        assert_eq!(tree.text("created.txt"), None);
    }

    #[test]
    fn a_read_grant_does_not_allow_writing() {
        let tree = Tree::new();
        let mut out = Vec::new();
        let host = tree.host(&mut out, read_grant(&["input"]));
        assert_denied(host.write("input/a.txt", "changed"), "--write");
        assert_eq!(tree.text("input/a.txt").as_deref(), Some("alpha\n"));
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
