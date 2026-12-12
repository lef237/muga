//! The programs in the guide (`redesign/GUIDE.md`). An agent learns the
//! language from them, so each one must pass `muga check`, and the tests
//! that the guide shows must pass under `muga test`. What the guide shows
//! of the output of a program must be what the program writes.

use std::fs;
use std::path::Path;

use crate::support::Scratch;

/// The text of every block that the guide marks as `muga`.
fn programs_of_the_guide() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("redesign/GUIDE.md");
    let guide = fs::read_to_string(path).expect("the guide exists");
    let mut programs = Vec::new();
    let mut program: Option<String> = None;
    for line in guide.lines() {
        match &mut program {
            None if line == "```muga" => program = Some(String::new()),
            None => {}
            Some(text) if line == "```" => {
                programs.push(std::mem::take(text));
                program = None;
            }
            Some(text) => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    assert!(
        program.is_none(),
        "the last block of the guide is not closed"
    );
    programs
}

#[test]
fn every_program_in_the_guide_passes_the_check() {
    let programs = programs_of_the_guide();
    assert!(!programs.is_empty(), "the guide has no `muga` block");
    let scratch = Scratch::new();
    for (index, program) in programs.iter().enumerate() {
        let name = format!("block{}.muga", index + 1);
        scratch.file(&name, program);
        let check = scratch.muga(&["check", &name]);
        assert_eq!(check.out, "", "{program}");
        assert_eq!(check.err, "", "{program}");
        assert_eq!(check.status, Some(0), "{program}");
    }
}

#[test]
fn every_test_in_the_guide_passes() {
    let scratch = Scratch::new();
    let mut with_tests = 0;
    for (index, program) in programs_of_the_guide().iter().enumerate() {
        let tests = program
            .lines()
            .filter(|line| line.starts_with("test \""))
            .count();
        if tests == 0 {
            continue;
        }
        with_tests += 1;
        let name = format!("block{}.muga", index + 1);
        scratch.file(&name, program);
        let run = scratch.muga(&["test", &name]);
        assert_eq!(run.err, "", "{program}");
        assert_eq!(run.status, Some(0), "{program}\n{}", run.out);
        let noun = if tests == 1 { "test" } else { "tests" };
        assert!(
            run.out
                .ends_with(&format!("\n{tests} {noun}: {tests} passed, 0 failed\n")),
            "{program}\n{}",
            run.out
        );
    }
    assert!(with_tests >= 2, "the guide shows no program with tests");
    // A test of the guide leaves nothing behind but the files of this
    // check.
    assert_eq!(scratch.files(".").len(), with_tests);
}

/// The report that the guide shows is what `muga test` prints for the
/// first program with tests, when the expected text of its first
/// `assert_eq` is cut short.
#[test]
fn the_report_in_the_guide_is_what_a_failed_test_prints() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("redesign/GUIDE.md");
    let guide = fs::read_to_string(path).expect("the guide exists");
    let report = guide
        .split("```text\n")
        .filter_map(|block| block.split_once("```\n").map(|(text, _)| text))
        .find(|text| text.starts_with("FAILED  "))
        .expect("the guide shows the report of a failed test");

    let programs = programs_of_the_guide();
    let program = programs
        .iter()
        .find(|program| program.contains("\ntest \""))
        .expect("the guide shows a program with tests");
    let whole = "\"2 notes/a.txt\\n1 notes/sub/b.txt\\n\")";
    assert!(program.contains(whole), "{program}");
    let scratch = Scratch::new();
    scratch.file(
        "count.muga",
        &program.replace(whole, "\"2 notes/a.txt\\n\")"),
    );
    let run = scratch.muga(&["test", "count.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, report);
    assert_eq!(run.status, Some(1));
}

/// The block of the guide that is marked as `text` and starts with `start`.
fn output_in_the_guide(start: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("redesign/GUIDE.md");
    let guide = fs::read_to_string(path).expect("the guide exists");
    let shown = guide
        .split("```text\n")
        .filter_map(|block| block.split_once("```\n").map(|(text, _)| text))
        .find(|text| text.starts_with(start));
    shown
        .expect("the guide shows the output of a failed run")
        .to_string()
}

/// The guide shows what two of its programs write to standard error for a
/// file that does not exist: the first program, whose `main` returns the
/// failure, and the program that goes on after a failure.
#[test]
fn the_errors_in_the_guide_are_what_its_programs_write() {
    let programs = programs_of_the_guide();
    let scratch = Scratch::new();
    scratch.file("notes/a.txt", "one\ntwo\n");
    let files = ["--read", "notes/", "--", "notes/a.txt", "notes/missing.txt"];

    scratch.file("long_lines.muga", &programs[0]);
    let run = scratch.muga(&[&["run", "long_lines.muga"], &files[..]].concat());
    assert_eq!(run.err, output_in_the_guide("error: cannot check "));
    assert_eq!(run.out, "");
    assert_eq!(run.status, Some(1));

    let count = programs
        .iter()
        .find(|program| program.contains("files could not be read"))
        .expect("the guide shows a program that goes on after a failure");
    scratch.file("count.muga", count);
    let run = scratch.muga(&[&["run", "count.muga"], &files[..]].concat());
    assert_eq!(
        run.err,
        output_in_the_guide("cannot read `notes/missing.txt`")
    );
    assert_eq!(run.out, "2 notes/a.txt\n");
    assert_eq!(run.status, Some(1));
}
