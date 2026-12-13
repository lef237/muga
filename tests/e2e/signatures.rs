//! Promise 2 for capabilities: the signature of a function names every
//! capability type that the function can use. So a record field holds no
//! capability (`redesign/SPEC.md`, section 10.1; D-72).

use crate::support::Scratch;

/// A record that bundles two capabilities. The signature of `report` names
/// `Tools`, and not what `report` may do.
const BUNDLED: &str = "\
record Tools { files: ReadFiles, out: Stdout }

fn report(tools: Tools, path: String): Result[Unit] {
  let text = tools.files.read(path)?
  tools.out.println(text)
  Ok(unit)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  let tools = Tools { files: files, out: out }
  report(tools, \"notes/a.txt\")
}
";

/// What `muga check` says about `BUNDLED`, in a file `tools.muga`.
const BUNDLED_DIAGNOSTICS: &str = "\
error[E059]: the field `files` of the record `Tools` has the type `ReadFiles`, which is a capability, and a record field cannot hold a capability
  --> tools.muga:1:23
   |
 1 | record Tools { files: ReadFiles, out: Stdout }
   |                       ^^^^^^^^^
  fix: a capability is passed as a parameter: remove the field, and give each function that uses it a parameter `files: ReadFiles`

error[E059]: the field `out` of the record `Tools` has the type `Stdout`, which is a capability, and a record field cannot hold a capability
  --> tools.muga:1:39
   |
 1 | record Tools { files: ReadFiles, out: Stdout }
   |                                       ^^^^^^
  fix: a capability is passed as a parameter: remove the field, and give each function that uses it a parameter `out: Stdout`
";

/// `BUNDLED` with the two fixes followed.
const PASSED: &str = "\
fn report(files: ReadFiles, out: Stdout, path: String): Result[Unit] {
  let text = files.read(path)?
  out.println(text)
  Ok(unit)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  report(files, out, \"notes/a.txt\")
}
";

fn scratch() -> Scratch {
    let scratch = Scratch::new();
    scratch.file("notes/a.txt", "the note");
    scratch
}

#[test]
fn a_record_that_bundles_capabilities_does_not_compile() {
    let scratch = scratch();
    scratch.file("tools.muga", BUNDLED);

    let check = scratch.muga(&["check", "tools.muga"]);
    assert_eq!(check.status, Some(1));
    assert_eq!(check.out, "");
    assert_eq!(check.err, BUNDLED_DIAGNOSTICS);

    // The program does not start, so it reads nothing and prints nothing.
    let run = scratch.muga(&["run", "tools.muga", "--read", "notes/"]);
    assert_eq!(run.status, Some(2));
    assert_eq!(run.out, "");
    assert_eq!(run.err, BUNDLED_DIAGNOSTICS);
}

#[test]
fn the_program_runs_when_the_capabilities_are_parameters() {
    let scratch = scratch();
    scratch.file("tools.muga", PASSED);

    let check = scratch.muga(&["check", "tools.muga"]);
    assert_eq!(check.err, "");
    assert_eq!(check.status, Some(0));

    let run = scratch.muga(&["run", "tools.muga", "--read", "notes/"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "the note\n");
    assert_eq!(run.status, Some(0));
}

/// A parameter may hold capabilities inside another type: the signature
/// names the type, as in `List[ReadFiles]`.
#[test]
fn a_function_takes_a_list_of_capabilities() {
    let scratch = scratch();
    scratch.file("drafts/b.txt", "the draft");
    scratch.file(
        "sources.muga",
        "\
fn read_first(sources: List[ReadFiles], path: String): Result[String] {
  let mut found = Err(error(\"no source has `${path}`\"))
  for files in sources {
    match files.read(path) {
      Ok(text) => return Ok(text),
      Err(e) => { found = Err(e) },
    }
  }
  found
}

fn write_copy(spare: Option[WriteFiles], path: String, text: String): Result[Unit] {
  match spare {
    Some(out_files) => out_files.write(path, text),
    None => Ok(unit),
  }
}

fn main(files: ReadFiles, out_files: WriteFiles, out: Stdout): Result[Unit] {
  let sources = [files.only(\"notes\"), files.only(\"drafts\")]
  let text = read_first(sources, \"drafts/b.txt\")?
  write_copy(Some(out_files), \"out/b.txt\", text)?
  write_copy(None, \"out/never.txt\", text)?
  out.println(text)
  Ok(unit)
}
",
    );
    scratch.dir("out");
    let run = scratch.muga(&["run", "sources.muga", "--read", ".", "--write", "out/"]);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "the draft\n");
    assert_eq!(run.status, Some(0));
    assert_eq!(scratch.read("out/b.txt").as_deref(), Some("the draft"));
    assert_eq!(scratch.read("out/never.txt"), None);
}

/// A capability inside the type of a field is held by the record as well,
/// and a function that takes the record could use it (the default of
/// O-70).
#[test]
fn a_capability_inside_the_type_of_a_field_does_not_compile() {
    let scratch = scratch();
    let cases = [
        (
            "List[ReadFiles]",
            "[files]",
            "sources.held[0].read(\"notes/a.txt\")",
        ),
        (
            "Option[ReadFiles]",
            "Some(files)",
            "sources.held.or_err(\"no source\")?.read(\"notes/a.txt\")",
        ),
        (
            "Map[String, ReadFiles]",
            "{\"notes\": files}",
            "sources.held.get(\"notes\").or_err(\"no source\")?.read(\"notes/a.txt\")",
        ),
        (
            "Result[ReadFiles]",
            "Ok(files)",
            "sources.held?.read(\"notes/a.txt\")",
        ),
        (
            "Map[String, List[ReadFiles]]",
            "{\"notes\": [files]}",
            "sources.held.get(\"notes\").or([])[0].read(\"notes/a.txt\")",
        ),
    ];
    for (written, value, read) in cases {
        let program = format!(
            "\
record Sources {{ held: {written} }}

fn first(sources: Sources): Result[String] {{
  {read}
}}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {{
  out.println(first(Sources {{ held: {value} }})?)
  Ok(unit)
}}
"
        );
        scratch.file("sources.muga", &program);
        let run = scratch.muga(&["run", "sources.muga", "--read", "notes/"]);
        assert_eq!(run.status, Some(2), "{written}: {}", run.err);
        assert_eq!(run.out, "", "{written}");
        let message = format!(
            "error[E059]: the field `held` of the record `Sources` has the type `{written}`, which holds the capability `ReadFiles`, and a record field cannot hold a capability\n"
        );
        assert!(run.err.starts_with(&message), "{written}: {}", run.err);
        let fix = format!(
            "  fix: a capability is passed as a parameter: remove the field, and give each function that uses it a parameter `held: {written}`\n"
        );
        assert!(run.err.ends_with(&fix), "{written}: {}", run.err);
        // The field is the only mistake of the program.
        assert_eq!(
            run.err.matches("error[E").count(),
            1,
            "{written}: {}",
            run.err
        );
    }
}

/// The rule has no exception for a test: a test passes its fakes as
/// arguments, as `main` passes the capabilities of a run (the default of
/// O-71).
#[test]
fn a_test_keeps_no_fake_in_a_record() {
    let scratch = Scratch::new();
    scratch.file(
        "world.muga",
        "\
record World { files: ReadFiles, out: Stdout }

fn show(world: World, path: String): Result[Unit] {
  world.out.println(world.files.read(path)?)
  Ok(unit)
}

test \"prints the file\" {
  let out = fake.stdout()
  let world = World { files: fake.read_files({\"a.txt\": \"one\"}), out: out }
  show(world, \"a.txt\")?
  assert_eq(fake.printed(out), \"one\\n\")
}
",
    );
    let run = scratch.muga(&["test", "world.muga"]);
    assert_eq!(run.status, Some(1), "{}", run.err);
    assert_eq!(run.err.matches("error[E").count(), 2, "{}", run.err);
    assert_eq!(run.err.matches("error[E059]").count(), 2, "{}", run.err);
    assert!(
        run.err
            .contains("the field `files` of the record `World` has the type `ReadFiles`"),
        "{}",
        run.err
    );
    assert!(
        run.err
            .contains("the field `out` of the record `World` has the type `Stdout`"),
        "{}",
        run.err
    );
    assert_eq!(
        run.out,
        "0 tests: 0 passed, 0 failed\n1 file has a compile error, and none of its tests ran\n"
    );

    scratch.file(
        "world.muga",
        "\
fn show(files: ReadFiles, out: Stdout, path: String): Result[Unit] {
  out.println(files.read(path)?)
  Ok(unit)
}

test \"prints the file\" {
  let out = fake.stdout()
  show(fake.read_files({\"a.txt\": \"one\"}), out, \"a.txt\")?
  assert_eq(fake.printed(out), \"one\\n\")
}
",
    );
    let run = scratch.muga(&["test", "world.muga"]);
    assert_eq!(run.err, "");
    assert_eq!(
        run.out,
        "ok      world.muga: prints the file\n1 test: 1 passed, 0 failed\n"
    );
    assert_eq!(run.status, Some(0));
}

/// A record is the only type of a program of v1 that could hold a
/// capability. A variant holds no data (D-57), and no program names a
/// function type or keeps a function in a variable (D-62). Each of the
/// three is a compile error, so none of them carries a capability past a
/// signature.
#[test]
fn nothing_else_that_a_program_declares_holds_a_capability() {
    let scratch = scratch();
    let cases = [
        (
            "\
enum Holder {
  With(ReadFiles),
  Empty,
}

fn main(out: Stdout): Result[Unit] {
  out.println(\"started\")
  Ok(unit)
}
",
            "this version of muga does not support a variant that holds a value yet",
        ),
        (
            "\
fn each(paths: List[String], show: fn(String): Unit): Unit {
  for path in paths {
    show(path)
  }
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  each([\"notes/a.txt\"], fn(path) { out.println(files.read(path).or(\"\")) })
  Ok(unit)
}
",
            "this version of muga does not support function types yet",
        ),
        (
            "\
fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  let show = fn(path) { out.println(files.read(path).or(\"\")) }
  show(\"notes/a.txt\")
  Ok(unit)
}
",
            "this version of muga does not support an anonymous function in a variable yet",
        ),
    ];
    for (program, message) in cases {
        scratch.file("holder.muga", program);
        let run = scratch.muga(&["run", "holder.muga", "--read", "notes/"]);
        assert_eq!(run.status, Some(2), "{program}: {}", run.err);
        assert_eq!(run.out, "", "{program}");
        assert!(run.err.contains("error[E008]"), "{program}: {}", run.err);
        assert!(run.err.contains(message), "{program}: {}", run.err);
    }
}
