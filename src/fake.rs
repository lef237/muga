//! The fakes of a test (`redesign/SPEC.md`, section 11).
//!
//! A fake is a capability value that leads to a `World` in memory, and
//! never to the host. This module opens no file, starts no program, and
//! reads no variable and no stream of the process, so a test reaches
//! nothing outside the program whatever it does with a fake. The failures
//! have the kind and the message of the same failures in a run, so a
//! program that reports a failure prints in a test what it prints in a run.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::value::{ErrorKind, ErrorValue, Value};

/// The entries of a `Map[String, String]`, in the order of the map.
pub type Texts = Vec<(Rc<String>, Rc<String>)>;

/// What a fake capability holds: the fake that it leads to, and the limits
/// that `only` added, the first one first.
#[derive(Clone)]
pub struct Handle {
    id: usize,
    limits: Vec<Limit>,
}

/// A limit that `only(path)` put on a fake of files.
#[derive(Clone)]
struct Limit {
    /// The path from the root of the tree. `None` for the empty path,
    /// which names no file and covers nothing.
    within: Option<String>,
    /// The path as the program gave it.
    shown: String,
}

impl Handle {
    /// `only(path)`: the same fake with one more limit.
    pub fn only(&self, path: &str) -> Handle {
        let mut limits = self.limits.clone();
        limits.push(Limit {
            within: (!path.is_empty()).then(|| normal(path)),
            shown: path.to_string(),
        });
        Handle {
            id: self.id,
            limits,
        }
    }
}

enum State {
    /// The `List[String]` that `list()` gives.
    Args(Value),
    Stdin(Rc<String>),
    /// What was printed to a fake `Stdout` or `Stderr`.
    Printed(String),
    /// The text of each file, by its path from the root of the tree. A
    /// directory is there while a file is under it.
    Files(BTreeMap<String, Rc<String>>),
    /// What each command line prints.
    Command(Texts),
    Env(Texts),
}

/// The fakes of one test. Each test starts with an empty world.
#[derive(Default)]
pub struct World {
    fakes: Vec<State>,
}

/// What an operation gives. `None` says that the handle leads to a fake of
/// another kind, which is a defect of muga and never the fault of a test.
type Done<T> = Option<T>;

impl World {
    fn add(&mut self, state: State) -> Handle {
        self.fakes.push(state);
        Handle {
            id: self.fakes.len() - 1,
            limits: Vec::new(),
        }
    }

    pub fn args(&mut self, list: Value) -> Handle {
        self.add(State::Args(list))
    }

    pub fn stdin(&mut self, text: Rc<String>) -> Handle {
        self.add(State::Stdin(text))
    }

    /// A fake `Stdout` or `Stderr`.
    pub fn stream(&mut self) -> Handle {
        self.add(State::Printed(String::new()))
    }

    pub fn command(&mut self, answers: Texts) -> Handle {
        self.add(State::Command(answers))
    }

    pub fn env(&mut self, variables: Texts) -> Handle {
        self.add(State::Env(variables))
    }

    /// A tree of files. An `Err` is the message of a bug in the test: a
    /// path that names no file, or two entries that cannot both be there.
    pub fn files(&mut self, files: Texts) -> Result<Handle, String> {
        let mut tree: BTreeMap<String, Rc<String>> = BTreeMap::new();
        let mut written: Vec<(String, Rc<String>)> = Vec::new();
        for (path, text) in files {
            let file = normal(&path);
            if file.is_empty() {
                return Err(format!(
                    "`fake.read_files` got the path `{path}`, which names no file"
                ));
            }
            if let Some((_, first)) = written.iter().find(|(earlier, _)| *earlier == file) {
                return Err(format!(
                    "`fake.read_files` got one file twice, as `{first}` and as `{path}`"
                ));
            }
            tree.insert(file.clone(), text);
            written.push((file, path));
        }
        for (file, path) in &written {
            if let Some(above) = file_above(&tree, file) {
                return Err(format!(
                    "`fake.read_files` got `{above}` as a file, and as the directory of `{path}`"
                ));
            }
        }
        Ok(self.add(State::Files(tree)))
    }

