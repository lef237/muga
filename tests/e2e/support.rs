//! What the end-to-end tests share: a scratch directory and a way to run
//! `muga` in it.

use std::fs;
use std::path::PathBuf;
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

    /// The text of a file, or `None` when it does not exist.
    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.path(relative)).ok()
    }

    /// Runs `muga` with this directory as the working directory.
    pub fn muga(&self, args: &[&str]) -> Run {
        run(Command::new(env!("CARGO_BIN_EXE_muga"))
            .args(args)
            .current_dir(&self.root))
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

pub fn run(command: &mut Command) -> Run {
    let output: Output = command.output().expect("the command starts");
    Run {
        status: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
