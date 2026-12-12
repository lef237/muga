//! What `muga` prints when text of a program holds a character that steers
//! a terminal: an escape character, a carriage return, a backspace.
//!
//! A person reviews a program by reading what `muga check` says about it,
//! so that text must not hide a line of a report, or draw another line over
//! it. `muga check`, `muga run`, and `muga test` show a mark in place of
//! such a character in everything that they say themselves. What a running
//! program prints is its output, and it keeps its bytes
//! (`redesign/DEFAULTS.md`, O-69).

use crate::support::Scratch;

/// Erases the line, goes back to its start, and steps back over a
/// character. Muga has no escape for these, so a source file holds them as
/// they are.
const STEERS: &str = "\u{1b}[2K\r\u{8}";

/// The same text as `muga` shows it: a mark for each of the three.
const MARKED: &str = "\u{fffd}[2K\u{fffd}\u{fffd}";

/// Whether no character of the text moves the cursor of a terminal, apart
/// from the line break that ends each line.
fn steers_nothing(text: &str) -> bool {
    text.chars().all(|ch| ch == '\n' || !ch.is_control())
}

/// The lines that start at the left edge, where the lines of `muga` start.
fn at_the_edge(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with(' '))
        .collect()
}

const REASSIGNS_A_LET: &str = "\
fn main(out: Stdout): Result[Unit] {
  let count = 0
  count = count + 1
  out.println(\"${count}\")
  Ok(unit)
}
";

