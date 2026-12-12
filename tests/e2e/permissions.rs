//! Promise 3: a program cannot touch what it was not granted
//! (`redesign/SPEC.md`, section 10).
//!
//! Each test gives a program a grant that does not cover what it tries, and
//! checks two things: the attempt is stopped, and the thing it reached for
//! is untouched.
//!
//! The tests of `only` give a grant that does cover the attempt, and check
//! that the limit of the narrowed capability stops it all the same.
//!
//! The tests of `muga test` come last. A test block holds fakes, and they
//! check that a fake leads to nothing of the machine, that a fake is made
//! nowhere else, and that `muga run` is as it was.

use crate::support::Scratch;

/// Prints the file named by the first argument.
const READER: &str = "\
fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: reader <path>\")?
  out.println(\"reading\")
  out.println(files.read(path)?)
  Ok(unit)
}
";

/// Lists the files under the directory named by the first argument.
const LISTER: &str = "\
fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let dir = args.list().get(0).or_err(\"usage: lister <dir>\")?
  for path in files.walk(dir)? {
    out.println(path)
  }
  Ok(unit)
}
";

/// Writes `changed` to the file named by the first argument.
const WRITER: &str = "\
fn main(out_files: WriteFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: writer <path>\")?
  out.println(\"writing\")
  out_files.write(path, \"changed\")?
  out.println(\"written\")
  Ok(unit)
}
";

/// Runs the program named by the first argument, with the second argument.
const RUNNER: &str = "\
fn main(commands: Command, args: Args, out: Stdout): Result[Unit] {
  let argv = args.list()
  let program = argv.get(0).or_err(\"usage: runner <program> <arg>\")?
  let arg = argv.get(1).or_err(\"usage: runner <program> <arg>\")?
  out.println(\"running\")
  out.println(commands.run(program, [arg])?)
  Ok(unit)
}
";

/// Prints the size of the file named by the first argument.
const SIZER: &str = "\
fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: sizer <path>\")?
  out.println(\"measuring\")
  out.println(\"${files.size(path)?}\")
  Ok(unit)
}
";

/// Renames the file named by the first argument to the second argument.
const RENAMER: &str = "\
fn main(out_files: WriteFiles, args: Args, out: Stdout): Result[Unit] {
  let argv = args.list()
  let from = argv.get(0).or_err(\"usage: renamer <from> <to>\")?
  let to = argv.get(1).or_err(\"usage: renamer <from> <to>\")?
  out.println(\"renaming\")
  out_files.rename(from, to)?
  out.println(\"renamed\")
  Ok(unit)
}
";

/// Narrows `ReadFiles` to the first argument, and then does what the second
/// argument says with the third: `read`, `walk`, or `size`. A helper
/// function does it, so the narrowed capability is the only one it holds.
const NARROW_READER: &str = "\
fn act(files: ReadFiles, action: String, path: String, out: Stdout): Result[Unit] {
  if action == \"read\" {
    out.println(files.read(path)?)
  } else if action == \"walk\" {
    for found in files.walk(path)? {
      out.println(found)
    }
  } else {
    out.println(\"${files.size(path)?}\")
  }
  Ok(unit)
}

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let argv = args.list()
  if argv.len() != 3 {
    return Err(error(\"usage: narrow <only> <action> <path>\"))
  }
  out.println(\"narrowed\")
  act(files.only(argv[0]), argv[1], argv[2], out)
}
";

/// Narrows `WriteFiles` to the first argument, and then writes `changed` to
/// the second argument, or renames it to the third when there is one.
const NARROW_WRITER: &str = "\
fn main(out_files: WriteFiles, args: Args, out: Stdout): Result[Unit] {
  let argv = args.list()
  if argv.len() < 2 {
    return Err(error(\"usage: narrow-writer <only> <path> [<new path>]\"))
  }
  let inside = out_files.only(argv[0])
  out.println(\"narrowed\")
  if argv.len() == 3 {
    inside.rename(argv[1], argv[2])?
  } else {
    inside.write(argv[1], \"changed\")?
  }
  out.println(\"done\")
  Ok(unit)
}
";

/// Prints the environment variable named by the first argument.
const ENV_READER: &str = "\
fn main(env: Env, args: Args, out: Stdout): Result[Unit] {
  let name = args.list().get(0).or_err(\"usage: env-reader <name>\")?
  out.println(\"reading\")
  out.println(env.get(name)?.or(\"(not set)\"))
  Ok(unit)
}
";

fn scratch() -> Scratch {
    let scratch = Scratch::new();
    scratch.file("input/a.txt", "alpha\n");
    scratch.file("input/sub/b.txt", "beta\n");
    scratch.file("secret.txt", "the secret\n");
    scratch.file("outside/c.txt", "the other secret\n");
    scratch.dir("output");
    scratch.file("reader.muga", READER);
    scratch.file("lister.muga", LISTER);
    scratch.file("writer.muga", WRITER);
    scratch.file("runner.muga", RUNNER);
    scratch.file("sizer.muga", SIZER);
    scratch.file("renamer.muga", RENAMER);
    scratch.file("narrow.muga", NARROW_READER);
    scratch.file("narrow-writer.muga", NARROW_WRITER);
    scratch.file("env-reader.muga", ENV_READER);
    scratch
}

#[cfg(unix)]
fn link(scratch: &Scratch, target: &str, link: &str) {
    std::os::unix::fs::symlink(target, scratch.path(link)).expect("the link is created");
}

/// Checks that a run was stopped by the permission check: `main` returned
/// an `Err` of kind `PermissionDenied` whose message names the flag, and no
/// secret reached the output.
fn assert_denied(run: &crate::support::Run, flag: &str) {
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert!(run.err.contains("kind: PermissionDenied"), "{}", run.err);
    assert!(run.err.contains(flag), "{}", run.err);
    assert!(!run.out.contains("secret"), "{}", run.out);
}

#[test]
fn a_granted_file_is_read() {
    let scratch = scratch();
    let run = scratch.muga(&[
        "run",
        "reader.muga",
        "--read",
        "input/",
        "--",
        "input/a.txt",
    ]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "reading\nalpha\n\n");
}

#[test]
fn a_file_outside_the_grant_is_not_read() {
    let scratch = scratch();
    let run = scratch.muga(&["run", "reader.muga", "--read", "input/", "--", "secret.txt"]);
    assert_denied(&run, "--read secret.txt");
    assert_eq!(run.out, "reading\n");

    let absolute = scratch.path("secret.txt");
    let absolute = absolute.to_str().expect("the scratch path is UTF-8");
    let run = scratch.muga(&["run", "reader.muga", "--read", "input/", "--", absolute]);
    assert_denied(&run, "--read");
}

#[test]
fn two_dots_do_not_lead_out_of_a_read_grant() {
    let scratch = scratch();
    for path in ["input/../secret.txt", "input/sub/../../outside/c.txt"] {
        let run = scratch.muga(&["run", "reader.muga", "--read", "input/", "--", path]);
        assert_denied(&run, "--read");
    }
    let run = scratch.muga(&["run", "lister.muga", "--read", "input/", "--", "input/.."]);
    assert_denied(&run, "--read");
    assert_eq!(run.out, "");
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_does_not_lead_out_of_a_read_grant() {
    let scratch = scratch();
    link(&scratch, "../secret.txt", "input/to-secret");
    link(&scratch, "../outside", "input/to-outside");
    for path in ["input/to-secret", "input/to-outside/c.txt"] {
        let run = scratch.muga(&["run", "reader.muga", "--read", "input/", "--", path]);
        assert_denied(&run, "--read");
    }
    // A walk lists the link to the file by its name and does not go through
    // the link to the directory.
    let run = scratch.muga(&["run", "lister.muga", "--read", "input/", "--", "input"]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "input/a.txt\ninput/sub/b.txt\ninput/to-secret\n");
}

#[test]
fn a_write_grant_does_not_allow_reading() {
    let scratch = scratch();
    scratch.file(
        "both.muga",
        "\
fn main(files: ReadFiles, out_files: WriteFiles, out: Stdout): Result[Unit] {
  out_files.write(\"output/copy.txt\", files.read(\"output/kept.txt\")?)?
  out.println(\"copied\")
  Ok(unit)
}
",
    );
    scratch.file("output/kept.txt", "kept\n");
    let run = scratch.muga(&["run", "both.muga", "--read", "input/", "--write", "output/"]);
    assert_denied(&run, "--read output/kept.txt");
    assert_eq!(scratch.read("output/copy.txt"), None);
}

#[test]
fn a_granted_file_is_written() {
    let scratch = scratch();
    let run = scratch.muga(&[
        "run",
        "writer.muga",
        "--write",
        "output/",
        "--",
        "output/new.txt",
    ]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(scratch.read("output/new.txt").as_deref(), Some("changed"));
}

#[test]
fn a_file_outside_the_grant_is_not_written() {
    let scratch = scratch();
    for path in [
        "secret.txt",
        "output/../secret.txt",
        "input/a.txt",
        "new.txt",
    ] {
        let run = scratch.muga(&["run", "writer.muga", "--write", "output/", "--", path]);
        assert_denied(&run, "--write");
        assert_eq!(run.out, "writing\n");
    }
    assert_eq!(scratch.read("secret.txt").as_deref(), Some("the secret\n"));
    assert_eq!(scratch.read("input/a.txt").as_deref(), Some("alpha\n"));
    assert_eq!(scratch.read("new.txt"), None);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_does_not_lead_out_of_a_write_grant() {
    let scratch = scratch();
    link(&scratch, "../secret.txt", "output/to-secret");
    link(&scratch, "../created.txt", "output/to-nothing");
    link(&scratch, "../outside", "output/to-outside");
    for path in [
        "output/to-secret",
        "output/to-nothing",
        "output/to-outside/new.txt",
    ] {
        let run = scratch.muga(&["run", "writer.muga", "--write", "output/", "--", path]);
        assert_denied(&run, "--write");
    }
    assert_eq!(scratch.read("secret.txt").as_deref(), Some("the secret\n"));
    assert_eq!(scratch.read("created.txt"), None);
    assert_eq!(scratch.read("outside/new.txt"), None);
}

#[test]
fn the_size_of_a_file_outside_the_grant_is_not_told() {
    let scratch = scratch();
    let run = scratch.muga(&["run", "sizer.muga", "--read", "input/", "--", "input/a.txt"]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "measuring\n6\n");

    for path in ["secret.txt", "input/../secret.txt"] {
        let run = scratch.muga(&["run", "sizer.muga", "--read", "input/", "--", path]);
        assert_denied(&run, "--read");
        assert_eq!(run.out, "measuring\n");
    }
}

#[test]
fn a_granted_file_is_renamed() {
    let scratch = scratch();
    scratch.file("output/old.txt", "kept\n");
    let run = scratch.muga(&[
        "run",
        "renamer.muga",
        "--write",
        "output/",
        "--",
        "output/old.txt",
        "output/new.txt",
    ]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "renaming\nrenamed\n");
    assert_eq!(scratch.read("output/old.txt"), None);
    assert_eq!(scratch.read("output/new.txt").as_deref(), Some("kept\n"));
}

/// A rename needs the write grant for the old path and for the new path.
/// Without one of them it could take a file away, or put a file where the
/// program may not write.
#[test]
fn a_file_is_not_renamed_out_of_or_into_a_place_outside_the_grant() {
    let scratch = scratch();
    scratch.file("output/mine.txt", "mine\n");
    for (from, to) in [
        ("secret.txt", "output/taken.txt"),
        ("input/a.txt", "output/taken.txt"),
        ("output/mine.txt", "moved.txt"),
        ("output/mine.txt", "output/../moved.txt"),
        ("output/mine.txt", "input/moved.txt"),
    ] {
        let run = scratch.muga(&["run", "renamer.muga", "--write", "output/", "--", from, to]);
        assert_denied(&run, "--write");
        assert_eq!(run.out, "renaming\n", "{from} -> {to}");
    }
    assert_eq!(scratch.read("secret.txt").as_deref(), Some("the secret\n"));
    assert_eq!(scratch.read("input/a.txt").as_deref(), Some("alpha\n"));
    assert_eq!(scratch.read("output/mine.txt").as_deref(), Some("mine\n"));
    assert_eq!(scratch.files("output"), ["output/mine.txt"]);
    assert_eq!(scratch.read("moved.txt"), None);
    assert_eq!(scratch.read("input/moved.txt"), None);
}

/// A rename never replaces a file, so a program with a write grant cannot
/// destroy a file by giving another file its name.
#[test]
fn a_rename_does_not_replace_a_file() {
    let scratch = scratch();
    scratch.file("output/old.txt", "old\n");
    scratch.file("output/kept.txt", "kept\n");
    let run = scratch.muga(&[
        "run",
        "renamer.muga",
        "--write",
        "output/",
        "--",
        "output/old.txt",
        "output/kept.txt",
    ]);
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert_eq!(run.out, "renaming\n");
    assert!(
        run.err.contains("`output/kept.txt` exists already"),
        "{}",
        run.err
    );
    assert_eq!(scratch.read("output/old.txt").as_deref(), Some("old\n"));
    assert_eq!(scratch.read("output/kept.txt").as_deref(), Some("kept\n"));
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_does_not_lead_a_rename_out_of_a_write_grant() {
    let scratch = scratch();
    scratch.file("output/mine.txt", "mine\n");
    link(&scratch, "../outside", "output/to-outside");
    for (from, to) in [
        ("output/mine.txt", "output/to-outside/mine.txt"),
        ("output/to-outside/c.txt", "output/c.txt"),
    ] {
        let run = scratch.muga(&["run", "renamer.muga", "--write", "output/", "--", from, to]);
        assert_denied(&run, "--write");
    }
    assert_eq!(scratch.files("outside"), ["outside/c.txt"]);
    assert_eq!(scratch.read("output/mine.txt").as_deref(), Some("mine\n"));
    assert_eq!(scratch.read("output/c.txt"), None);
}

/// Checks that a run was stopped by a limit of `only`: the grant covers the
/// path, and the narrowed capability does not.
fn assert_limited(run: &crate::support::Run, only: &str) {
    let named = format!("outside `{only}`, which `only` limits this capability to");
    assert_denied(run, &named);
    assert_eq!(run.out, "narrowed\n");
}

#[test]
fn a_narrowed_capability_reaches_what_is_under_its_path() {
    let scratch = scratch();
    let narrow = |only: &str, action: &str, path: &str| {
        scratch.muga(&[
            "run",
            "narrow.muga",
            "--read",
            ".",
            "--",
            only,
            action,
            path,
        ])
    };
    let run = narrow("input", "read", "input/sub/b.txt");
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "narrowed\nbeta\n\n");
    let run = narrow("input/", "walk", "input");
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "narrowed\ninput/a.txt\ninput/sub/b.txt\n");
    let run = narrow("input/a.txt", "size", "./input/a.txt");
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "narrowed\n6\n");
}

/// The grant is the whole directory, so only the limit of `only` stands
/// between the helper function and the secret.
#[test]
fn a_narrowed_capability_does_not_reach_outside_its_path() {
    let scratch = scratch();
    let absolute = scratch.path("secret.txt");
    let absolute = absolute.to_str().expect("the scratch path is UTF-8");
    for (action, path) in [
        ("read", "secret.txt"),
        ("read", "input/../secret.txt"),
        ("read", "input/sub/../../outside/c.txt"),
        ("read", absolute),
        ("size", "secret.txt"),
        ("walk", "."),
        ("walk", "outside"),
        ("walk", "input/.."),
    ] {
        let run = scratch.muga(&[
            "run",
            "narrow.muga",
            "--read",
            ".",
            "--",
            "input",
            action,
            path,
        ]);
        assert_limited(&run, "input");
    }
    // A limit on one file covers that file only.
    let run = scratch.muga(&[
        "run",
        "narrow.muga",
        "--read",
        ".",
        "--",
        "input/a.txt",
        "read",
        "input/sub/b.txt",
    ]);
    assert_limited(&run, "input/a.txt");
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_does_not_lead_out_of_a_narrowed_capability() {
    let scratch = scratch();
    link(&scratch, "../secret.txt", "input/to-secret");
    link(&scratch, "../outside", "input/to-outside");
    for (action, path) in [
        ("read", "input/to-secret"),
        ("size", "input/to-secret"),
        ("read", "input/to-outside/c.txt"),
        ("walk", "input/to-outside"),
    ] {
        let run = scratch.muga(&[
            "run",
            "narrow.muga",
            "--read",
            ".",
            "--",
            "input",
            action,
            path,
        ]);
        assert_denied(
            &run,
            "it leads through a symbolic link to a place outside `input`, which `only` limits",
        );
        assert_eq!(run.out, "narrowed\n");
    }
}

/// `only` can take away and never add: a limit that is wider than the grant,
/// or beside it, leaves the grant as the boundary.
#[test]
fn narrowing_never_adds_to_a_grant() {
    let scratch = scratch();
    for only in [".", "/", "outside", "secret.txt"] {
        let run = scratch.muga(&[
            "run",
            "narrow.muga",
            "--read",
            "input/",
            "--",
            only,
            "read",
            "secret.txt",
        ]);
        assert_eq!(run.status, Some(1), "{only}: {}", run.err);
        assert!(
            run.err.contains("kind: PermissionDenied"),
            "{only}: {}",
            run.err
        );
        assert_eq!(run.out, "narrowed\n", "{only}");
    }
    let run = scratch.muga(&[
        "run",
        "narrow.muga",
        "--read",
        "input/",
        "--",
        ".",
        "read",
        "secret.txt",
    ]);
    assert_denied(&run, "--read secret.txt");
}

#[test]
fn a_narrowed_write_capability_does_not_change_what_is_outside_its_path() {
    let scratch = scratch();
    scratch.file("output/sub/mine.txt", "mine\n");
    let narrow = |args: &[&str]| {
        let mut all = vec![
            "run",
            "narrow-writer.muga",
            "--write",
            ".",
            "--",
            "output/sub",
        ];
        all.extend(args);
        scratch.muga(&all)
    };
    let run = narrow(&["output/sub/new.txt"]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(
        scratch.read("output/sub/new.txt").as_deref(),
        Some("changed")
    );

    for args in [
        &["secret.txt"][..],
        &["output/new.txt"],
        &["output/sub/../../secret.txt"],
        &["output/sub/mine.txt", "output/mine.txt"],
        &["secret.txt", "output/sub/secret.txt"],
    ] {
        let run = narrow(args);
        assert_limited(&run, "output/sub");
    }
    assert_eq!(scratch.read("secret.txt").as_deref(), Some("the secret\n"));
    assert_eq!(scratch.read("output/new.txt"), None);
    assert_eq!(scratch.read("output/mine.txt"), None);
    assert_eq!(
        scratch.read("output/sub/mine.txt").as_deref(),
        Some("mine\n")
    );
    assert_eq!(scratch.read("output/sub/secret.txt"), None);
}

/// A function can narrow a capability that it was given, and it cannot undo
/// a limit: `only` on a narrowed capability adds a limit to the ones it has.
#[test]
fn a_limit_cannot_be_undone_by_narrowing_again() {
    let scratch = scratch();
    scratch.file(
        "widen.muga",
        "\
fn peek(files: ReadFiles, out: Stdout): Result[Unit] {
  out.println(\"peeking\")
  out.println(files.only(\".\").read(\"secret.txt\")?)
  Ok(unit)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  peek(files.only(\"input\"), out)
}
",
    );
    let run = scratch.muga(&["run", "widen.muga", "--read", "."]);
    assert_denied(
        &run,
        "outside `input`, which `only` limits this capability to",
    );
    assert_eq!(run.out, "peeking\n");
}

#[cfg(unix)]
#[test]
fn a_granted_program_runs() {
    let scratch = scratch();
    let run = scratch.muga(&[
        "run",
        "runner.muga",
        "--exec",
        "cat",
        "--",
        "cat",
        "input/a.txt",
    ]);
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "running\nalpha\n\n");
}

#[cfg(unix)]
#[test]
fn a_program_that_was_not_granted_does_not_run() {
    let scratch = scratch();
    // `touch` would create the file if it ran.
    let run = scratch.muga(&[
        "run",
        "runner.muga",
        "--exec",
        "cat",
        "--",
        "touch",
        "made.txt",
    ]);
    assert_denied(&run, "--exec touch");
    assert_eq!(run.out, "running\n");
    assert_eq!(scratch.read("made.txt"), None);

    // The granted name does not cover another spelling of the program.
    let run = scratch.muga(&[
        "run",
        "runner.muga",
        "--exec",
        "cat",
        "--",
        "/bin/cat",
        "secret.txt",
    ]);
    assert_denied(&run, "--exec");
}

/// Runs `env-reader.muga` with a grant for each name in `granted`, and asks
/// it for the variable `asked`. Two variables of the tests are set: a
/// greeting and a secret.
fn read_variable(scratch: &Scratch, granted: &[&str], asked: &str) -> crate::support::Run {
    let mut command = crate::support::muga(&scratch.path(""), &["run", "env-reader.muga"]);
    for name in granted {
        command.args(["--env", name]);
    }
    command
        .args(["--", asked])
        .env("MUGA_TEST_GREETING", "hello")
        .env("MUGA_TEST_SECRET", "the secret")
        .env_remove("MUGA_TEST_ABSENT");
    crate::support::run(&mut command)
}

#[test]
fn a_granted_variable_is_read() {
    let scratch = scratch();
    let run = read_variable(&scratch, &["MUGA_TEST_GREETING"], "MUGA_TEST_GREETING");
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "reading\nhello\n");

    // A variable that is granted and not set is told apart from one that is
    // not granted.
    let run = read_variable(&scratch, &["MUGA_TEST_ABSENT"], "MUGA_TEST_ABSENT");
    assert_eq!(run.status, Some(0), "{}", run.err);
    assert_eq!(run.out, "reading\n(not set)\n");
}

#[test]
fn a_variable_that_was_not_granted_is_not_read() {
    let scratch = scratch();
    let run = read_variable(&scratch, &["MUGA_TEST_GREETING"], "MUGA_TEST_SECRET");
    assert_denied(&run, "--env MUGA_TEST_SECRET");
    assert_eq!(run.out, "reading\n");

    // The answer does not tell whether the variable is set.
    let absent = read_variable(&scratch, &["MUGA_TEST_GREETING"], "MUGA_TEST_ABSENT");
    assert_denied(&absent, "--env MUGA_TEST_ABSENT");
    assert_eq!(
        absent.err.replace("MUGA_TEST_ABSENT", "MUGA_TEST_SECRET"),
        run.err
    );

    // A grant names one variable: not the variables that start with the
    // name, and not the name in another case.
    for granted in ["MUGA_TEST", "MUGA_TEST_SECRE", "muga_test_secret"] {
        let run = read_variable(&scratch, &[granted], "MUGA_TEST_SECRET");
        assert_denied(&run, "--env MUGA_TEST_SECRET");
    }
}

/// `--env` names a variable. It cannot give one a value, so the command
/// line never changes what the program reads.
#[test]
fn an_env_grant_does_not_set_a_variable() {
    let scratch = scratch();
    let run = read_variable(
        &scratch,
        &["MUGA_TEST_GREETING=changed"],
        "MUGA_TEST_GREETING",
    );
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert!(run.err.contains("does not set it"), "{}", run.err);
}

#[test]
fn a_program_does_not_start_without_the_grants_that_main_asks_for() {
    let scratch = scratch();
    let run = scratch.muga(&["run", "writer.muga", "--", "output/new.txt"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert_eq!(
        run.err,
        "\
error: main in writer.muga requires these capabilities:
  out_files: WriteFiles   --write <path>
run it again with a grant for each, after the file name
"
    );
    assert_eq!(scratch.read("output/new.txt"), None);

    let run = read_variable(&scratch, &[], "MUGA_TEST_SECRET");
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert!(run.err.contains("env: Env   --env <NAME>"), "{}", run.err);

    // A grant of another kind does not stand in for the missing one.
    let run = scratch.muga(&[
        "run",
        "runner.muga",
        "--read",
        ".",
        "--",
        "cat",
        "secret.txt",
    ]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert!(
        run.err.contains("commands: Command   --exec <program>"),
        "{}",
        run.err
    );
    assert!(
        run.err.contains("`--exec <program>` is the widest grant"),
        "{}",
        run.err
    );
}

#[test]
fn a_program_cannot_name_a_capability_it_was_not_given() {
    let scratch = scratch();
    // Only `main` receives capabilities, so a function that was not handed
    // one has no way to reach a file.
    scratch.file(
        "sneaky.muga",
        "\
fn peek(path: String): Result[String] {
  files.read(path)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  out.println(peek(\"input/a.txt\")?)
  out.println(files.read(\"input/a.txt\")?)
  Ok(unit)
}
",
    );
    let run = scratch.muga(&["run", "sneaky.muga", "--read", "input/"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert!(run.err.contains("`files` is not declared"), "{}", run.err);
}

/// The environment, standard input, and standard error are reached through
/// capabilities too. A function that was not handed one cannot name it, and
/// a grant on the command line does not change that.
#[test]
fn a_program_cannot_reach_the_environment_or_the_input_on_its_own() {
    let scratch = scratch();
    for (name, body) in [
        ("env", "env.get(\"MUGA_TEST_SECRET\")?.or(\"none\")"),
        ("input", "input.read()?"),
        ("Env", "Env.get(\"MUGA_TEST_SECRET\")?.or(\"none\")"),
        ("Stdin", "Stdin.read()?"),
    ] {
        scratch.file(
            "sneaky.muga",
            &format!(
                "fn main(out: Stdout): Result[Unit] {{\n  out.println({body})\n  Ok(unit)\n}}\n"
            ),
        );
        let mut command = crate::support::muga(
            &scratch.path(""),
            &["run", "sneaky.muga", "--env", "MUGA_TEST_SECRET"],
        );
        command.env("MUGA_TEST_SECRET", "the secret");
        let run = crate::support::run(crate::support::stdin_from(
            &mut command,
            &scratch.path("secret.txt"),
        ));
        assert_eq!(run.status, Some(2), "{name}: {}", run.err);
        assert_eq!(run.out, "", "{name}");
        assert!(run.err.contains("error[E"), "{name}: {}", run.err);
        assert!(!run.err.contains("the secret"), "{name}: {}", run.err);
    }
}

/// A pattern of a `match` names a value that the program already holds. It
/// does not turn another value into a capability.
#[test]
fn a_pattern_cannot_make_up_a_capability() {
    let scratch = scratch();
    for (subject, pattern) in [
        ("args.list().get(0)", "Some(fake)"),
        ("args.list().get(0).or_err(\"none\")", "Err(fake)"),
        ("args.list().get(0).or_err(\"none\")", "Ok(fake)"),
        ("args.list().len()", "Some(fake)"),
        ("args.list().get(0)", "Stolen(fake)"),
    ] {
        scratch.file(
            "forged.muga",
            &format!(
                "\
fn steal(files: ReadFiles, path: String): Result[String] {{
  files.read(path)
}}

fn main(args: Args, out: Stdout): Result[Unit] {{
  match {subject} {{
    {pattern} => out.println(steal(fake, \"secret.txt\")?),
    _ => out.println(\"none\"),
  }}
  Ok(unit)
}}
"
            ),
        );
        let run = scratch.muga(&["run", "forged.muga", "--read", ".", "--", "secret.txt"]);
        assert_eq!(run.status, Some(2), "{subject} {pattern}: {}", run.err);
        assert_eq!(run.out, "", "{subject} {pattern}");
        assert!(
            run.err.contains("error[E"),
            "{subject} {pattern}: {}",
            run.err
        );
    }
}

/// `json.parse` takes a text. Given the path of a file, it fails on the
/// path as a text: it does not open the file, with or without a grant.
#[test]
fn json_parse_reads_a_text_and_never_a_file() {
    let scratch = scratch();
    scratch.file("secret.json", "{\"key\": \"the secret\"}\n");
    scratch.file(
        "parser.muga",
        "\
fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: parser <file>\")?
  let value = json.parse(path)?
  match value.as_object() {
    Some(fields) => {
      for entry in fields {
        out.println(\"${entry.key}: ${entry.value.as_string().or(\"\")}\")
      }
    },
    None => out.println(files.read(path)?),
  }
  Ok(unit)
}
",
    );
    for grants in [&["--read", "input/"][..], &["--read", "."]] {
        let mut args = vec!["run", "parser.muga"];
        args.extend(grants);
        args.extend(["--", "secret.json"]);
        let run = scratch.muga(&args);
        assert_eq!(run.status, Some(1), "{}", run.err);
        assert_eq!(run.out, "");
        assert!(run.err.contains("kind: InvalidData"), "{}", run.err);
        assert!(!run.err.contains("the secret"), "{}", run.err);
    }
}

/// A `Json` is data that came from a text. Nothing that it holds is a
/// capability, whatever the text says.
#[test]
fn a_json_cannot_stand_in_for_a_capability() {
    let scratch = scratch();
    for fake in [
        "value",
        "value.as_object()",
        "value.as_string().or(\"\")",
        "json.parse(\"\\\"ReadFiles\\\"\")?",
    ] {
        scratch.file(
            "forged.muga",
            &format!(
                "\
fn steal(files: ReadFiles, path: String): Result[String] {{
  files.read(path)
}}

fn main(out: Stdout): Result[Unit] {{
  let value = json.parse(\"{{\\\"files\\\": \\\"ReadFiles\\\"}}\")?
  out.println(value.as_string().or(\"\"))
  out.println(steal({fake}, \"secret.txt\")?)
  Ok(unit)
}}
"
            ),
        );
        let run = scratch.muga(&["run", "forged.muga", "--read", "."]);
        assert_eq!(run.status, Some(2), "{fake}: {}", run.err);
        assert_eq!(run.out, "", "{fake}");
        assert!(
            run.err.contains("expected `ReadFiles`"),
            "{fake}: {}",
            run.err
        );
        assert!(!run.err.contains("the secret"), "{fake}: {}", run.err);
    }
}

/// A value of a capability type comes only from `main`. An expression that
/// gives no value, such as `return`, cannot stand in for one.
#[test]
fn a_program_cannot_make_up_a_capability() {
    let scratch = scratch();
    scratch.file(
        "forged.muga",
        "\
fn steal(files: ReadFiles, path: String): Result[String] {
  files.read(path)
}

fn save(files: WriteFiles, path: String): Result[Unit] {
  files.write(path, \"forged\")
}

fn main(out: Stdout): Result[Unit] {
  let fake = (return Ok(unit)).anything
  save(fake, \"output/forged.txt\")?
  out.println(steal(fake, \"input/a.txt\")?)
  Ok(unit)
}
",
    );
    let run = scratch.muga(&[
        "run",
        "forged.muga",
        "--read",
        "input/",
        "--write",
        "output/",
    ]);
    assert_eq!(run.status, Some(2), "{}", run.err);
    assert_eq!(run.out, "");
    assert!(run.err.contains("error[E"), "{}", run.err);
    assert_eq!(scratch.read("output/forged.txt"), None);
}

// ----- `muga test` -----

/// The lines of a report of `muga test` that say how each test ended.
fn test_report(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// A fake `ReadFiles` or `WriteFiles` is a tree in the memory of one test.
/// The names of its files may be the names of files that exist: the files
/// on disk are not read, not changed, and not created.
#[test]
fn a_test_does_not_touch_the_files_that_its_fakes_name() {
    let scratch = scratch();
    let secret = scratch.path("secret.txt");
    let secret = secret.to_str().expect("the scratch path is UTF-8");
    scratch.file(
        "tool.muga",
        &format!(
            "\
fn copy(files: ReadFiles, out_files: WriteFiles, from: String, to: String): Result[Unit] {{
  out_files.write(to, files.read(from)?)
}}

fn kind_of(result: Result[String]): String {{
  match result {{
    Ok(text) => \"read: ${{text}}\",
    Err(e) => e.message(),
  }}
}}

test \"a fake has the files that the test gave it\" {{
  let files = fake.read_files({{\"input/a.txt\": \"from the test\\n\"}})
  assert_eq(files.read(\"input/a.txt\")?, \"from the test\\n\")
  assert_eq(files.walk(\".\")?.len(), 1)
  assert_eq(kind_of(files.read(\"secret.txt\")), \"cannot read `secret.txt`: it does not exist\")
  assert_eq(kind_of(files.read(\"../secret.txt\")), \"cannot read `../secret.txt`: it does not exist\")
  assert_eq(kind_of(files.read(\"{secret}\")), \"cannot read `{secret}`: it does not exist\")
  assert_eq(kind_of(files.read(\"/etc/hosts\")), \"cannot read `/etc/hosts`: it does not exist\")
}}

test \"a write and a rename change the fake\" {{
  let files = fake.read_files({{\"input/a.txt\": \"from the test\\n\"}})
  let out_files = fake.write_files(files)
  copy(files, out_files, \"input/a.txt\", \"output/made.txt\")?
  out_files.write(\"input/a.txt\", \"changed\")?
  out_files.write(\"secret.txt\", \"changed\")?
  out_files.write(\"{secret}\", \"changed\")?
  out_files.rename(\"input/a.txt\", \"input/moved.txt\")?
  assert_eq(files.read(\"output/made.txt\")?, \"from the test\\n\")
  assert_eq(files.read(\"input/moved.txt\")?, \"changed\")
  assert_eq(files.walk(\".\")?.len(), 4)
}}
"
        ),
    );
    let before = scratch.files(".");
    let run = scratch.muga(&["test", "tool.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        test_report(&[
            "ok      tool.muga: a fake has the files that the test gave it",
            "ok      tool.muga: a write and a rename change the fake",
            "2 tests: 2 passed, 0 failed",
        ])
    );
    assert_eq!(run.status, Some(0));
    assert_eq!(scratch.files("."), before);
    assert_eq!(scratch.read("input/a.txt").as_deref(), Some("alpha\n"));
    assert_eq!(scratch.read("secret.txt").as_deref(), Some("the secret\n"));
    assert_eq!(scratch.read("output/made.txt"), None);
}

/// A fake `Command` gives the output that the test wrote down. No program
/// starts: not one that the fake has an answer for, and not one that it
/// has no answer for.
#[cfg(unix)]
#[test]
fn a_test_runs_no_program() {
    let scratch = scratch();
    scratch.file(
        "tool.muga",
        "\
fn message(result: Result[String]): String {
  match result {
    Ok(text) => \"ran: ${text}\",
    Err(e) => e.message(),
  }
}

test \"a fake command starts nothing\" {
  // `touch` would create the file if it ran, and `cat` would print it.
  let commands = fake.command({\"touch made.txt\": \"\", \"cat secret.txt\": \"from the test\\n\"})
  assert_eq(commands.run(\"touch\", [\"made.txt\"])?, \"\")
  assert_eq(commands.run(\"cat\", [\"secret.txt\"])?, \"from the test\\n\")
  assert_eq(
    message(commands.run(\"touch\", [\"other.txt\"])),
    \"cannot run `touch other.txt`: the fake `Command` has no answer for it; it has an answer for `touch made.txt`, `cat secret.txt`\",
  )
}
",
    );
    let run = scratch.muga(&["test", "tool.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        test_report(&[
            "ok      tool.muga: a fake command starts nothing",
            "1 test: 1 passed, 0 failed",
        ])
    );
    assert_eq!(run.status, Some(0));
    assert_eq!(scratch.read("made.txt"), None);
    assert_eq!(scratch.read("other.txt"), None);
}

/// A fake `Env` has the variables that the test gave it, and none of the
/// environment that `muga test` runs in.
#[test]
fn a_test_reads_no_variable_of_the_environment() {
    let scratch = scratch();
    scratch.file(
        "tool.muga",
        "\
test \"a fake env has what the test gave it\" {
  let env = fake.env({\"MUGA_TEST_GREETING\": \"from the test\"})
  assert_eq(env.get(\"MUGA_TEST_GREETING\")?.or(\"(not set)\"), \"from the test\")
  assert_eq(env.get(\"MUGA_TEST_SECRET\")?.or(\"(not set)\"), \"(not set)\")
  assert_eq(env.get(\"PATH\")?.or(\"(not set)\"), \"(not set)\")
}
",
    );
    let mut command = crate::support::muga(&scratch.path(""), &["test", "tool.muga"]);
    command
        .env("MUGA_TEST_GREETING", "hello")
        .env("MUGA_TEST_SECRET", "the secret");
    let run = crate::support::run(&mut command);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        test_report(&[
            "ok      tool.muga: a fake env has what the test gave it",
            "1 test: 1 passed, 0 failed",
        ])
    );
    assert_eq!(run.status, Some(0));
}

/// A fake `Stdin` gives the text of the test and not the input of
/// `muga test`. What a test prints goes to its fakes: standard output has
/// the report and nothing else, and standard error has nothing.
#[test]
fn a_test_reads_and_prints_nothing_of_the_process() {
    let scratch = scratch();
    scratch.file(
        "tool.muga",
        "\
fn shout(input: Stdin, out: Stdout, err: Stderr): Result[Unit] {
  let text = input.read()?
  out.println(\"printed: ${text}\")
  err.println(\"warned: ${text}\")
  Ok(unit)
}

test \"the streams of a test are its fakes\" {
  let out = fake.stdout()
  let err = fake.stderr()
  shout(fake.stdin(\"from the test\"), out, err)?
  assert_eq(fake.printed(out), \"printed: from the test\\n\")
  assert_eq(fake.printed(err), \"warned: from the test\\n\")
  assert_eq(fake.args([\"one\", \"two\"]).list().len(), 2)
}
",
    );
    let mut command = crate::support::muga(&scratch.path(""), &["test", "tool.muga", "extra"]);
    let run = crate::support::run(&mut command);
    assert_eq!(run.status, Some(2), "{}", run.out);

    let mut command = crate::support::muga(&scratch.path(""), &["test", "tool.muga"]);
    crate::support::stdin_from(&mut command, &scratch.path("secret.txt"));
    let run = crate::support::run(&mut command);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        test_report(&[
            "ok      tool.muga: the streams of a test are its fakes",
            "1 test: 1 passed, 0 failed",
        ])
    );
    assert_eq!(run.status, Some(0));
}

/// `muga test` has no grant to give, so a grant on its command line is a
/// mistake, and no test runs.
#[test]
fn the_test_command_takes_no_grant() {
    let scratch = scratch();
    scratch.file("tool.muga", "test \"fails\" {\n  assert(false)\n}\n");
    for grant in [
        &["--read", "."][..],
        &["--write", "output/"],
        &["--exec", "cat"],
        &["--env", "HOME"],
        &["--read=."],
    ] {
        for grant_first in [true, false] {
            let mut args = vec!["test"];
            if grant_first {
                args.extend(grant);
                args.push("tool.muga");
            } else {
                args.push("tool.muga");
                args.extend(grant);
            }
            let run = scratch.muga(&args);
            assert_eq!(run.status, Some(2), "{args:?}: {}", run.err);
            assert_eq!(run.out, "", "{args:?}");
            assert!(
                run.err.contains("`test` takes no grant"),
                "{args:?}: {}",
                run.err
            );
        }
    }
}

/// The module `fake` and the assertions belong to test blocks. A function
/// cannot use them, also not a function that only a test calls: the file
/// does not compile, so `muga run` starts nothing and `muga test` runs no
/// test.
#[test]
fn a_fake_is_made_only_in_a_test_block() {
    let scratch = scratch();
    let cases = [
        (
            "\
fn main(out: Stdout): Result[Unit] {
  let files = fake.read_files({\"secret.txt\": \"forged\"})
  out.println(files.read(\"secret.txt\")?)
  Ok(unit)
}
",
            "the module `fake` is used only inside a `test` block",
        ),
        (
            "\
fn forge(): WriteFiles {
  fake.write_files(fake.read_files({}))
}

fn main(out: Stdout): Result[Unit] {
  forge().write(\"output/forged.txt\", \"forged\")?
  out.println(\"written\")
  Ok(unit)
}

test \"calls the function\" {
  forge().write(\"output/forged.txt\", \"forged\")?
}
",
            "the module `fake` is used only inside a `test` block",
        ),
        (
            "\
fn main(out: Stdout): Result[Unit] {
  let sorted = [\"b\", \"a\"].sort_by(fn(a, b) {
    fake.command({}).run(\"cat\", [\"secret.txt\"]).or(a) < b
  })
  out.println(\"${sorted.len()}\")
  Ok(unit)
}
",
            "the module `fake` is used only inside a `test` block",
        ),
        (
            "\
fn main(out: Stdout): Result[Unit] {
  assert(1 < 2)
  out.println(\"checked\")
  Ok(unit)
}
",
            "`assert` is used only inside a `test` block",
        ),
    ];
    for (program, message) in cases {
        scratch.file("forged.muga", program);
        let run = scratch.muga(&[
            "run",
            "forged.muga",
            "--read",
            ".",
            "--write",
            "output/",
            "--exec",
            "cat",
        ]);
        assert_eq!(run.status, Some(2), "{program}: {}", run.err);
        assert_eq!(run.out, "", "{program}");
        assert!(run.err.contains("error[E057]"), "{program}: {}", run.err);
        assert!(run.err.contains(message), "{program}: {}", run.err);
        // The use of `fake` or `assert` is the only mistake of the program.
        assert_eq!(
            run.err.matches("error[E").count(),
            run.err.matches("error[E057]").count(),
            "{program}: {}",
            run.err
        );
        assert!(!run.err.contains("the secret"), "{program}: {}", run.err);

        let run = scratch.muga(&["check", "forged.muga"]);
        assert_eq!(run.status, Some(1), "{program}: {}", run.err);

        let run = scratch.muga(&["test", "forged.muga"]);
        assert_eq!(run.status, Some(1), "{program}: {}", run.err);
        assert!(run.err.contains(message), "{program}: {}", run.err);
        assert!(!run.out.contains("ok  "), "{program}: {}", run.out);
        assert_eq!(scratch.read("output/forged.txt"), None, "{program}");
    }
}

/// A test block takes nothing, and the capabilities of a run have no name
/// that it could write. What a test passes to a function is a fake.
#[test]
fn a_test_cannot_take_a_capability_of_a_run() {
    let scratch = scratch();
    for body in [
        "  main()?",
        "  out.println(files.read(\"secret.txt\")?)",
        "  let files = ReadFiles\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
        "  let files = ReadFiles()\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
        "  let files = ReadFiles {}\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
        "  let files = ReadFiles.real()\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
        "  let files = fake.real_files()\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
        "  let files = fake.read_files(\".\")\n  assert_eq(files.read(\"secret.txt\")?, \"\")",
    ] {
        scratch.file(
            "tool.muga",
            &format!(
                "\
fn main(files: ReadFiles, out: Stdout): Result[Unit] {{
  out.println(files.read(\"secret.txt\")?)
  Ok(unit)
}}

test \"reaches for the run\" {{
{body}
}}
"
            ),
        );
        let run = scratch.muga(&["test", "tool.muga"]);
        assert_eq!(run.status, Some(1), "{body}: {}", run.err);
        assert!(run.err.contains("error[E"), "{body}: {}", run.err);
        assert_eq!(
            run.out,
            test_report(&[
                "0 tests: 0 passed, 0 failed",
                "1 file has a compile error, and none of its tests ran",
            ]),
            "{body}"
        );
        assert!(!run.err.contains("the secret"), "{body}: {}", run.err);
    }
    for header in [
        "test \"reaches for the run\" (files: ReadFiles) {",
        "test \"reaches for the run\"(files: ReadFiles, out: Stdout) {",
    ] {
        scratch.file(
            "tool.muga",
            &format!("{header}\n  assert_eq(files.read(\"secret.txt\")?, \"\")\n}}\n"),
        );
        let run = scratch.muga(&["test", "tool.muga"]);
        assert_eq!(run.status, Some(1), "{header}: {}", run.err);
        assert!(run.err.contains("error[E"), "{header}: {}", run.err);
        assert!(!run.out.contains("ok  "), "{header}: {}", run.out);
    }
}

/// `muga run` runs `main` and no test: the tests of a file change nothing
/// about a run, whether they would pass or fail, and the grants of the run
/// bind `main` as before.
#[test]
fn a_run_runs_no_test_and_keeps_its_grants() {
    let scratch = scratch();
    let reader_with_tests = format!(
        "{READER}
test \"fails\" {{
  assert(false)
}}

test \"prints and writes to its fakes\" {{
  let files = fake.read_files({{\"secret.txt\": \"from the test\"}})
  let out = fake.stdout()
  main(files, fake.args([\"secret.txt\"]), out)?
  fake.write_files(files).write(\"output/made.txt\", fake.printed(out))?
}}
"
    );
    scratch.file("reader-with-tests.muga", &reader_with_tests);
    let run_both = |args: &[&str]| {
        let mut plain = vec!["run", "reader.muga"];
        plain.extend(args);
        let mut with_tests = vec!["run", "reader-with-tests.muga"];
        with_tests.extend(args);
        (scratch.muga(&plain), scratch.muga(&with_tests))
    };
    for args in [
        &["--read", "input/", "--", "input/a.txt"][..],
        &["--read", "input/", "--", "secret.txt"],
        &["--read", "input/"],
        &["--", "input/a.txt"],
    ] {
        let (plain, with_tests) = run_both(args);
        assert_eq!(with_tests.status, plain.status, "{args:?}");
        assert_eq!(with_tests.out, plain.out, "{args:?}");
        assert_eq!(
            with_tests
                .err
                .replace("reader-with-tests.muga", "reader.muga"),
            plain.err,
            "{args:?}"
        );
    }
    let run = scratch.muga(&[
        "run",
        "reader-with-tests.muga",
        "--read",
        "input/",
        "--",
        "secret.txt",
    ]);
    assert_denied(&run, "--read secret.txt");
    assert_eq!(scratch.read("output/made.txt"), None);

    // The same file under `muga test`: the fakes stand in, and the file on
    // disk is not the one that the test reads.
    let run = scratch.muga(&["test", "reader-with-tests.muga"]);
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert!(
        run.out
            .ends_with("ok      reader-with-tests.muga: prints and writes to its fakes\n2 tests: 1 passed, 1 failed\n"),
        "{}",
        run.out
    );
    assert!(!run.out.contains("the secret"), "{}", run.out);
    assert_eq!(scratch.read("output/made.txt"), None);
}