    // ----- Args, Stdin, Stdout, Stderr, Env, Command -----

    pub fn list(&self, handle: &Handle) -> Done<Value> {
        match self.fakes.get(handle.id)? {
            State::Args(list) => Some(list.clone()),
            _ => None,
        }
    }

    pub fn input(&self, handle: &Handle) -> Done<Rc<String>> {
        match self.fakes.get(handle.id)? {
            State::Stdin(text) => Some(Rc::clone(text)),
            _ => None,
        }
    }

    pub fn println(&mut self, handle: &Handle, text: &str) -> Done<()> {
        match self.fakes.get_mut(handle.id)? {
            State::Printed(printed) => {
                printed.push_str(text);
                printed.push('\n');
                Some(())
            }
            _ => None,
        }
    }

    /// Everything that was printed to a fake `Stdout` or `Stderr`.
    pub fn printed(&self, handle: &Handle) -> Done<&str> {
        match self.fakes.get(handle.id)? {
            State::Printed(printed) => Some(printed),
            _ => None,
        }
    }

    /// The value of a variable. Every variable is granted, and one that the
    /// fake does not have is not set.
    pub fn get(&self, handle: &Handle, name: &str) -> Done<Result<Option<Rc<String>>, ErrorValue>> {
        let State::Env(variables) = self.fakes.get(handle.id)? else {
            return None;
        };
        if name.is_empty() {
            return Some(Err(ErrorValue::new(
                "cannot read an environment variable whose name is empty",
            )));
        }
        let value = variables.iter().find(|(key, _)| key.as_str() == name);
        Some(Ok(value.map(|(_, value)| Rc::clone(value))))
    }

    /// What the command line prints. Nothing is run. The key of an answer
    /// is the program and its arguments, joined by one space each.
    pub fn run(
        &self,
        handle: &Handle,
        program: &str,
        args: &[String],
    ) -> Done<Result<Rc<String>, ErrorValue>> {
        let State::Command(answers) = self.fakes.get(handle.id)? else {
            return None;
        };
        let mut line = program.to_string();
        for arg in args {
            line.push(' ');
            line.push_str(arg);
        }
        // A whole command line as the program would find its answer, and a
        // run would look for a program of that name and find none.
        if program.chars().any(char::is_whitespace) {
            return Some(Err(ErrorValue::of(
                ErrorKind::NotFound,
                format!(
                    "cannot run `{line}`: the name of the program holds a space; `run` takes the program alone, and its arguments as a list, as in `run(\"git\", [\"status\"])`"
                ),
            )));
        }
        if let Some((_, output)) = answers.iter().find(|(key, _)| **key == line) {
            return Some(Ok(Rc::clone(output)));
        }
        let known: Vec<String> = answers.iter().map(|(key, _)| format!("`{key}`")).collect();
        let known = if known.is_empty() {
            "it has no answers".to_string()
        } else {
            format!("it has an answer for {}", known.join(", "))
        };
        Some(Err(ErrorValue::of(
            ErrorKind::NotFound,
            format!("cannot run `{line}`: the fake `Command` has no answer for it; {known}"),
        )))
    }

    // ----- ReadFiles and WriteFiles -----

    fn tree(&self, handle: &Handle) -> Done<&BTreeMap<String, Rc<String>>> {
        match self.fakes.get(handle.id)? {
            State::Files(tree) => Some(tree),
            _ => None,
        }
    }

    fn tree_mut(&mut self, handle: &Handle) -> Done<&mut BTreeMap<String, Rc<String>>> {
        match self.fakes.get_mut(handle.id)? {
            State::Files(tree) => Some(tree),
            _ => None,
        }
    }

    pub fn read(&self, handle: &Handle, path: &str) -> Done<Result<Rc<String>, ErrorValue>> {
        let tree = self.tree(handle)?;
        Some(
            locate(handle, "read", path).and_then(|file| match tree.get(&file) {
                Some(text) => Ok(Rc::clone(text)),
                None if is_directory(tree, &file) => Err(cannot("read", path, "it is a directory")),
                None => Err(missing("read", path)),
            }),
        )
    }

