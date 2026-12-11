//! How `muga run` and `muga check` behave as commands: exit statuses, the
//! streams, and the limits that only show in a real process.

use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::support::{self, Scratch};

const HELLO: &str = "\
fn main(out: Stdout): Result[Unit] {
  out.println(\"hello\")
  Ok(unit)
}
";

const REASSIGNS_A_LET: &str = "\
fn main(out: Stdout): Result[Unit] {
  let count = 0
  count = count + 1
  out.println(\"${count}\")
  Ok(unit)
}
";

#[test]
fn a_program_that_returns_ok_exits_with_status_0() {
    let scratch = Scratch::new();
    scratch.file("hello.muga", HELLO);
    let run = scratch.muga(&["run", "hello.muga"]);
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, "hello\n");
    assert_eq!(run.err, "");
}

#[test]
fn a_program_with_a_compile_error_exits_with_status_2() {
    let scratch = Scratch::new();
    scratch.file("tool.muga", REASSIGNS_A_LET);
    let run = scratch.muga(&["run", "tool.muga"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert!(
        run.err.starts_with("error[E012]: `count` is reassigned"),
        "{}",
        run.err
    );
    assert!(run.err.contains("  --> tool.muga:3:3\n"), "{}", run.err);
    assert!(
        run.err
            .contains("  fix: declare it as `let mut count = 0` on line 2\n"),
        "{}",
        run.err
    );
}

#[test]
fn a_source_file_that_is_not_utf8_does_not_start() {
    let scratch = Scratch::new();
    std::fs::write(scratch.path("bytes.muga"), [0xff, 0xfe]).expect("the file is written");
    let run = scratch.muga(&["run", "bytes.muga"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.err, "muga: `bytes.muga` is not valid UTF-8\n");
}

#[test]
fn a_function_that_calls_itself_without_an_end_stops_with_status_3() {
    let scratch = Scratch::new();
    scratch.file(
        "forever.muga",
        "\
fn forever(n: Int): Int {
  forever(n + 1) + 1
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"start\")
  out.println(\"${forever(0)}\")
  Ok(unit)
}
",
    );
    let run = scratch.muga(&["run", "forever.muga"]);
    assert_eq!(run.status, Some(3), "{}", run.err);
    assert_eq!(run.out, "start\n");
    assert!(
        run.err.contains("the calls are nested too deeply"),
        "{}",
        run.err
    );
    assert!(
        run.err.ends_with("  main at forever.muga:7:18\n"),
        "{}",
        run.err
    );
}

#[test]
fn recursion_of_ordinary_depth_runs() {
    let scratch = Scratch::new();
    scratch.file(
        "sum.muga",
        "\
fn sum_to(n: Int): Int {
  if n == 0 {
    0
  } else {
    n + sum_to(n - 1)
  }
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${sum_to(5000)}\")
  Ok(unit)
}
",
    );
    let run = scratch.muga(&["run", "sum.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "12502500\n");
}

/// D-31: an update of a value that nothing else holds does not copy it. With
/// a copy on every step, this program would move hundreds of gigabytes.
#[test]
fn updates_in_a_loop_do_not_copy_the_value_each_time() {
    let scratch = Scratch::new();
    scratch.file(
        "grow.muga",
        "\
fn main(out: Stdout): Result[Unit] {
  let mut text = \"\"
  let mut items = []
  let mut counts = {}
  for i in 0..200000 {
    text = \"${text}x\"
    items = items.push(i)
    counts = counts.set(i, counts.get(i - 1).or(0) + 1)
  }
  out.println(\"${text.chars().len()} ${items.len()} ${counts.get(199999).or(0)}\")
  Ok(unit)
}
",
    );
    let started = Instant::now();
    let run = scratch.muga(&["run", "grow.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "200000 200000 200000\n");
    assert!(
        started.elapsed() < Duration::from_secs(60),
        "{:?}",
        started.elapsed()
    );
}

/// D-37 and D-42: when the reader closes the pipe, as in `tool | head -1`,
/// the program ends quietly, with status 0.
#[test]
fn a_program_ends_quietly_when_the_reader_closes_the_pipe() {
    let scratch = Scratch::new();
    scratch.file(
        "endless.muga",
        "\
fn main(out: Stdout): Result[Unit] {
  while true {
    out.println(\"line\")
  }
  Ok(unit)
}
",
    );
    let mut child = support::muga(&scratch.path(""), &["run", "endless.muga"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("muga starts");
    let stdout = child.stdout.take().expect("standard output is a pipe");
    let mut first = String::new();
    BufReader::new(stdout)
        .read_line(&mut first)
        .expect("the first line is read");
    assert_eq!(first, "line\n");
    // The reader is dropped here, which closes the pipe.

    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child can be waited for") {
            break status;
        }
        if Instant::now() > deadline {
            child.kill().expect("the child is stopped");
            panic!("the program went on after the pipe was closed");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let output = child.wait_with_output().expect("the child has ended");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(status.code(), Some(0));
}

#[test]
fn check_is_quiet_about_a_correct_file() {
    let scratch = Scratch::new();
    scratch.file("hello.muga", HELLO);
    let run = scratch.muga(&["check", "hello.muga"]);
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, "");
    assert_eq!(run.err, "");
}

#[test]
fn check_reports_diagnostics_without_running() {
    let scratch = Scratch::new();
    scratch.file("tool.muga", REASSIGNS_A_LET);
    let run = scratch.muga(&["check", "tool.muga"]);
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(run.err.starts_with("error[E012]: "), "{}", run.err);
}

#[test]
fn check_goes_through_a_directory_in_path_order() {
    let scratch = Scratch::new();
    scratch.file("src/b.muga", REASSIGNS_A_LET);
    scratch.file("src/a/deep.muga", "fn double(n: Int): Int {\n  n * 2;\n}\n");
    scratch.file("src/ok.muga", HELLO);
    scratch.file("src/notes.txt", "not a program\n");
    let run = scratch.muga(&["check", "src"]);
    assert_eq!(run.status, Some(1));
    let deep = run
        .err
        .find("src/a/deep.muga:2:8")
        .expect("the first file is reported");
    let b = run
        .err
        .find("src/b.muga:3:3")
        .expect("the second file is reported");
    assert!(deep < b, "{}", run.err);
    assert!(!run.err.contains("ok.muga"), "{}", run.err);
    assert!(!run.err.contains("notes.txt"), "{}", run.err);
}

#[test]
fn check_needs_a_path_that_holds_a_program() {
    let scratch = Scratch::new();
    scratch.dir("empty");
    let run = scratch.muga(&["check", "empty"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.err, "muga: no `.muga` file under `empty`\n");

    let run = scratch.muga(&["check", "missing.muga"]);
    assert_eq!(run.status, Some(2));
    assert!(
        run.err.starts_with("muga: cannot read `missing.muga`: "),
        "{}",
        run.err
    );

    let run = scratch.muga(&["check"]);
    assert_eq!(run.status, Some(2));
}

#[test]
fn check_does_not_need_a_main_or_grants() {
    for task in [
        "01-count-lines-words",
        "02-csv-to-json",
        "05-git-log-authors",
    ] {
        let run = support::run(&mut support::muga(
            &support::task(task),
            &["check", "solution.muga"],
        ));
        assert_eq!(run.err, "", "{task}");
        assert_eq!(run.status, Some(0), "{task}");
    }
    let scratch = Scratch::new();
    scratch.file("library.muga", "fn double(n: Int): Int {\n  n * 2\n}\n");
    assert_eq!(scratch.muga(&["check", "library.muga"]).status, Some(0));
}
