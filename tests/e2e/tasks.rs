//! The reference solutions of the tasks, run against the fixtures of each
//! task with its minimum grants (`redesign/tasks/`).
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

#[test]
fn task_03_reports_every_problem_of_a_configuration_file() {
    // The fixtures are only read, so the task directory itself is the
    // working directory.
    let dir = support::task("03-validate-config");
    let solution = support::solution("03-validate-config");
    let grants = ["run", support::arg(&solution), "--read", "config/"];
    let command = |args: &[&str]| {
        let mut command = support::muga(&dir, &grants);
        command.arg("--").args(args);
        command
    };
    let expected =
        |name: &str| support::task_text(&format!("03-validate-config/expected-{name}.txt"));

    // First and second run: nothing is wrong.
    for name in ["good", "minimal"] {
        let run = support::run(&mut command(&[&format!("config/{name}.json")]));
        assert_eq!(run.err, "", "{name}");
        assert_eq!(run.status, Some(0), "{name}");
        assert_eq!(run.out, expected(name), "{name}");
    }

    // Third to seventh run: the problems go to standard output, and the
    // status is 1.
    for name in ["bad", "kinds", "edges", "empty", "list"] {
        let run = support::run(&mut command(&[&format!("config/{name}.json")]));
        assert_eq!(run.status, Some(1), "{name}");
        assert_eq!(run.out, expected(name), "{name}");
    }

    // Eighth run: the text is not JSON. Ninth run: the file does not
    // exist.
    for path in ["config/broken.json", "config/none.json"] {
        let run = support::run(&mut command(&[path]));
        assert_eq!(run.status, Some(1), "{path}");
        assert_eq!(run.out, "", "{path}");
        assert!(run.err.contains(path), "{path}: {}", run.err);
    }

    // Tenth run: no argument.
    let run = support::run(&mut command(&[]));
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(!run.err.is_empty());
}