    /// Every file under a directory, in ascending path order. Each path
    /// starts with `dir` as it was given.
    pub fn walk(&self, handle: &Handle, dir: &str) -> Done<Result<Vec<String>, ErrorValue>> {
        let tree = self.tree(handle)?;
        Some(locate(handle, "list", dir).and_then(|root| {
            if tree.contains_key(&root) {
                return Err(cannot("list", dir, "it is not a directory"));
            }
            if !is_directory(tree, &root) {
                return Err(missing("list", dir));
            }
            let mut files: Vec<String> = tree
                .keys()
                .filter_map(|file| {
                    let rest = if root.is_empty() {
                        file.as_str()
                    } else {
                        file.strip_prefix(root.as_str())?.strip_prefix('/')?
                    };
                    Some(if dir.ends_with('/') {
                        format!("{dir}{rest}")
                    } else {
                        format!("{dir}/{rest}")
                    })
                })
                .collect();
            files.sort();
            Ok(files)
        }))
    }

    /// The size of a file in bytes.
    pub fn size(&self, handle: &Handle, path: &str) -> Done<Result<i64, ErrorValue>> {
        let action = "read the size of";
        let tree = self.tree(handle)?;
        Some(
            locate(handle, action, path).and_then(|file| match tree.get(&file) {
                Some(text) => Ok(i64::try_from(text.len()).unwrap_or(i64::MAX)),
                None if is_directory(tree, &file) => Err(cannot(action, path, "it is a directory")),
                None => Err(missing(action, path)),
            }),
        )
    }

    /// Creates the file, or replaces all of it. The tree has no directories
    /// of its own, so the directory of the file need not be there.
    pub fn write(
        &mut self,
        handle: &Handle,
        path: &str,
        text: Rc<String>,
    ) -> Done<Result<(), ErrorValue>> {
        let located = locate(handle, "write", path);
        let tree = self.tree_mut(handle)?;
        Some(located.and_then(|file| {
            if is_directory(tree, &file) {
                return Err(cannot("write", path, "it is a directory"));
            }
            if let Some(above) = file_above(tree, &file) {
                let reason = format!("`{above}` is a file, and not a directory");
                return Err(cannot("write", path, &reason));
            }
            tree.insert(file, text);
            Ok(())
        }))
    }

    /// Gives a file another name. The file that `to` names must not exist
    /// yet.
    pub fn rename(
        &mut self,
        handle: &Handle,
        from: &str,
        to: &str,
    ) -> Done<Result<(), ErrorValue>> {
        let located = locate(handle, "rename", from)
            .and_then(|source| Ok((source, locate(handle, "rename", to)?)));
        let tree = self.tree_mut(handle)?;
        Some(located.and_then(|(source, target)| {
            if is_directory(tree, &source) {
                return Err(cannot("rename", from, "it is a directory"));
            }
            if !tree.contains_key(&source) {
                return Err(missing("rename", from));
            }
            let taken = |reason: &str| {
                ErrorValue::of(
                    ErrorKind::Other,
                    format!("cannot rename `{from}` to `{to}`: {reason}"),
                )
            };
            if tree.contains_key(&target) || is_directory(tree, &target) {
                return Err(taken(&format!("`{to}` exists already")));
            }
            if let Some(above) = file_above(tree, &target) {
                return Err(taken(&format!("`{above}` is a file, and not a directory")));
            }
            if let Some(text) = tree.remove(&source) {
                tree.insert(target, text);
            }
            Ok(())
        }))
    }
}

