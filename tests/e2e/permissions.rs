//! Promise 3: a program cannot touch what it was not granted
//! (`redesign/SPEC.md`, section 10).
//!
//! Each test gives a program a grant that does not cover what it tries, and
//! checks two things: the attempt is stopped, and the thing it reached for
//! is untouched.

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
