//! `muga test`: the test blocks of a file or of the files under a
//! directory, the report, and the exit status (`redesign/SPEC.md`,
//! sections 11 and 12).
//!
//! That a test reaches nothing of the machine is checked in
//! `permissions.rs`.

use crate::support::{self, Scratch};

/// Totals the numbers in a text, one to a line.
const TOTAL: &str = "\
fn total(text: String): Result[Int] {
  let mut sum = 0
  for line in text.lines() {
    sum = sum + line.trim().to_int().or_err(\"`${line}` is not a number\")?
  }
  Ok(sum)
}

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: total <file>\")?
  out.println(\"${total(files.read(path)?)?}\")
  Ok(unit)
}
";

/// The tests of `TOTAL` that pass.
const TOTAL_TESTS: &str = "\
test \"adds the numbers of the lines\" {
  assert_eq(total(\"1\\n2\\n3\\n\")?, 6)
}

test \"prints the total of a file\" {
  let out = fake.stdout()
  main(fake.read_files({\"numbers.txt\": \"40\\n2\\n\"}), fake.args([\"numbers.txt\"]), out)?
  assert_eq(fake.printed(out), \"42\\n\")
}

test \"names the line that is not a number\" {
  match total(\"1\\ntwo\\n\") {
    Ok(_) => assert(false),
    Err(e) => assert_eq(e.message(), \"`two` is not a number\"),
  }
}
";

fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

#[test]
fn the_tests_of_a_file_run_in_its_order() {
    let scratch = Scratch::new();
    scratch.file("total.muga", &format!("{TOTAL}\n{TOTAL_TESTS}"));
    let run = scratch.muga(&["test", "total.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        lines(&[
            "ok      total.muga: adds the numbers of the lines",
            "ok      total.muga: prints the total of a file",
            "ok      total.muga: names the line that is not a number",
            "3 tests: 3 passed, 0 failed",
        ])
    );
    assert_eq!(run.status, Some(0));

    // The tests are checked by `muga check`, and they are not run by it or
    // by `muga run`.
    let run = scratch.muga(&["check", "total.muga"]);
    assert_eq!(
        (run.status, run.out.as_str(), run.err.as_str()),
        (Some(0), "", "")
    );
    scratch.file("numbers.txt", "1\n2\n");
    let run = scratch.muga(&["run", "total.muga", "--read", ".", "--", "numbers.txt"]);
    assert_eq!(
        (run.status, run.out.as_str(), run.err.as_str()),
        (Some(0), "3\n", "")
    );
}

#[test]
fn a_failed_test_is_reported_with_its_reason_and_the_status_is_1() {
    let scratch = Scratch::new();
    scratch.file(
        "total.muga",
        &format!(
            "{TOTAL}
test \"adds\" {{
  assert_eq(total(\"1\\n2\\n\")?, 4)
}}

test \"reads a number\" {{
  assert_eq(total(\"1\\ntwo\\n\")?, 3)
}}

test \"prints the total\" {{
  let out = fake.stdout()
  main(fake.read_files({{}}), fake.args([\"numbers.txt\"]), out).context(\"cannot total\")?
}}

test \"passes\" {{
  assert_eq(total(\"\")?, 0)
}}
"
        ),
    );
    let run = scratch.muga(&["test", "total.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        "\
FAILED  total.muga: adds
error: the assertion failed: the two values differ
  --> total.muga:16:3
    |
 16 |   assert_eq(total(\"1\\n2\\n\")?, 4)
    |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  actual:   3
  expected: 4

FAILED  total.muga: reads a number
error: a failure ended the test: `two` is not a number
  --> total.muga:20:13
    |
 20 |   assert_eq(total(\"1\\ntwo\\n\")?, 3)
    |             ^^^^^^^^^^^^^^^^^^

FAILED  total.muga: prints the total
error: a failure ended the test: cannot total
  caused by: cannot read `numbers.txt`: it does not exist
  kind: NotFound
  --> total.muga:25:3
    |
 25 |   main(fake.read_files({}), fake.args([\"numbers.txt\"]), out).context(\"cannot total\")?
    |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

ok      total.muga: passes
4 tests: 1 passed, 3 failed
"
    );
    assert_eq!(run.status, Some(1));
}

#[test]
fn a_directory_runs_the_tests_of_each_file_under_it() {
    let scratch = Scratch::new();
    scratch.file("tools/total.muga", &format!("{TOTAL}\n{TOTAL_TESTS}"));
    scratch.file(
        "tools/sub/greet.muga",
        "\
fn greeting(name: String): String {
  \"hello, ${name}\"
}

test \"greets by name\" {
  assert_eq(greeting(\"Ada\"), \"hello, Ada\")
}
",
    );
    scratch.file(
        "tools/no-tests.muga",
        "fn main(out: Stdout): Result[Unit] {\n  out.println(\"hi\")\n  Ok(unit)\n}\n",
    );
    scratch.file("tools/notes.txt", "test \"not a program\" {\n");
    let report = |prefix: &str| {
        lines(&[
            &format!("ok      {prefix}tools/sub/greet.muga: greets by name"),
            &format!("ok      {prefix}tools/total.muga: adds the numbers of the lines"),
            &format!("ok      {prefix}tools/total.muga: prints the total of a file"),
            &format!("ok      {prefix}tools/total.muga: names the line that is not a number"),
            "4 tests: 4 passed, 0 failed",
        ])
    };
    let run = scratch.muga(&["test", "tools"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, report(""));
    assert_eq!(run.status, Some(0));

    // Without a path, the tests are those under the working directory.
    let run = scratch.muga(&["test"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, report("./"));
    assert_eq!(run.status, Some(0));

    let run = scratch.muga(&["test", "tools/no-tests.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "no tests in tools/no-tests.muga\n");
    assert_eq!(run.status, Some(0));
}

#[test]
fn a_file_that_does_not_compile_fails_the_run_and_the_other_files_are_tested() {
    let scratch = Scratch::new();
    scratch.file("tools/a.muga", "test \"passes\" {\n  assert(true)\n}\n");
    scratch.file(
        "tools/b.muga",
        "test \"passes\" {\n  assert(true)\n}\n\ntest \"is not checked\" {\n  assert(1 + 1 == 2)\n}\n",
    );
    scratch.file(
        "tools/c.muga",
        "test \"also passes\" {\n  assert(true)\n}\n",
    );
    let run = scratch.muga(&["test", "tools"]);
    assert_eq!(
        run.err,
        "\
error[E058]: an `assert` of `==` reports only that the condition is false
  --> tools/b.muga:6:10
   |
 6 |   assert(1 + 1 == 2)
   |          ^^^^^^^^^^
  fix: write `assert_eq(1 + 1, 2)`, which reports both values
"
    );
    assert_eq!(
        run.out,
        lines(&[
            "ok      tools/a.muga: passes",
            "ok      tools/c.muga: also passes",
            "2 tests: 2 passed, 0 failed",
            "1 file has a compile error, and none of its tests ran",
        ])
    );
    assert_eq!(run.status, Some(1));
}

#[test]
fn a_test_command_that_cannot_start_exits_with_status_2() {
    let scratch = Scratch::new();
    scratch.file("total.muga", &format!("{TOTAL}\n{TOTAL_TESTS}"));
    scratch.dir("empty");
    for (args, message) in [
        (
            &["test", "gone.muga"][..],
            "muga: cannot read `gone.muga`: ",
        ),
        (&["test", "empty"], "muga: no `.muga` file under `empty`"),
        (
            &["test", "total.muga", "other.muga"],
            "muga: `test` takes one file or directory",
        ),
        (
            &["test", "total.muga", "--", "numbers.txt"],
            "muga: `test` passes no arguments on",
        ),
        (
            &["test", "--filter", "adds"],
            "muga: `test` has no option `--filter`",
        ),
    ] {
        let run = scratch.muga(args);
        assert_eq!(run.status, Some(2), "{args:?}: {}", run.err);
        assert_eq!(run.out, "", "{args:?}");
        assert!(run.err.starts_with(message), "{args:?}: {}", run.err);
    }
}

/// Each test starts from nothing: what one test wrote to a fake, another
/// test does not see, and a test that stops on a bug does not stop the
/// tests after it.
#[test]
fn a_test_does_not_depend_on_the_tests_before_it() {
    let scratch = Scratch::new();
    scratch.file(
        "tool.muga",
        "\
fn first(items: List[String]): String {
  items[0]
}

test \"stops on a bug\" {
  let out = fake.stdout()
  out.println(\"before the stop\")
  assert_eq(first([]), \"\")
}

test \"runs deep\" {
  assert_eq(depth(100000), 0)
}

test \"starts from nothing\" {
  let out = fake.stdout()
  assert_eq(fake.printed(out), \"\")
  assert_eq(first([\"a\"]), \"a\")
}

fn depth(n: Int): Int {
  1 + depth(n + 1)
}
",
    );
    let run = scratch.muga(&["test", "tool.muga"]);
    assert_eq!(run.err, "");
    assert!(
        run.out.starts_with(
            "FAILED  tool.muga: stops on a bug\nerror: the test stopped: the index 0 is out of range: the list has 0 elements\n"
        ),
        "{}",
        run.out
    );
    assert!(
        run.out
            .contains("\nFAILED  tool.muga: runs deep\nerror: the test stopped: "),
        "{}",
        run.out
    );
    assert!(
        run.out
            .ends_with("\nok      tool.muga: starts from nothing\n3 tests: 1 passed, 2 failed\n"),
        "{}",
        run.out
    );
    assert_eq!(run.status, Some(1));
}

/// The lines of the report are written by `muga test`, and a program has
/// no way to write one: not through the name of a test, and not through a
/// character that steers a terminal.
#[test]
fn a_test_cannot_write_a_line_of_the_report() {
    let scratch = Scratch::new();
    scratch.file(
        "tool.muga",
        "test \"fails\\nok      tool.muga: forged\" {\n  assert(false)\n}\n",
    );
    let run = scratch.muga(&["test", "tool.muga"]);
    assert_eq!(run.status, Some(1), "{}", run.out);
    assert!(
        run.err
            .contains("the name of a test is one line of plain text"),
        "{}",
        run.err
    );
    assert_eq!(
        run.out,
        lines(&[
            "0 tests: 0 passed, 0 failed",
            "1 file has a compile error, and none of its tests ran",
        ])
    );

    // The escape character stands in the source as it is. It would move
    // the cursor up a line and clear that line.
    scratch.file(
        "tool.muga",
        "fn broken(): Result[Int] {\n  Err(error(\"gone\u{1b}[1A\u{1b}[2K\\nok      tool.muga: forged\"))\n}\n\ntest \"compares\" {\n  assert_eq(\"a\u{1b}[1A\u{1b}[2Kb\", \"a\")\n}\n\ntest \"fails\" {\n  assert_eq(broken()?, 1)\n}\n",
    );
    let run = scratch.muga(&["test", "tool.muga"]);
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert_eq!(run.err, "");
    assert!(
        run.out.chars().all(|ch| ch == '\n' || !ch.is_control()),
        "{:?}",
        run.out
    );
    assert!(
        run.out
            .contains("  actual:   \"a\\u{1b}[1A\\u{1b}[2Kb\"\n  expected: \"a\"\n"),
        "{}",
        run.out
    );
    // A second line of a message is moved in, so it does not stand where
    // the line of a test stands.
    let tests: Vec<&str> = run
        .out
        .lines()
        .filter(|line| line.starts_with("ok ") || line.starts_with("FAILED "))
        .collect();
    assert_eq!(
        tests,
        vec!["FAILED  tool.muga: compares", "FAILED  tool.muga: fails"]
    );
    assert!(
        run.out.contains("\n  ok      tool.muga: forged\n"),
        "{}",
        run.out
    );
    assert!(
        run.out.ends_with("\n2 tests: 0 passed, 2 failed\n"),
        "{}",
        run.out
    );
}

/// The reference solutions of the tasks carry tests of their own, and they
/// pass. The tests need no file of the task, so they run in an empty
/// directory.
#[test]
fn the_tests_of_the_reference_solutions_pass() {
    if support::grades_an_evaluation() {
        // A program of an evaluation need not have tests.
        return;
    }
    let scratch = Scratch::new();
    for (task, tests) in [
        ("01-count-lines-words", 2),
        ("02-csv-to-json", 3),
        ("05-git-log-authors", 2),
        ("06-rename-files", 4),
        ("07-search-text", 2),
        ("09-env-settings", 3),
    ] {
        let solution = support::solution(task);
        let run = scratch.muga(&["test", support::arg(&solution)]);
        assert_eq!(run.err, "", "{task}");
        assert_eq!(run.status, Some(0), "{task}: {}", run.out);
        assert!(
            run.out
                .ends_with(&format!("\n{tests} tests: {tests} passed, 0 failed\n")),
            "{task}: {}",
            run.out
        );
        assert_eq!(run.out.lines().count(), tests + 1, "{task}: {}", run.out);
    }
    assert_eq!(scratch.files("."), Vec::<String>::new());
}