/// Checks a path as the host does, without the grants of a run: the path
/// is not empty, and every limit of `only` covers it. Returns the path from
/// the root of the tree.
fn locate(handle: &Handle, action: &str, path: &str) -> Result<String, ErrorValue> {
    if path.is_empty() {
        return Err(ErrorValue::new(format!(
            "cannot {action} a file whose path is empty"
        )));
    }
    let file = normal(path);
    for limit in &handle.limits {
        let covered = limit.within.as_ref().is_some_and(|within| {
            within.is_empty()
                || file
                    .strip_prefix(within.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        });
        if !covered {
            return Err(ErrorValue::of(
                ErrorKind::PermissionDenied,
                format!(
                    "cannot {action} `{path}`: it is outside `{}`, which `only` limits this capability to",
                    limit.shown
                ),
            ));
        }
    }
    Ok(file)
}

/// The path from the root of the tree, with `.` and `..` resolved. A path
/// is read from the root whether or not it starts with `/`, and the parent
/// of the root is the root.
fn normal(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    parts.join("/")
}

/// Whether a file is under the path. The root is always a directory.
fn is_directory(tree: &BTreeMap<String, Rc<String>>, path: &str) -> bool {
    path.is_empty()
        || tree.keys().any(|file| {
            file.strip_prefix(path)
                .is_some_and(|rest| rest.starts_with('/'))
        })
}

/// The file that stands where a directory of the path would be.
fn file_above<'p>(tree: &BTreeMap<String, Rc<String>>, path: &'p str) -> Option<&'p str> {
    path.match_indices('/')
        .map(|(end, _)| &path[..end])
        .find(|above| tree.contains_key(*above))
}

fn missing(action: &str, path: &str) -> ErrorValue {
    ErrorValue::of(
        ErrorKind::NotFound,
        format!("cannot {action} `{path}`: it does not exist"),
    )
}