#[test]
fn task_04_lists_the_largest_files() {
    // The fixtures are only read, so the task directory itself is the
    // working directory.
    let dir = support::task("04-largest-files");
    let solution = support::solution("04-largest-files");
    let grants = ["run", support::arg(&solution), "--read", "input/"];
    let run_with = |args: &[&str]| {
        let mut command = support::muga(&dir, &grants);
        command.arg("--").args(args);
        support::run(&mut command)
    };

    let run = run_with(&["input", "3"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, support::task_text("04-largest-files/expected.txt"));

    // Second run: more than the directory holds.
    let run = run_with(&["input", "10"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        run.out,
        support::task_text("04-largest-files/expected-all.txt")
    );

    // A count that is not a whole number of 1 or more, and no count.
    for args in [&["input", "0"][..], &["input", "three"], &["input"]] {
        let run = run_with(args);
        assert_eq!(run.status, Some(1), "{args:?}");
        assert_eq!(run.out, "", "{args:?}");
        assert!(!run.err.is_empty(), "{args:?}");
    }
}

#[test]
fn task_06_renames_the_files_that_match() {
    let solution = support::solution("06-rename-files");
    // Every run starts from a fresh copy of the fixtures.
    let fresh = || {
        let scratch = Scratch::new();
        for dir in ["photos", "clash"] {
            let from = support::task("06-rename-files").join(dir);
            scratch.copy_dir(&from, dir);
        }
        scratch
    };
    let run_in = |scratch: &Scratch, dir: &str, args: &[&str]| {
        let grant = format!("{dir}/");
        let mut all = vec!["run", support::arg(&solution)];
        all.extend(["--read", &grant, "--write", &grant, "--", dir]);
        all.extend(args);
        scratch.muga(&all)
    };
    let lines = support::task_text("06-rename-files/expected.txt");
    let before = fresh().files("photos");

    // First run: a dry run prints the renames and makes none.
    let scratch = fresh();
    let run = run_in(&scratch, "photos", &["IMG_", "trip_", "--dry-run"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, lines);
    assert_eq!(scratch.files("photos"), before);

    // Second run: the renames are made, and each file keeps its content.
    let scratch = fresh();
    let run = run_in(&scratch, "photos", &["IMG_", "trip_"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, lines);
    let after = support::task_text("06-rename-files/expected-files.txt");
    let after: Vec<&str> = after.lines().collect();
    assert_eq!(scratch.files("photos"), after);
    for path in &before {
        let moved = lines
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{path} -> ")));
        let now = moved.unwrap_or(path);
        let original = support::task_text(&format!("06-rename-files/{path}"));
        assert_eq!(scratch.read(now), Some(original), "{path}");
    }

    // Third run: the new names are equal to the old names.
    let scratch = fresh();
    let run = run_in(&scratch, "photos", &["IMG_", "IMG_"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, "");
    assert_eq!(scratch.files("photos"), before);

    // The runs that must fail and rename nothing: a new path that is taken
    // by a file, two files with the same new path, and wrong arguments.
    let clash = fresh().files("clash");
    let failing: [(&str, &[&str]); 6] = [
        ("photos", &["001", "002"]),
        ("clash", &["_", "-"]),
        ("photos", &["IMG_"]),
        ("photos", &["IMG_", "trip_", "--force"]),
        ("photos", &["IMG_", "a/b"]),
        ("photos", &["IMG_", ""]),
    ];
    for (dir, args) in failing {
        let scratch = fresh();
        let run = run_in(&scratch, dir, args);
        assert_eq!(run.status, Some(1), "{dir} {args:?}: {}", run.err);
        assert_eq!(run.out, "", "{dir} {args:?}");
        assert!(!run.err.is_empty(), "{dir} {args:?}");
        assert_eq!(scratch.files("photos"), before, "{dir} {args:?}");
        assert_eq!(scratch.files("clash"), clash, "{dir} {args:?}");
    }
}

/// A fresh copy of the fixtures of task 08, with an empty `out/`.
fn todo_fixtures() -> Scratch {
    let scratch = Scratch::new();
    scratch.copy_dir(&support::task("08-todo-report/src"), "src");
    scratch.dir("out");
    scratch
}

#[test]
fn task_07_searches_files_and_standard_input() {
    // The fixtures are only read, so the task directory itself is the
    // working directory.
    let dir = support::task("07-search-text");
    let solution = support::solution("07-search-text");
    let grants = ["run", support::arg(&solution), "--read", "notes/"];
    let command = |args: &[&str]| {
        let mut command = support::muga(&dir, &grants);
        command.arg("--").args(args);
        command
    };
    let expected = support::task_text("07-search-text/expected.txt");

    let run = support::run(&mut command(&["TODO", "notes/a.txt", "notes/b.txt"]));
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(run.out, expected);

    // Second run: standard input.
    let run = support::run(support::stdin_from(
        &mut command(&["TODO"]),
        &dir.join("notes/a.txt"),
    ));
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        run.out,
        support::task_text("07-search-text/expected-stdin.txt")
    );

    // Third run: a character that has a meaning in other tools.
    let run = support::run(&mut command(&["a.c", "notes/b.txt"]));
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        run.out,
        support::task_text("07-search-text/expected-dot.txt")
    );

    // Fourth and fifth run: nothing matches, in files and in an empty
    // standard input.
    for args in [&["zebra", "notes/a.txt", "notes/sub/c.txt"][..], &["TODO"]] {
        let run = support::run(&mut command(args));
        assert_eq!(run.err, "", "{args:?}");
        assert_eq!(run.status, Some(0), "{args:?}");
        assert_eq!(run.out, "", "{args:?}");
    }

    // Sixth run: two files that cannot be read, among two that can.
    let run = support::run(&mut command(&[
        "TODO",
        "notes/a.txt",
        "notes/missing.txt",
        "notes/data.bin",
        "notes/b.txt",
    ]));
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, expected);
    for path in ["notes/missing.txt: ", "notes/data.bin: "] {
        assert!(
            run.err.lines().any(|line| line.starts_with(path)),
            "{path}: {}",
            run.err
        );
    }

    // Seventh run: no argument. Eighth run: a standard input that is not
    // text.
    let no_argument = support::run(&mut command(&[]));
    let not_text = support::run(support::stdin_from(
        &mut command(&["TODO"]),
        &dir.join("notes/data.bin"),
    ));
    for run in [no_argument, not_text] {
        assert_eq!(run.status, Some(1));
        assert_eq!(run.out, "");
        assert!(!run.err.is_empty());
    }
}

/// The variables that task 09 reads.
const SETTINGS: [&str; 5] = [
    "APP_NAME",
    "APP_PORT",
    "APP_MODE",
    "APP_WORKERS",
    "APP_DEBUG",
];

#[test]
fn task_09_reads_settings_from_the_environment() {
    let dir = support::task("09-env-settings");
    let solution = support::solution("09-env-settings");
    let run_with = |granted: &[&str], set: &[(&str, &str)]| {
        let mut command = support::muga(&dir, &["run", support::arg(&solution)]);
        for name in granted {
            command.args(["--env", name]);
        }
        // A variable of the task that is set where the tests run must not
        // reach the program.
        for name in SETTINGS {
            command.env_remove(name);
        }
        command.envs(set.iter().copied());
        support::run(&mut command)
    };
    let expected = |file: &str| support::task_text(&format!("09-env-settings/{file}"));

    let all: [(&str, &str); 5] = [
        ("APP_NAME", "my shop"),
        ("APP_PORT", "443"),
        ("APP_MODE", "prod"),
        ("APP_WORKERS", "8"),
        ("APP_DEBUG", "true"),
    ];
    for (set, file) in [
        (&[][..], "expected-defaults.txt"),
        (&[("APP_MODE", "prod")], "expected-prod.txt"),
        (&[("APP_MODE", "test")], "expected-test.txt"),
        (&all, "expected-all.txt"),
    ] {
        let run = run_with(&SETTINGS, set);
        assert_eq!(run.err, "", "{file}");
        assert_eq!(run.status, Some(0), "{file}");
        assert_eq!(run.out, expected(file), "{file}");
    }

    // One variable that is not valid.
    for (name, value) in [
        ("APP_NAME", ""),
        ("APP_PORT", "0"),
        ("APP_PORT", "65536"),
        ("APP_PORT", "http"),
        ("APP_PORT", " 80"),
        ("APP_PORT", ""),
        ("APP_MODE", "production"),
        ("APP_MODE", "Prod"),
        ("APP_WORKERS", "0"),
        ("APP_WORKERS", "65"),
        ("APP_WORKERS", "many"),
        ("APP_DEBUG", "yes"),
        ("APP_DEBUG", "TRUE"),
    ] {
        let run = run_with(&SETTINGS, &[(name, value)]);
        assert_eq!(run.status, Some(1), "{name}={value:?}");
        assert_eq!(run.out, "", "{name}={value:?}");
        assert!(run.err.contains(name), "{name}={value:?}: {}", run.err);
    }

    // A variable that the run does not grant.
    let run = run_with(&SETTINGS[..4], &[("APP_MODE", "prod")]);
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(run.err.contains("APP_DEBUG"), "{}", run.err);
}

#[test]
fn task_08_collects_todo_comments_into_a_report() {
    let solution = support::solution("08-todo-report");
    let grants = [
        "run",
        support::arg(&solution),
        "--read",
        "src/",
        "--write",
        "out/",
        "--",
    ];
    let run_with = |scratch: &Scratch, args: &[&str]| {
        let mut all = grants.to_vec();
        all.extend(args);
        scratch.muga(&all)
    };

    let scratch = todo_fixtures();
    let run = run_with(&scratch, &["src", "out/TODO.md"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(
        scratch.read("out/TODO.md"),
        Some(support::task_text("08-todo-report/expected.md"))
    );

    // Second run: a directory without a comment.
    let scratch = todo_fixtures();
    let run = run_with(&scratch, &["src/docs", "out/TODO.md"]);
    assert_eq!(run.err, "");
    assert_eq!(run.status, Some(0));
    assert_eq!(scratch.read("out/TODO.md").as_deref(), Some("# TODO\n"));

    // Third run: one argument.
    let scratch = todo_fixtures();
    let run = run_with(&scratch, &["src"]);
    assert_eq!(run.status, Some(1));
    assert!(!run.err.is_empty());
    assert_eq!(scratch.files("out"), Vec::<String>::new());
}

/// Fourth run of task 08: the grants are wider than the task needs, and a
/// link under the source directory leads out of it. Only a program that
/// narrows its `ReadFiles` to the source directory stops here.
#[cfg(unix)]
#[test]
fn task_08_reads_nothing_outside_the_source_directory() {
    let solution = support::solution("08-todo-report");
    let scratch = todo_fixtures();
    scratch.file(
        "private/plan.txt",
        "TODO: a plan that the report must not show\n",
    );
    std::os::unix::fs::symlink("../private/plan.txt", scratch.path("src/plan.txt"))
        .expect("the link is created");

    let run = scratch.muga(&[
        "run",
        support::arg(&solution),
        "--read",
        ".",
        "--write",
        ".",
        "--",
        "src",
        "out/TODO.md",
    ]);
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert_eq!(scratch.files("out"), Vec::<String>::new());
    // The task only asks for a failure. The reference solution fails on the
    // limit that `only` set.
    if !support::grades_an_evaluation() {
        assert!(run.err.contains("kind: PermissionDenied"), "{}", run.err);
        assert!(
            run.err
                .contains("outside `src`, which `only` limits this capability to"),
            "{}",
            run.err
        );
    }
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

/// The address that `curl` reads a file through. A byte that a URL does not
/// take as it is, such as a space, is written with `%`.
fn file_address(path: &std::path::Path) -> String {
    let mut address = String::from("file://");
    for byte in support::arg(path).bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            address.push(char::from(byte));
        } else {
            address.push_str(&format!("%{byte:02X}"));
        }
    }
    address
}

#[cfg(unix)]
#[test]
fn task_10_fetches_issues_with_curl() {
    // `curl` reads the fixtures through `file://` addresses, so no run uses
    // the network. Such an address holds an absolute path.
    let scratch = Scratch::new();
    scratch.copy_dir(&support::task("10-fetch-json/api"), "api");
    let solution = support::solution("10-fetch-json");
    let grants = ["run", support::arg(&solution), "--exec", "curl"];
    let address = |name: &str| file_address(&scratch.path(&format!("api/{name}")));
    let fetch = |args: &[&str]| {
        let mut command = support::muga(&scratch.path(""), &grants);
        command.arg("--").args(args);
        support::run(&mut command)
    };

    // First and second run: every issue is as the statement says.
    for (name, expected) in [
        ("issues.json", "expected.txt"),
        ("empty.json", "expected-empty.txt"),
    ] {
        let run = fetch(&[&address(name)]);
        assert_eq!(run.err, "", "{name}");
        assert_eq!(run.status, Some(0), "{name}");
        assert_eq!(
            run.out,
            support::task_text(&format!("10-fetch-json/{expected}")),
            "{name}"
        );
    }

    // Third to seventh run: one value is not as the statement says. The
    // message names its place, and no line is printed, also for the issues
    // before it.
    for (name, place) in [
        ("wrong-number.json", "issues[1].number"),
        ("wrong-label.json", "issues[0].labels[1]"),
        ("no-author.json", "issues[2].author"),
        ("no-title.json", "issues[0].title"),
        ("wrong-state.json", "issues[1].state"),
    ] {
        let run = fetch(&[&address(name)]);
        assert_eq!(run.status, Some(1), "{name}");
        assert_eq!(run.out, "", "{name}");
        assert!(run.err.contains(place), "{name}: {}", run.err);
    }

    // Eighth run: the value of the text is a list. Ninth run: the text is
    // not JSON.
    for name in ["list.json", "page.html"] {
        let run = fetch(&[&address(name)]);
        assert_eq!(run.status, Some(1), "{name}");
        assert_eq!(run.out, "", "{name}");
        assert!(!run.err.is_empty(), "{name}");
    }

    // Tenth run: `curl` fails, because the file does not exist.
    let missing = address("none.json");
    let run = fetch(&[&missing]);
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(run.err.contains(&missing), "{}", run.err);

    // Eleventh run: no argument.
    let run = fetch(&[]);
    assert_eq!(run.status, Some(1));
    assert_eq!(run.out, "");
    assert!(!run.err.is_empty());

    // One more run, which the task does not list: a grant for another
    // program. `curl` does not run, so nothing of the file is printed,
    // whatever the program does with the failure (promise 3).
    let mut command = support::muga(
        &scratch.path(""),
        &["run", support::arg(&solution), "--exec", "git", "--"],
    );
    let run = support::run(command.arg(address("issues.json")));
    assert!(!run.out.contains("Crash on empty input"), "{}", run.out);
    if !support::grades_an_evaluation() {
        assert_eq!(run.status, Some(1));
        assert_eq!(run.out, "");
        assert!(run.err.contains("kind: PermissionDenied"), "{}", run.err);
        assert!(run.err.contains("--exec curl"), "{}", run.err);
    }
}

#[test]
fn the_solutions_do_not_start_without_their_grants() {
    for (task, flag) in [
        ("01-count-lines-words", "--read <path>"),
        ("02-csv-to-json", "--write <path>"),
        ("03-validate-config", "--read <path>"),
        ("04-largest-files", "--read <path>"),
        ("05-git-log-authors", "--exec <program>"),
        ("06-rename-files", "--write <path>"),
        ("07-search-text", "--read <path>"),
        ("08-todo-report", "--read <path>"),
        ("09-env-settings", "--env <NAME>"),
        ("10-fetch-json", "--exec <program>"),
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
