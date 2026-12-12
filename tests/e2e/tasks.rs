//! The reference solutions of the slice tasks, run against the fixtures of
//! each task with its minimum grants (`redesign/tasks/`).
//!
//! With `MUGA_SOLUTIONS` set, the same checks grade the programs that an
//! agent wrote in an evaluation (`support::solution`).

use crate::json;
use crate::support::{self, Scratch};

#[test]
fn task_01_counts_lines_and_words() {
    // The fixtures are only read, so the task directory itself is the
    // working directory.
    let dir = support::task("01-count-lines-words");
    let solution = support::solution("01-count-lines-words");
    let grants = ["run", support::arg(&solution), "--read", "input/"];

    let run = support::run(support::muga(&dir, &grants).args(["--", "input"]));
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        run.out,
        support::task_text("01-count-lines-words/expected.txt")
    );

    // Second run: no argument.
    let run = support::run(&mut support::muga(&dir, &grants));
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(!run.err.is_empty());
}

#[test]
fn task_02_converts_csv_to_json() {
    let solution = support::solution("02-csv-to-json");
    let scratch = Scratch::new();
    for file in ["people.csv", "bad.csv"] {
        let from = support::task("02-csv-to-json/input").join(file);
        scratch.copy(&from, &format!("input/{file}"));
    }
    scratch.dir("output");
    let grants = [
        "run",
        support::arg(&solution),
        "--read",
        "input/",
        "--write",
        "output/",
    ];
    let run_with = |csv: &str| {
        let mut args = grants.to_vec();
        args.extend(["--", csv, "output/people.json"]);
        scratch.muga(&args)
    };

    // Second run first, while the output directory is still empty: a row
    // with the wrong number of fields.
    let run = run_with("input/bad.csv");
    assert_eq!(run.status, Some(1));
    assert!(run.err.contains("line 3"), "{}", run.err);
    assert_eq!(scratch.read("output/people.json"), None);

    let run = run_with("input/people.csv");
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    let written = scratch
        .read("output/people.json")
        .expect("the output file is written");
    let expected = support::task_text("02-csv-to-json/expected.json");
    let expected = json::parse(&expected);
    assert!(expected.is_some());
    assert_eq!(json::parse(&written), expected, "{written}");
}

/// `git` reads the configuration of the person who runs the tests unless it
/// is told not to. The fixture and the solution must not depend on it.
#[cfg(unix)]
fn without_git_configuration(command: &mut std::process::Command) -> &mut std::process::Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
}

#[cfg(unix)]
#[test]
fn task_05_summarizes_the_git_log_by_author() {
    use std::process::Command;

    let solution = support::solution("05-git-log-authors");
    let scratch = Scratch::new();
    let setup = support::task("05-git-log-authors/setup.sh");
    let repository = scratch.path("repository");
    let made = support::run(without_git_configuration(
        Command::new("sh").arg(&setup).arg(&repository),
    ));
    assert_eq!(made.status, Some(0), "{}", made.err);
    let args = ["run", support::arg(&solution), "--exec", "git"];

    let run = support::run(without_git_configuration(&mut support::muga(
        &repository,
        &args,
    )));
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        run.out,
        support::task_text("05-git-log-authors/expected.txt")
    );

    // Second run: an empty directory that is not a repository. `git` also
    // searches the directories above, so the search is stopped at the
    // scratch directory.
    scratch.dir("empty");
    let run = support::run(
        without_git_configuration(&mut support::muga(&scratch.path("empty"), &args))
            .env("GIT_CEILING_DIRECTORIES", scratch.path("")),
    );
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(!run.err.is_empty());
    // The task only asks for a message. The reference solution says what
    // it could not do, before what `git` reported.
    if !support::grades_an_evaluation() {
        assert!(
            run.err.starts_with("error: cannot read the git log\n"),
            "{}",
            run.err
        );
    }
}

#[test]
fn the_solutions_do_not_start_without_their_grants() {
    for (task, flag) in [
        ("01-count-lines-words", "--read <path>"),
        ("02-csv-to-json", "--write <path>"),
        ("05-git-log-authors", "--exec <program>"),
    ] {
        let run = support::run(&mut support::muga(
            &support::task(task),
            &["run", "solution.muga"],
        ));
        assert_eq!(run.status, Some(2), "{task}");
        assert_eq!(run.out, "", "{task}");
        assert!(run.err.contains(flag), "{task}: {}", run.err);
    }
}