#[test]
fn check_shows_a_mark_in_a_line_of_the_source() {
    let scratch = Scratch::new();
    scratch.file(
        "tool.muga",
        &format!(
            "fn main(out: Stdout): Result[Unit] {{\n  out.println(\"a{STEERS}b${{missing}}\")\n  Ok(unit)\n}}\n"
        ),
    );
    let run = scratch.muga(&["check", "tool.muga"]);
    assert_eq!(run.out, "");
    // One mark stands for one character, so the marker is still under the
    // name that the diagnostic is about.
    assert_eq!(
        run.err,
        format!(
            "\
error[E030]: `missing` is not declared
  --> tool.muga:2:26
   |
 2 |   out.println(\"a{MARKED}b${{missing}}\")
   |                          ^^^^^^^
"
        )
    );
    assert_eq!(run.status, Some(1));
}

#[test]
fn check_shows_a_mark_in_a_fix_that_quotes_the_source() {
    let scratch = Scratch::new();
    scratch.file(
        "tool.muga",
        &format!(
            "fn main(out: Stdout, args: Args): Result[Unit] {{\n  let name = args.list()[0]\n  out.println(\"a{STEERS}b\" + name)\n  Ok(unit)\n}}\n"
        ),
    );
    let run = scratch.muga(&["check", "tool.muga"]);
    assert_eq!(run.out, "");
    assert_eq!(
        run.err,
        format!(
            "\
error[E027]: `+` adds numbers, and it does not join strings
  --> tool.muga:3:15
   |
 3 |   out.println(\"a{MARKED}b\" + name)
   |               ^^^^^^^^^^^^^^^^^
  fix: write `\"a{MARKED}b${{name}}\"`
"
        )
    );
    assert_eq!(run.status, Some(1));
}

/// A program that fails with the path that it was given.
const SHOW: &str = "\
fn main(args: Args, files: ReadFiles, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: show <file>\")?
  out.println(files.read(path).context(\"cannot show the file\")?)
  Ok(unit)
}
";

#[test]
fn run_shows_a_mark_in_a_message_that_holds_an_argument() {
    let scratch = Scratch::new();
    scratch.file("show.muga", SHOW);
    let path = format!("no{STEERS}such\nerror: forged");
    let run = scratch.muga(&["run", "show.muga", "--read", ".", "--", &path]);
    assert_eq!(run.out, "");
    // The line break of the path stays, and the line after it is moved in:
    // it does not stand where a line of `muga` stands.
    assert_eq!(
        run.err,
        format!(
            "\
error: cannot show the file
  caused by: cannot read `no{MARKED}such
  error: forged`: it does not exist
  kind: NotFound
"
        )
    );
    assert_eq!(at_the_edge(&run.err), vec!["error: cannot show the file"]);
    assert_eq!(run.status, Some(1));
}

#[test]
fn run_shows_a_mark_in_a_message_that_holds_text_of_a_file() {
    let scratch = Scratch::new();
    scratch.file(
        "strict.muga",
        "\
fn main(args: Args, files: ReadFiles): Result[Unit] {
  let path = args.list().get(0).or_err(\"usage: strict <file>\")?
  let text = files.read(path)?
  Err(error(\"unexpected text: ${text.trim()}\"))
}
",
    );
    scratch.file(
        "notes.txt",
        &format!("one{STEERS}two\tthree\nerror[E001]: forged\n"),
    );
    let run = scratch.muga(&["run", "strict.muga", "--read", ".", "--", "notes.txt"]);
    assert_eq!(run.out, "");
    // A tab stays in a message: it is ordinary in the text of a file.
    assert_eq!(
        run.err,
        format!("error: unexpected text: one{MARKED}two\tthree\n  error[E001]: forged\n")
    );
    assert_eq!(run.status, Some(1));
}

#[test]
fn run_shows_a_mark_in_the_report_of_a_stop() {
    let scratch = Scratch::new();
    scratch.file(
        "third.muga",
        &format!(
            "fn third(items: List[Int]): Int {{\n  items[2] // {STEERS}fine\n}}\n\nfn main(out: Stdout): Result[Unit] {{\n  out.println(\"${{third([1, 2])}}\")\n  Ok(unit)\n}}\n"
        ),
    );
    let run = scratch.muga(&["run", "third.muga"]);
    assert_eq!(run.out, "");
    assert_eq!(
        run.err,
        format!(
            "\
error: the program stopped: the index 2 is out of range: the list has 2 elements
  --> third.muga:2:3
   |
 2 |   items[2] // {MARKED}fine
   |   ^^^^^^^^
call stack:
  third at third.muga:2:3
  main at third.muga:6:18
"
        )
    );
    assert_eq!(run.status, Some(3));
}

/// The name of a file can hold any character but `/` and the one that ends
/// a text, on the systems that the tests run on.
#[test]
fn the_name_of_a_file_is_shown_with_marks() {
    let scratch = Scratch::new();
    let steers = format!("src/to{STEERS}ol.muga");
    let breaks = "src/a\nerror[E001]: forged.muga";
    scratch.file(&steers, REASSIGNS_A_LET);
    scratch.file(breaks, REASSIGNS_A_LET);

    // `muga check` finds the names itself.
    let run = scratch.muga(&["check", "src"]);
    assert_eq!(run.out, "");
    assert!(steers_nothing(&run.err), "{:?}", run.err);
    assert!(
        run.err
            .contains("\n  --> src/a\u{fffd}error[E001]: forged.muga:3:3\n"),
        "{}",
        run.err
    );
    assert!(
        run.err
            .contains(&format!("\n  --> src/to{MARKED}ol.muga:3:3\n")),
        "{}",
        run.err
    );
    // The name with a line break started no line.
    assert_eq!(
        at_the_edge(&run.err),
        vec!["error[E012]: `count` is reassigned, but it was declared with `let`"; 2]
    );
    assert_eq!(run.status, Some(1));

    // A name on the command line is shown in the same way, also when
    // nothing has that name.
    let run = scratch.muga(&["check", &steers]);
    assert!(steers_nothing(&run.err), "{:?}", run.err);
    assert!(
        run.err
            .contains(&format!("\n  --> src/to{MARKED}ol.muga:3:3\n")),
        "{}",
        run.err
    );
    let run = scratch.muga(&["check", "src/no\nmuga: forged"]);
    assert!(
        run.err
            .starts_with("muga: cannot read `src/no\u{fffd}muga: forged`: "),
        "{}",
        run.err
    );
    assert_eq!(run.err.matches('\n').count(), 1, "{:?}", run.err);
    assert_eq!(run.status, Some(2));
}

#[test]
fn the_three_commands_show_the_name_of_a_file_in_one_way() {
    let scratch = Scratch::new();
    let name = format!("to{STEERS}ol\n.muga");
    let shown = format!("to{MARKED}ol\u{fffd}.muga");
    scratch.file(
        &name,
        "\
fn third(items: List[Int]): Int {
  items[2]
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"${third([1, 2])}\")
  Ok(unit)
}

test \"takes the third\" {
  assert_eq(third([1, 2, 3]), 3)
}

test \"takes too much\" {
  assert_eq(third([1, 2]), 3)
}
",
    );
    let run = scratch.muga(&["check", &name]);
    assert_eq!(
        (run.status, run.out.as_str(), run.err.as_str()),
        (Some(0), "", "")
    );

    let run = scratch.muga(&["run", &name]);
    assert_eq!(run.out, "");
    assert!(steers_nothing(&run.err), "{:?}", run.err);
    assert!(
        run.err.ends_with(&format!(
            "call stack:\n  third at {shown}:2:3\n  main at {shown}:6:18\n"
        )),
        "{}",
        run.err
    );
    assert_eq!(run.status, Some(3));

    let run = scratch.muga(&["test", &name]);
    assert_eq!(run.err, "");
    assert!(steers_nothing(&run.out), "{:?}", run.out);
    assert_eq!(
        at_the_edge(&run.out),
        vec![
            format!("ok      {shown}: takes the third"),
            format!("FAILED  {shown}: takes too much"),
            "error: the test stopped: the index 2 is out of range: the list has 2 elements"
                .to_string(),
            "call stack:".to_string(),
            "2 tests: 1 passed, 1 failed".to_string(),
        ]
    );
    assert_eq!(run.status, Some(1));
}

/// One file with a compile error on a line that steers a terminal: the
/// three commands say the same about it.
#[test]
fn the_three_commands_show_a_diagnostic_in_one_way() {
    let scratch = Scratch::new();
    scratch.file(
        "tool.muga",
        &format!(
            "fn main(out: Stdout): Result[Unit] {{\n  out.println(\"a{STEERS}b${{missing}}\")\n  Ok(unit)\n}}\n"
        ),
    );
    let check = scratch.muga(&["check", "tool.muga"]);
    let run = scratch.muga(&["run", "tool.muga"]);
    let test = scratch.muga(&["test", "tool.muga"]);
    assert!(check.err.contains(MARKED), "{}", check.err);
    assert!(steers_nothing(&check.err), "{:?}", check.err);
    assert_eq!(run.err, check.err);
    assert_eq!(test.err, check.err);
    assert_eq!(
        (check.status, run.status, test.status),
        (Some(1), Some(2), Some(1))
    );
}

/// What a program prints through `Stdout` and `Stderr` is its output, and
/// `muga run` passes it on byte for byte.
#[test]
fn the_output_of_a_program_keeps_its_bytes() {
    let scratch = Scratch::new();
    scratch.file(
        "prints.muga",
        &format!(
            "fn main(out: Stdout, err: Stderr, args: Args): Result[Unit] {{\n  out.println(\"a{STEERS}b\\tc\")\n  err.println(\"d{STEERS}e\")\n  out.println(args.list()[0])\n  Ok(unit)\n}}\n"
        ),
    );
    let argument = format!("f{STEERS}\u{7}\u{9b}g");
    let run = scratch.muga(&["run", "prints.muga", "--", &argument]);
    assert_eq!(run.out, format!("a{STEERS}b\tc\n{argument}\n"));
    assert_eq!(run.err, format!("d{STEERS}e\n"));
    assert_eq!(run.status, Some(0));
}

/// One run shows both sides: the program prints a text as it is, and
/// `muga` reports the same text with marks.
#[test]
fn a_text_is_printed_as_it_is_and_reported_with_marks() {
    let scratch = Scratch::new();
    scratch.file(
        "both.muga",
        &format!(
            "fn main(out: Stdout): Result[Unit] {{\n  let text = \"a{STEERS}b\"\n  out.println(text)\n  Err(error(text))\n}}\n"
        ),
    );
    let run = scratch.muga(&["run", "both.muga"]);
    assert_eq!(run.out, format!("a{STEERS}b\n"));
    assert_eq!(run.err, format!("error: a{MARKED}b\n"));
    assert_eq!(run.status, Some(1));
}

#[test]
fn a_word_of_the_command_line_is_repeated_in_one_line_with_marks() {
    let scratch = Scratch::new();
    scratch.file("tool.muga", REASSIGNS_A_LET);
    let command = format!("bui{STEERS}ld\nmuga: forged");
    let option = format!("--fl{STEERS}ag\nmuga: forged");
    let variable = format!("HO{STEERS}ME=1\nmuga: forged");
    let cases: [(&[&str], String); 5] = [
        (
            &[&command],
            format!("muga: unknown command `bui{MARKED}ld\u{fffd}muga: forged`\n"),
        ),
        (
            &["run", "tool.muga", &option],
            format!("muga: `run` has no option `--fl{MARKED}ag\u{fffd}muga: forged`; "),
        ),
        (
            &["run", "tool.muga", "--env", &variable],
            format!("muga: `--env HO{MARKED}ME=1\u{fffd}muga: forged`: "),
        ),
        (
            &["test", &option],
            format!("muga: `test` has no option `--fl{MARKED}ag\u{fffd}muga: forged`; "),
        ),
        (
            &["test", &command],
            format!("muga: cannot read `bui{MARKED}ld\u{fffd}muga: forged`: "),
        ),
    ];
    for (args, start) in cases {
        let run = scratch.muga(args);
        assert_eq!(run.out, "", "{args:?}");
        assert!(run.err.starts_with(&start), "{args:?}: {}", run.err);
        assert!(steers_nothing(&run.err), "{args:?}: {:?}", run.err);
        // Only `muga` starts a line: the message is one line, and the
        // usage follows an unknown command.
        let forged: Vec<&str> = run
            .err
            .lines()
            .skip(1)
            .filter(|line| line.starts_with("muga:"))
            .collect();
        assert!(forged.is_empty(), "{args:?}: {}", run.err);
        assert_eq!(run.status, Some(2), "{args:?}");
    }
}