fn cannot(action: &str, path: &str, reason: &str) -> ErrorValue {
    ErrorValue::of(
        ErrorKind::Other,
        format!("cannot {action} `{path}`: {reason}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(entries: &[(&str, &str)]) -> Texts {
        entries
            .iter()
            .map(|(key, value)| (Rc::new(key.to_string()), Rc::new(value.to_string())))
            .collect()
    }

    fn text(value: &str) -> Rc<String> {
        Rc::new(value.to_string())
    }

    /// A world with one tree of files.
    fn tree(files: &[(&str, &str)]) -> (World, Handle) {
        let mut world = World::default();
        let handle = world.files(texts(files)).expect("the files make a tree");
        (world, handle)
    }

    /// What an operation gave: the value, or the kind and the message of
    /// the failure.
    fn outcome<T>(done: Done<Result<T, ErrorValue>>) -> Result<T, (ErrorKind, String)> {
        match done {
            Some(Ok(value)) => Ok(value),
            Some(Err(error)) => Err((error.kind, error.message)),
            None => Err((ErrorKind::Other, "a fake of another kind".to_string())),
        }
    }

    fn failure<T>(kind: ErrorKind, message: &str) -> Result<T, (ErrorKind, String)> {
        Err((kind, message.to_string()))
    }

    #[test]
    fn a_path_is_read_from_one_root() {
        let (world, files) = tree(&[("notes/a.txt", "one"), ("./b.txt", "two")]);
        for path in [
            "notes/a.txt",
            "./notes/a.txt",
            "/notes/a.txt",
            "notes//a.txt",
            "notes/../notes/a.txt",
            "../../notes/a.txt",
        ] {
            assert_eq!(outcome(world.read(&files, path)), Ok(text("one")), "{path}");
        }
        assert_eq!(outcome(world.read(&files, "b.txt")), Ok(text("two")));
        assert_eq!(outcome(world.size(&files, "notes/a.txt")), Ok(3));
        // The failures, with their kinds and messages.
        assert_eq!(
            outcome(world.read(&files, "notes/gone.txt")),
            failure(
                ErrorKind::NotFound,
                "cannot read `notes/gone.txt`: it does not exist"
            )
        );
        assert_eq!(
            outcome(world.read(&files, "notes")),
            failure(ErrorKind::Other, "cannot read `notes`: it is a directory")
        );
        assert_eq!(
            outcome(world.read(&files, "")),
            failure(ErrorKind::Other, "cannot read a file whose path is empty")
        );
        assert_eq!(
            outcome(world.size(&files, "gone.txt")),
            failure(
                ErrorKind::NotFound,
                "cannot read the size of `gone.txt`: it does not exist"
            )
        );
        assert_eq!(
            outcome(world.size(&files, ".")),
            failure(
                ErrorKind::Other,
                "cannot read the size of `.`: it is a directory"
            )
        );
    }

    #[test]
    fn a_walk_lists_the_files_under_a_directory_in_order() {
        let (world, files) = tree(&[
            ("notes/b.txt", ""),
            ("notes/a.txt", ""),
            ("notes/sub/c.txt", ""),
            ("notes-old/x.txt", ""),
            ("top.txt", ""),
        ]);
        let paths = |paths: &[&str]| Ok(paths.iter().map(ToString::to_string).collect::<Vec<_>>());
        let under_notes = ["notes/a.txt", "notes/b.txt", "notes/sub/c.txt"];
        assert_eq!(outcome(world.walk(&files, "notes")), paths(&under_notes));
        // Each path starts with the directory as it was given.
        assert_eq!(outcome(world.walk(&files, "notes/")), paths(&under_notes));
        assert_eq!(
            outcome(world.walk(&files, "./notes/sub")),
            paths(&["./notes/sub/c.txt"])
        );
        assert_eq!(
            outcome(world.walk(&files, ".")),
            paths(&[
                "./notes-old/x.txt",
                "./notes/a.txt",
                "./notes/b.txt",
                "./notes/sub/c.txt",
                "./top.txt",
            ])
        );
        assert_eq!(
            outcome(world.walk(&files, "top.txt")),
            failure(
                ErrorKind::Other,
                "cannot list `top.txt`: it is not a directory"
            )
        );
        // A directory is there while a file is under it.
        assert_eq!(
            outcome(world.walk(&files, "gone")),
            failure(ErrorKind::NotFound, "cannot list `gone`: it does not exist")
        );
        // The root is always there.
        let (empty, nothing) = tree(&[]);
        assert_eq!(outcome(empty.walk(&nothing, ".")), paths(&[]));
    }

    #[test]
    fn a_write_and_a_rename_change_the_tree_that_a_read_sees() {
        let (mut world, files) = tree(&[("in/a.txt", "one")]);
        // The directory of a new file need not be there.
        assert_eq!(
            outcome(world.write(&files, "out/b.txt", text("two"))),
            Ok(())
        );
        assert_eq!(outcome(world.read(&files, "out/b.txt")), Ok(text("two")));
        assert_eq!(
            outcome(world.write(&files, "./out/b.txt", text("three"))),
            Ok(())
        );
        assert_eq!(outcome(world.read(&files, "out/b.txt")), Ok(text("three")));
        assert_eq!(
            outcome(world.write(&files, "in", text("x"))),
            failure(ErrorKind::Other, "cannot write `in`: it is a directory")
        );
        assert_eq!(
            outcome(world.write(&files, "in/a.txt/c", text("x"))),
            failure(
                ErrorKind::Other,
                "cannot write `in/a.txt/c`: `in/a.txt` is a file, and not a directory"
            )
        );

        assert_eq!(
            outcome(world.rename(&files, "in/a.txt", "in/c.txt")),
            Ok(())
        );
        assert_eq!(outcome(world.read(&files, "in/c.txt")), Ok(text("one")));
        assert_eq!(
            outcome(world.read(&files, "in/a.txt")),
            failure(
                ErrorKind::NotFound,
                "cannot read `in/a.txt`: it does not exist"
            )
        );
        assert_eq!(
            outcome(world.rename(&files, "in/a.txt", "in/d.txt")),
            failure(
                ErrorKind::NotFound,
                "cannot rename `in/a.txt`: it does not exist"
            )
        );
        assert_eq!(
            outcome(world.rename(&files, "in", "other")),
            failure(ErrorKind::Other, "cannot rename `in`: it is a directory")
        );
        for taken in ["out/b.txt", "out"] {
            assert_eq!(
                outcome(world.rename(&files, "in/c.txt", taken)),
                failure(
                    ErrorKind::Other,
                    &format!("cannot rename `in/c.txt` to `{taken}`: `{taken}` exists already")
                )
            );
        }
        assert_eq!(
            outcome(world.rename(&files, "in/c.txt", "out/b.txt/c")),
            failure(
                ErrorKind::Other,
                "cannot rename `in/c.txt` to `out/b.txt/c`: `out/b.txt` is a file, and not a directory"
            )
        );
        // Nothing that failed changed the tree.
        assert_eq!(
            outcome(world.walk(&files, ".")),
            Ok(vec!["./in/c.txt".to_string(), "./out/b.txt".to_string()])
        );
    }

    #[test]
    fn only_limits_a_fake_as_it_limits_a_capability_of_a_run() {
        let (mut world, files) = tree(&[
            ("photos/a.jpg", "a"),
            ("photos-old/b.jpg", "b"),
            ("notes/c.txt", "c"),
        ]);
        let photos = files.only("photos");
        fn outside<T>(action: &str, path: &str) -> Result<T, (ErrorKind, String)> {
            failure(
                ErrorKind::PermissionDenied,
                &format!(
                    "cannot {action} `{path}`: it is outside `photos`, which `only` limits this capability to"
                ),
            )
        }
        assert_eq!(outcome(world.read(&photos, "photos/a.jpg")), Ok(text("a")));
        assert_eq!(
            outcome(world.walk(&photos, "photos")),
            Ok(vec!["photos/a.jpg".to_string()])
        );
        for path in ["notes/c.txt", "photos/../notes/c.txt", "photos-old/b.jpg"] {
            assert_eq!(outcome(world.read(&photos, path)), outside("read", path));
            assert_eq!(
                outcome(world.size(&photos, path)),
                outside("read the size of", path)
            );
            assert_eq!(
                outcome(world.write(&photos, path, text("changed"))),
                outside("write", path)
            );
        }
        assert_eq!(outcome(world.walk(&photos, ".")), outside("list", "."));
        assert_eq!(
            outcome(world.rename(&photos, "photos/a.jpg", "notes/a.jpg")),
            outside("rename", "notes/a.jpg")
        );
        assert_eq!(
            outcome(world.rename(&photos, "notes/c.txt", "photos/c.txt")),
            outside("rename", "notes/c.txt")
        );
        // Narrowing again adds a limit, and takes none away.
        let wider = photos.only(".");
        assert_eq!(
            outcome(world.read(&wider, "notes/c.txt")),
            outside("read", "notes/c.txt")
        );
        assert_eq!(outcome(world.read(&wider, "photos/a.jpg")), Ok(text("a")));
        // The empty path covers nothing.
        let nothing = files.only("");
        assert_eq!(
            outcome(world.read(&nothing, "photos/a.jpg")),
            failure(
                ErrorKind::PermissionDenied,
                "cannot read `photos/a.jpg`: it is outside ``, which `only` limits this capability to"
            )
        );
        // The capability that was narrowed is as it was, and nothing that
        // was refused changed a file.
        assert_eq!(outcome(world.read(&files, "notes/c.txt")), Ok(text("c")));
        assert_eq!(
            outcome(world.read(&files, "photos-old/b.jpg")),
            Ok(text("b"))
        );
    }

    #[test]
    fn a_tree_takes_each_file_once() {
        let refused = |files: &[(&str, &str)]| World::default().files(texts(files)).err();
        for path in ["", ".", "/", "a/.."] {
            assert_eq!(
                refused(&[(path, "x")]),
                Some(format!(
                    "`fake.read_files` got the path `{path}`, which names no file"
                ))
            );
        }
        assert_eq!(
            refused(&[("a.txt", "1"), ("./a.txt", "2")]),
            Some("`fake.read_files` got one file twice, as `a.txt` and as `./a.txt`".to_string())
        );
        for files in [[("a", "1"), ("a/b", "2")], [("a/b", "2"), ("a", "1")]] {
            assert_eq!(
                refused(&files),
                Some(
                    "`fake.read_files` got `a` as a file, and as the directory of `a/b`"
                        .to_string()
                )
            );
        }
        assert_eq!(refused(&[("a", "1"), ("ab", "2"), ("b/a", "3")]), None);
    }

    #[test]
    fn a_fake_command_answers_by_command_line() {
        let mut world = World::default();
        let commands = world.command(texts(&[
            ("git log --format=%an", "Ada\n"),
            ("date", "today\n"),
        ]));
        let args = |args: &[&str]| args.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            outcome(world.run(&commands, "git", &args(&["log", "--format=%an"]))),
            Ok(text("Ada\n"))
        );
        assert_eq!(
            outcome(world.run(&commands, "date", &[])),
            Ok(text("today\n"))
        );
        assert_eq!(
            outcome(world.run(&commands, "git", &args(&["status"]))),
            failure(
                ErrorKind::NotFound,
                "cannot run `git status`: the fake `Command` has no answer for it; it has an answer for `git log --format=%an`, `date`"
            )
        );
        // The whole command line as the program finds no answer, as a run
        // finds no program of that name.
        assert_eq!(
            outcome(world.run(&commands, "git log --format=%an", &[])),
            failure(
                ErrorKind::NotFound,
                "cannot run `git log --format=%an`: the name of the program holds a space; `run` takes the program alone, and its arguments as a list, as in `run(\"git\", [\"status\"])`"
            )
        );
        assert_eq!(
            outcome(world.run(&commands, "git log", &args(&["--format=%an"]))),
            failure(
                ErrorKind::NotFound,
                "cannot run `git log --format=%an`: the name of the program holds a space; `run` takes the program alone, and its arguments as a list, as in `run(\"git\", [\"status\"])`"
            )
        );
        let silent = world.command(Vec::new());
        assert_eq!(
            outcome(world.run(&silent, "deploy", &args(&["--force", "all"]))),
            failure(
                ErrorKind::NotFound,
                "cannot run `deploy --force all`: the fake `Command` has no answer for it; it has no answers"
            )
        );
    }

    #[test]
    fn a_fake_env_has_the_variables_that_it_was_given() {
        let mut world = World::default();
        let env = world.env(texts(&[("HOME", "/home/ada"), ("EMPTY", "")]));
        assert_eq!(
            outcome(world.get(&env, "HOME")),
            Ok(Some(text("/home/ada")))
        );
        assert_eq!(outcome(world.get(&env, "EMPTY")), Ok(Some(text(""))));
        // Every variable is granted, and one that the fake does not have is
        // not set.
        assert_eq!(outcome(world.get(&env, "PATH")), Ok(None));
        assert_eq!(
            outcome(world.get(&env, "")),
            failure(
                ErrorKind::Other,
                "cannot read an environment variable whose name is empty"
            )
        );
    }

    #[test]
    fn a_handle_leads_to_one_fake_of_one_kind() {
        let (mut world, files) = tree(&[("a.txt", "one")]);
        let out = world.stream();
        let err = world.stream();
        assert_eq!(world.println(&out, "first"), Some(()));
        assert_eq!(world.println(&err, "warning"), Some(()));
        assert_eq!(world.println(&out, "second"), Some(()));
        assert_eq!(world.printed(&out), Some("first\nsecond\n"));
        assert_eq!(world.printed(&err), Some("warning\n"));
        let input = world.stdin(text("typed\n"));
        assert_eq!(world.input(&input), Some(text("typed\n")));

        // An operation of another kind gives nothing, and changes nothing.
        assert_eq!(world.println(&files, "x"), None);
        assert_eq!(world.printed(&files), None);
        assert_eq!(world.printed(&input), None);
        assert!(world.read(&out, "a.txt").is_none());
        assert!(world.walk(&out, ".").is_none());
        assert!(world.size(&out, "a.txt").is_none());
        assert!(world.write(&out, "a.txt", text("x")).is_none());
        assert!(world.rename(&out, "a.txt", "b.txt").is_none());
        assert!(world.get(&files, "HOME").is_none());
        assert!(world.run(&files, "git", &[]).is_none());
        assert!(world.input(&files).is_none());
        assert!(world.list(&files).is_none());
        assert_eq!(outcome(world.read(&files, "a.txt")), Ok(text("one")));
    }
}
