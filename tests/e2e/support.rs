//! What the end-to-end tests share: a scratch directory and a way to run
//! `muga` in it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A directory that is removed when the test ends.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    pub fn new() -> Scratch {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "muga-e2e-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let root = std::env::temp_dir().join(name);
        fs::create_dir_all(&root).expect("the scratch directory is created");
        // Symbolic links in the path to the temporary directory would make
        // paths that the tests compare differ.
        let root = fs::canonicalize(&root).expect("the scratch directory exists");
        Scratch { root }
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    /// Creates a directory and the directories above it.
    pub fn dir(&self, relative: &str) {
        fs::create_dir_all(self.path(relative)).expect("the directory is created");
    }

    /// Writes a file, and creates the directories above it.
    pub fn file(&self, relative: &str, content: &str) {
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the directory is created");
        }
        fs::write(path, content).expect("the file is written");
    }

    /// Copies a file into the directory, and creates the directories above
    /// the copy.
    pub fn copy(&self, from: &Path, relative: &str) {
        let content = fs::read(from).expect("the file to copy exists");
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the directory is created");
        }
        fs::write(path, content).expect("the copy is written");
    }

    /// Copies a directory with everything under it into the directory.
    pub fn copy_dir(&self, from: &Path, relative: &str) {
        self.dir(relative);
        for entry in fs::read_dir(from).expect("the directory to copy exists") {
            let entry = entry.expect("the directory to copy is listed");
            let name = entry.file_name();
            let name = name.to_str().expect("the name is UTF-8");
            let to = format!("{relative}/{name}");
            if entry.path().is_dir() {
                self.copy_dir(&entry.path(), &to);
            } else {
                self.copy(&entry.path(), &to);
            }
        }
    }

    /// The text of a file, or `None` when it does not exist.
    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.path(relative)).ok()
    }

    /// The files under a directory at any depth, as sorted paths that start
    /// with `relative`. A link is listed by its own name.
    pub fn files(&self, relative: &str) -> Vec<String> {
        let mut files = Vec::new();
        let mut directories = vec![relative.to_string()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(self.path(&directory)).expect("the directory exists") {
                let entry = entry.expect("the directory is listed");
                let name = entry.file_name();
                let name = name.to_str().expect("the name is UTF-8");
                let path = format!("{directory}/{name}");
                let is_dir = entry.file_type().is_ok_and(|file_type| file_type.is_dir());
                if is_dir {
                    directories.push(path);
                } else {
                    files.push(path);
                }
            }
        }
        files.sort();
        files
    }

    /// Runs `muga` with this directory as the working directory.
    pub fn muga(&self, args: &[&str]) -> Run {
        run(&mut muga(&self.root, args))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Nothing depends on the directory after the test.
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// What one run of a command produced.
pub struct Run {
    pub status: Option<i32>,
    pub out: String,
    pub err: String,
}

/// The command that runs `muga` with these arguments in a directory.
pub fn muga(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_muga"));
    command.args(args).current_dir(dir);
    command
}

/// Makes a file the standard input of a command. Without this, standard
/// input is empty.
pub fn stdin_from<'c>(command: &'c mut Command, path: &Path) -> &'c mut Command {
    let file = fs::File::open(path).expect("the file for standard input exists");
    command.stdin(file)
}

pub fn run(command: &mut Command) -> Run {
    let output: Output = command.output().expect("the command starts");
    Run {
        status: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// A file or a directory of the task suite in this repository.
pub fn task(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("redesign/tasks")
        .join(relative)
}

/// The program that the checks of a task run.
///
/// It is the reference solution of the task. When `MUGA_SOLUTIONS` names a
/// directory, it is the file `<task>.muga` in that directory instead: that
/// grades the programs of an evaluation with the same checks
/// (`redesign/evaluations/README.md`).
pub fn solution(task_name: &str) -> PathBuf {
    match std::env::var_os("MUGA_SOLUTIONS") {
        Some(dir) => {
            let path = Path::new(&dir).join(format!("{task_name}.muga"));
            // The checks run in other directories, so the path must not
            // depend on the working directory.
            fs::canonicalize(&path).expect("the solution to grade exists")
        }
        None => task(task_name).join("solution.muga"),
    }
}

/// Whether the checks run programs of an evaluation, and not the reference
/// solutions.
pub fn grades_an_evaluation() -> bool {
    std::env::var_os("MUGA_SOLUTIONS").is_some()
}

/// The text of a file of the task suite.
pub fn task_text(relative: &str) -> String {
    fs::read_to_string(task(relative)).expect("the file of the task suite exists")
}

/// A path as an argument of a command.
pub fn arg(path: &Path) -> &str {
    path.to_str().expect("the path is UTF-8")
}
