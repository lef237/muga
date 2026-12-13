# Muga Redesign Plan

This file is the working checklist for the redesign. It replaces the
ROADMAP.md of the legacy implementation for all new work.

The order follows D-28: a slice of three tasks runs end to end first, and the
open questions are settled in batches.

## Resume Cursor

Update this section at the end of every working session.

- [ ] **NOW:** The time after v1. The parts that wait for it are listed
  in SPEC.md under "After v1" (D-62), and fourteen open questions wait
  with them. Nothing of it is planned yet, and the maintainer decides
  what comes first.
- [ ] **NEXT:** Not planned. One item of an earlier step is still open:
  where the redesign documents live in the end (step 3).
- Last updated: 2026-12-13.
  - Version 0.7.0 is the first release of the redesign, under the tag
    `v0.7.0`. The maintainer chose the number, which settles O-19, and
    did not take the default of RELEASING.md, `0.6.1` (D-74). The
    definition of done in VISION.md is met: ten of ten tasks are solved
    in each of the two runs. `Cargo.toml` no longer sets
    `publish = false`. What the release did is under
    [Step 8](#step-8-evaluation-and-release).
  - The maintainer accepted the two defaults that the implementation of
    D-72 followed, each as it was proposed (D-73): the rule covers the
    whole type of a field, as in `List[ReadFiles]`, and it has no
    exception for a record that only a test builds. Nothing of the
    implementation changed with it.
  - The maintainer decided O-27, and chose the option that was not the
    default: in v1 a record field holds no capability (D-72). A record
    with such a field is a compile error, `E059`, whose fix says to pass
    the capability as a parameter. `tests/e2e/signatures.rs` checks it
    through the binary. The release gate passes.
  - The reference solutions and the sixty programs of the two runs were
    graded again with the build that has the rule. All of them pass as
    before, and each record of a run says so.
  - The guide is not changed. No sentence and no program of it became
    false, and it does not state the rule. So the guide of the release is
    still the guide of the second run.
  - The guide has its nine additions, and the suite ran again on it
    (D-70). All thirty trials passed, twenty-nine with the first version,
    and no trial was void. Ten of ten tasks are solved with the guide of
    the release. The two guesses that cost a fix in the first run did not
    come again, and no version had a compile error. The record compares
    the two runs and says what is new, and nothing was changed after the
    run.
  - The maintainer decided on the proposal of the first run. The guide
    gets its nine additions, and the whole suite runs again on the
    changed guide, which is not the default that the record proposed
    (D-70). The language of v1 does not change: no operation is added,
    and a value of an enum is not compared with `==` (D-71).
  - The evaluation of step 8 ran on 2026-12-12, with Claude Sonnet 5.5
    (D-69). All thirty trials passed, twenty-seven with the first
    version, and no trial was void. One compile error appeared in the
    whole run, so the run says little about the diagnostics. No program
    called an operation that v1 lacks, none had a value that it did not
    need, and none wrote a top-level constant. No program declared an
    `enum`. The record holds what the agents found unclear and a
    proposal, and nothing of the guide, the diagnostics, the tasks, or
    the checks was changed.
  - Step 8 has started. The maintainer accepted the default of O-26 as it
    was proposed, and chose Claude Sonnet 5.5 as the model of the
    evaluation (D-69). No trial ran before that.
  - Step 7 is complete. The maintainer decided that `muga fmt` comes after
    v1 (D-67): no task needs it, and the programs of the evaluation are
    the material for its rules. The command says so, with status 2. O-12
    waits with it.
  - `muga check` and `muga run` no longer print a character that steers a
    terminal as it is. One rule holds for the three commands, in one place
    of `src/diagnostic.rs`, and what a program prints itself is passed on
    byte for byte. It followed the default of a new question, O-69, and
    the maintainer accepted that default as it was proposed (D-68). The
    release gate passes.
  - Fourteen questions are open. All of them wait for the time after v1,
    and O-72 and O-73 are new among them. None stays with the maintainer
    for a release: O-19 was the last (D-74). The implementation follows
    no default that is not settled.
  - `muga test` is built, which is the first part of step 7. A file may
    hold `test` blocks, and a test checks code that does I/O with fakes
    from the module `fake`. Six reference solutions carry tests, 16 in
    all, and they pass. The guide has a part on tests, and an end-to-end
    test runs the tests that it shows. The release gate passes.
  - The maintainer accepted the five defaults that it follows, each as it
    was proposed: the fakes and how they are spelled (D-63), what a `test`
    block is (D-64), what the assertions take (D-65), and the command
    (D-66). No settled decision had to change.
  - Step 6 is complete. The maintainer accepted the proposal for its last
    item as it was written, and it is recorded as D-62: what no task uses
    comes after v1, and what is implemented stays. Of the seventeen open
    questions, eleven wait for the time after v1, three are decided in
    step 7, and three stay with the maintainer (O-19, O-26, O-27).
  - SPEC.md says what v1 has in each section, and keeps the design for
    later in a short note. Its part "After v1" lists every such part.
  - Three diagnostics got a `fix:` line that shows the form of v1: a
    discarded result of `commands.run`, a top-level constant, and a `self`
    function. Nothing else in `src/` changed.
  - All ten tasks are written and run. The release gate passes.
  - The maintainer accepted the three defaults that task 03 followed, each
    as it was proposed (D-58 to D-60), and decided that a program of v1 is
    one file, with modules after v1 (D-61).
  - Task 10 is finished as one file. Its sketch became the reference
    solution unchanged. The checks run its eleven cases with the real
    `curl` and `file://` addresses, and the guide has a part for JSON from
    a command. The implementation changed in one place: the diagnostic for
    `import config` has a `fix:` line.
  - The maintainer chose the type of a JSON value: a `Json` that only
    operations look into (D-56). Variants that hold data come after v1
    (D-57).
  - Task 03 is written and runs. It brought in `json.parse`, the type
    `Json`, and its five operations.
  - The third batch started with documents only. Task 03 got a statement,
    fixtures, and expected outputs, and its reference solution was sketched
    in the forms A and C. For task 03 the two cost the same: 127 lines
    each. They differ in what they add to Muga, and in task 10.
  - The maintainer accepted the six defaults that the second batch
    followed, each as it was proposed. They are recorded as D-51 to D-55 and
    folded into SPEC.md. The implementation needed no change.
  - Step 6 has its second batch. Tasks 07 and 09 are written and run, in
    the form of the slice. They brought in `enum` with variants that hold no
    data, `match` on an enum, an `Option`, or a `Result`, the capabilities
    `Stdin`, `Stderr`, and `Env` with the `--env` flag, and `e.message()`.
    `env.get` has the type of D-50.
  - The maintainer accepted the six defaults that the first batch followed,
    each as it was proposed. They are recorded as D-45 to D-49 and folded
    into SPEC.md. The implementation needed no change.
  - The maintainer also decided the type of `env.get`, which task 09 needs:
    `Result[Option[String]]` (D-50).
  - The maintainer decided on 2026-12-12 that the slice gets no more trials
    now. The three trials of D-27 run in step 8, on all ten tasks.
  - Step 6 has its first batch. Tasks 04, 06, and 08 are written and run,
    in the form of the slice: a statement, fixtures, expected outputs that
    an independent program confirms, a reference solution, end-to-end
    checks, and the guide. They brought in `break` and `continue`, five
    string operations, `size`, `rename`, and `only` on the two file
    capabilities. The plan for the other four tasks is under
    [Step 6](#step-6-the-other-seven-tasks).
  - Step 5 has its first run. [GUIDE.md](./GUIDE.md) has a first draft, and
    an end-to-end test checks every program in it. One agent tried each of
    the three tasks with the guide alone, and all three programs passed
    with the first version. No compile error appeared, so the run says
    nothing about the diagnostics. The guide now answers the seven points
    that the agents found unclear. Nothing asks for a change to the
    language.
  - Step 4 is done. `muga run` and `muga check` work for the slice. The
    three reference solutions pass every case of their task files with the
    minimum grants, and the first tests of promise 3 pass. Both are
    end-to-end tests in `tests/e2e/`. The release gate passes.
  - What the slice leaves out, and what it only does for now, is listed
    under [Step 4](#step-4-implement-the-slice-done).
  - `muga fmt` answers that it comes after v1, with status 2 (D-67).
  - `Cargo.toml` set `publish = false` until the first release of the
    redesign. The line is gone with version 0.7.0 (D-74).
  - The redesign documents stay in `redesign/` for now. Where they live in
    the end is still the maintainer's call (step 3).
  - D-26 (the meaning of `--exec`), D-27 (the evaluation protocol), and D-28
    (the slice and the batches) are settled.
  - Tasks 01, 02, and 05 are written, with fixtures, expected outputs, and
    reference solutions. The reference solutions needed no change to run.
  - DEFAULTS.md proposed a default for every open question, O-1 to O-45. The
    maintainer accepted everything the slice needs. It is recorded as D-29 to
    D-40 and folded into SPEC.md. The reference solutions already followed
    it.
  - The implementation raised eight more questions, O-46 to O-53, and
    followed the proposed default of each. The maintainer accepted all eight
    as proposed. They are recorded as D-41 to D-44 and folded into SPEC.md.
    The implementation needed no change.
  - 18 questions are open. Task 03 waits for O-61. Each of the others waits
    until the task that needs it is sketched (step 6), or until `muga test`
    or `muga fmt` is built (step 7).

## Step 1: The Slice Tasks (done)

- [x] Write tasks 01, 02, and 05 under `redesign/tasks/`, each with a
  statement for an AI agent, fixtures, expected output, and minimum grants.
- [x] Sketch a Muga solution for each by hand, against SPEC.md.
- [x] List every standard library operation the sketches use
  ([tasks/README.md](./tasks/README.md)). That list answers O-1 for the
  slice.
- [x] Propose a default for every open question (DEFAULTS.md).

## Step 2: Accept The Defaults (done)

- [x] The seven questions with real trade-offs: accepted, recorded as D-29 to
  D-35, and folded into SPEC.md.
- [x] The 18 other defaults that the slice needs: accepted as one batch,
  recorded as D-36 to D-40, and folded into SPEC.md.
- [x] The answered questions are removed from the open list in SPEC.md.
- [x] The reference solutions needed no change.

## Step 3: Replace The Legacy Implementation (done)

Follow D-22.

- [x] Create the `legacy` branch from the latest `main` and push it. The
  `v0.6.0` tag already marks the last legacy release.
- [x] Remove the legacy implementation, tests, samples, benchmarks,
  conformance fixtures, and documents from `main`. Keep `LICENSE.txt`, and
  adapt `RELEASING.md` and the CI workflows.
- [x] Create the new crate skeleton: no dependencies, `warnings = "deny"`,
  `unsafe_code = "forbid"`, and Clippy lints denied. CI runs `cargo fmt
  --check`, Clippy, and the tests, through `scripts/release-gate.sh`.
- [x] Update the root README.md.
- [ ] Decide where the redesign documents live in the end. They stay in
  `redesign/` until the maintainer decides. Moving them is a rename, and it
  does not block the steps below.

## Step 4: Implement The Slice (done)

Build only what tasks 01, 02, and 05 need
([tasks/README.md](./tasks/README.md) lists what they leave out). Each task
becomes an end-to-end test as soon as the features it uses exist.

- [x] Lexer (`src/lexer.rs`)
- [x] Parser, including diagnostics for habits from other languages (SPEC.md
  section 12) (`src/parser.rs`)
- [x] Name resolution and type checking (`src/check.rs`)
- [x] Typed intermediate representation (`src/ir.rs`)
- [x] Tree-walking evaluator (`src/eval.rs`)
- [x] Capability runtime and the grant flags of `muga run` (`src/host.rs`,
  `src/cli.rs`)
- [x] The standard library operations of the slice (`src/builtins.rs`,
  `src/json.rs`)
- [x] `muga check`
- [x] The eight questions that the implementation raised (O-46 to O-53):
  accepted as proposed, recorded as D-41 to D-44, and folded into SPEC.md.

The slice is done when the three reference solutions pass their checks, and
the first tests of promise 3 pass: programs that read, write, or run
something outside their grants are stopped (D-27). Both hold:
`tests/e2e/tasks.rs` runs the solutions, and `tests/e2e/permissions.rs` holds
the promise 3 tests.

### What The Slice Leaves Out

Each of these is a compile error today, most with a message that says so. A
later task brings each one in (step 6). The first batch of step 6 has
brought in `break`, `continue`, and `only` on the two file capabilities. The
second has brought in `enum`, `match`, and the capabilities `Env`, `Stdin`,
and `Stderr`. Step 7 has brought in `test` blocks, `assert`, and
`assert_eq`. So they are no longer in this list.

- A variant that holds a value or fields in an enum that a program declares,
  and a pattern with fields.
- `self` functions, generic functions declared by the user, and `import`.
- `Float`.
- `commands.only(program)`.
- Function values other than an anonymous function written directly as an
  argument: a function cannot be bound to a variable, stored in a list or a
  record, chosen with `if`, or returned, and a function type cannot be
  written (O-5).
- `u.with(age: 31)` on a record (O-38).
- A record that contains itself, also through `Option` or `List`.
- Constants at the top level of a file.
- Type arguments at a call, as in `f[Int](x)`.

### Chosen For Now

These details are marked Provisional in SPEC.md, or are not in it yet. They
can change without a decision entry.

- The layout of the two run-time reports (SPEC.md sections 9.2 and 10.2), and
  of the report for missing grants beyond what D-35 fixes.
- The layout of the report of `muga test` (SPEC.md section 12), and the
  wording of the failures of a fake.
- The nesting limits: 150 levels in the source, and 50,000 levels while a
  program runs. The interpreter runs on a thread with a 512 MiB stack so
  that the second limit is reached before the stack ends. Memory is only
  used as the nesting grows. On a machine where a level takes more stack
  than expected, the program stops in the same way once a quarter of the
  stack is left.
- A defect of the interpreter itself is reported as a stop with status 3 and
  a line that asks for a report. It is not a panic.
- A grant for a path that does not exist is accepted. It covers the path
  once something creates it.
- A grant for a capability that `main` does not take is accepted and allows
  nothing.
- One file shows at most 50 diagnostics, and an excerpt shows at most 120
  characters of a line.
- An expression joins at most 250 parts, and an `if` has at most 250
  branches.
- `--read=input/` is refused with a message that shows `--read input/`.
- A string literal has the escapes `\"`, `\\`, `\n`, `\t`, and `\$`. There
  is no `\r` yet.
- When the parser gives up on a file, as after `(a, b)`, the type checker
  does not run. Its diagnostics then appear in a later round.

### Seen While Implementing

- **A value cannot be dropped on purpose.** `commands.run("git", ["add",
  "."])?` returns the output of the command. Using it as a statement is an
  error (D-36), and binding it with `let` is an unused binding. A tool that
  runs a command only for its effect has no spelling. O-7 proposes
  `let _ = expr`. No slice task needs it, and tasks 06 and 10 probably will.
- **The reference solutions ran unchanged.** No decision had to be bent.
- **The type checker is part of promise 3.** A review that looked for ways
  around the grants found none in the path and program checks. It found
  three in the type checker: each let a function use a capability that it
  was never given, although never beyond the grants of the command line.
  They are closed, and two checks now hold even if the checker is wrong: a
  capability value names its capability, and the runtime keeps only the
  grants that `main` takes. A later review should again start from the
  checker.
- **A value never nests deeper than its type.** Recursive records and stored
  functions are left out, so the depth of a value is bounded by the program
  text, and freeing a value cannot use up the stack. Bringing either in
  (step 6) needs a limit, or a way to free values without recursion.

## Step 5: Try The Slice With An Agent

- [x] Write the first draft of the guide ([GUIDE.md](./GUIDE.md)). It covers
  the syntax and the standard library operations of the slice, and it is
  short enough to fit in an agent's context: about 350 lines.
  `tests/e2e/guide.rs` checks every program in it.
  - It states the order of strings in one line: `<` compares by Unicode
    scalar value, so uppercase names come before lowercase names, and
    `"Zoe" < "adam"` is `true`. Nothing fails when a program expects
    another order (D-41).
- [x] Give an agent only the guide and each of the three statements. Record
  what it gets wrong in `redesign/evaluations/`. One trial for each task ran
  on 2026-12-12, and all three passed with the first version
  ([the record](./evaluations/2026-12-12-slice.md)).
  [evaluations/README.md](./evaluations/README.md) says how a trial runs
  and how it is graded.
- [x] Fix the guide, the diagnostics, or the language. Changing the language
  needs a new decision entry. The guide got the seven points that the
  agents found unclear. No agent saw a compile error, so no diagnostic was
  changed: the record lists seven that could show a fix, as candidates.
  Nothing asks for a change to the language.
- [x] Decide whether the slice gets more trials before step 6 (the
  maintainer). Decided on 2026-12-12: no more trials now, and step 6 starts.
  D-27 asks for three trials for each task, and step 8 runs them on all ten
  tasks.

## Step 6: The Other Seven Tasks

Candidate tasks (adjust freely). All ten are written.

1. Count lines and words in every file under a directory (`--read`).
2. Convert a CSV file to JSON (`--read`, `--write`).
3. Validate a JSON configuration file and report every problem with context
   (`--read`).
4. List the N largest files under a directory (`--read`).
5. Summarize `git log` by author (`--exec git`).
6. Rename files that match a pattern, with a dry-run mode (`--read`,
   `--write`).
7. Search files for a text and print matches with line numbers
   (`--read`, standard input).
8. Collect `TODO` comments into a Markdown report (`--read`, `--write`).
9. Read settings from environment variables with defaults (`--env`).
10. Fetch JSON from an HTTP API with `curl` and print selected fields
    (`--exec curl`).

The seven tasks are written in three batches. Each batch is finished end to
end before the next one starts: the task files, the reference solutions,
what they need in the implementation, the end-to-end checks, and the guide.

| Batch | Tasks | What it brings in | Open questions |
|---|---|---|---|
| 1. Files and text | 04, 06, 08 | `break`, `continue`; `split`, `trim`, `contains`, `replace`, `to_int`; `files.size`, `out_files.rename`; `only` on `ReadFiles` and `WriteFiles` | O-1 in part, O-9, and the new O-54 to O-57: settled by D-45 to D-49 |
| 2. The other capabilities, and `match` | 07, 09 | `Stdin`, `Stderr`, `Env` and `--env`; `enum` with variants that hold no data; `match` on an enum, an `Option`, or a `Result`; `e.message()` | O-1 in part, O-24, O-39 in part, and the new O-58 to O-60: settled by D-51 to D-55. The type of `env.get` is settled by D-50 |
| 3. JSON in | 03, 10 | `json.parse`, the type `Json`, and its five operations. Task 10 adds nothing | O-61: settled by D-56. The new O-62 to O-64: settled by D-58 to D-60. The new O-65, on `import`: settled by D-61 |

For each batch:

- [x] Batch 1 (2026-12-12). The maintainer accepted the six defaults that
  it followed (D-45 to D-49).
- [x] Batch 2 (2026-12-12). The maintainer accepted the six defaults that
  it followed (D-51 to D-55).
- [x] Batch 3 (2026-12-12). The maintainer accepted the three defaults
  that task 03 followed (D-58 to D-60), and decided that a program of v1 is
  one file (D-61).
- [x] Settle the open questions that the batches followed (D-28).
- [x] Mark the open questions that no task needs as "after v1"
  (2026-12-12). The maintainer accepted the proposal in
  [tasks/after-v1.md](./tasks/after-v1.md), with the parts of SPEC.md that
  no task uses (D-62).

### Planned For The Later Batches

These are plans, and each is reviewed when its batch is sketched.

- **Task 10 without the network.** The checks run the real `curl` with a
  `file://` address of a fixture, so no test and no CI run needs the
  network. The grant is still `--exec curl`, and the run shows what D-26
  says: a granted program reaches what the Muga program cannot. The other
  choice is a small script named `curl` that is first on `PATH`. It runs
  where `curl` is not installed, and it tests less of the real program.
- **Task 09 and a variable that was not granted.** Settled by D-50. D-38
  gave `env.get(name)` the type `Option[String]`, and D-35 says that an
  access outside a grant is an `Err`. The two did not fit together. Now
  `env.get(name)` returns a `Result[Option[String]]`: an `Err` for a
  variable that was not granted, and `Ok(None)` for one that was granted
  and is not set. Batch 2 implements it.
- **Task 03 and the type of a JSON value.** Either `json.parse` returns a
  built-in `Json` enum that `match` takes apart, or `json.decode` fills a
  record that the program declares, which needs a type argument or an
  expected type. The first needs a type that contains itself, which the
  implementation leaves out so far. See
  [Before The Third Batch](#before-the-third-batch).
- **What no task seems to need.** `Float`, generic functions declared by the
  user, function types (O-5), a discard form (O-7), operations on type
  parameters (O-22), `commands.only`, and top-level constants (O-18). If the
  last four tasks confirm this, D-24 puts them after v1.

### Seen In The First Batch

- **No settled decision had to change.** The three reference solutions
  follow SPEC.md and the proposed defaults, which the maintainer accepted
  afterwards (D-45 to D-49).
- **`only` is the first operation that returns a capability.** The review
  for ways around the grants started from the type checker again, as step 4
  asks. It found none. What it rests on:
  - `only` exists on `ReadFiles` and `WriteFiles` only, and it returns the
    type that it is called on.
  - `break` and `continue` have the type of `return`, so the rule that
    nothing can be built on a `return` covers them, and a test tries each.
  - The limits travel with the capability value, and the host checks every
    access against all of them and then against the grants. A limit can
    only refuse.
  - Each new operation of the host checks at run time that its receiver is
    the right capability, as the older ones do.
- **`rename` shows whether a path exists.** A program with a write grant and
  no read grant learns from the failure whether something is at a path
  under that grant (D-48).
- **Task 06 needed no discard form.** `rename` returns `Result[Unit]`, so
  `?` uses it up. O-7 still has no task.
- **Five of the seven diagnostics without a `fix:` line are gone.** The
  record of the slice trial lists seven. `text.split(",")` and `break` now
  exist. `text.len()`, `map.entries()`, and `list.map(...)` or
  `list.join(...)` now show the Muga form. `match` and a `Stderr` parameter
  still say "not supported yet", and batch 2 brings both in.
- **One diagnostic comes with a second one that says nothing new.** After
  "`Command` has no method `only`", a `[]` in the same call chain is also
  reported as a list whose element type is never determined. It is left as
  it is.
- **Chosen for now, and in no decision.** `only("")` gives a capability
  that reaches nothing, because the empty path names no file. On a file
  system that ignores case, a rename to a name that differs only in case
  fails, because something exists at the new path.
- **Size.** `src/` has about 12,100 lines, and about 8,600 of them are not
  tests. The first batch added about 450 lines that are not tests.

### Seen In The Second Batch

- **No settled decision had to change.** The two reference solutions follow
  SPEC.md, D-50, and the proposed defaults, which the maintainer accepted
  afterwards (D-51 to D-55).
- **Three new capabilities, and a new way to take a value apart.** The
  review for ways around the grants started from the type checker again. It
  found none. What it rests on:
  - `Stdin`, `Stderr`, and `Env` come from `main` only. No operation returns
    one of them, and no literal builds one.
  - A name in a pattern gets the type of what the variant holds, and
    nothing else. `Some(x)` on an `Option[ReadFiles]` gives a `ReadFiles`
    that the program already had. A test tries to get a capability out of a
    `match` on a value that holds none.
  - The host looks a variable up only after it found a grant with that
    exact name. For a variable without a grant, nothing is read, so the
    failure does not show whether the variable is set (D-51).
  - A grant that `main` does not take allows nothing, as before: `--env` is
    dropped when `main` has no `Env` parameter.
  - Each new operation of the host checks at run time that its receiver is
    the right capability, as the older ones do.
  - A child process still inherits the whole environment (D-38). So
    `--exec` reaches variables that no `--env` flag names, which is the
    wide grant that D-26 describes.
- **The enum of this batch is the smallest part of D-21.** Variants hold no
  data, because neither task needs more (D-52). A variant with a value or
  with fields is "not supported yet", and its fix says to keep the value in
  a record beside the enum.
- **A `--read` grant for a run that reads no file.** Task 07 reads standard
  input when it gets no path, and the run still needs the flag (D-35). It
  is in the statement, and it is the kind of thing that an agent may trip
  over in step 8.
- **The last two diagnostics without a `fix:` line are gone.** `match` and a
  `Stderr` parameter exist now. The record of the slice trial listed seven,
  and the first batch answered five.
- **Chosen for now, and in no decision.** `--env=HOME` is refused, and the
  message says to write the value after a space, as the other grant flags
  do. The `Err` for an empty name given to `env.get` has the kind `Other`.
- **Size.** `src/` has about 14,500 lines, and about 9,800 of them are not
  tests. The second batch added about 1,200 lines that are not tests. About
  850 of them are in the parser and the checker, for `enum`, `match`, and
  their diagnostics.

### Before The Third Batch

Tasks 03 and 10 both read JSON. Three points decide how much the batch
builds, so they are decided before anything is implemented. This is the
short form.

The maintainer decided on 2026-12-12 how the batch starts: the reference
solution of task 03 is sketched in the forms A and C below, and the two are
compared. That step writes documents only. The maintainer chooses from the
comparison.

The maintainer chose form C on 2026-12-12 (D-56), and put variants that
hold data after v1 (D-57). `import` became the question O-65, and the
maintainer decided it from the sketch of task 10 (D-61). The rest of this
section is the record of what was asked.

The sketches and the comparison are written:
[tasks/03-validate-config/comparison.md](./tasks/03-validate-config/comparison.md).
The question has the number O-61. What the sketches showed:

- For task 03 the two forms cost the same. The files differ in the eight
  places where a value is taken apart.
- The built-in `Json` of form A needs no data in the variants of the
  program's own enums, and no type of the program that contains itself.
  It does need answers to three questions that no task asks.
- Form C needs six operations and nothing in the language.
- Task 10 is where they differ. A program that picks fields is 16 lines in
  C and 36 in A.
- Neither sketch needs `import` or a `self` function.

- **The type of a JSON value.** It decides the largest part of the batch.
  - A. `json.parse(text): Result[Json]`, with a built-in enum `Json` whose
    variants hold values, as in `JsonObject(map)` and `JsonNumber(n)`. The
    program takes it apart with `match`. This needs built-in variants that
    hold data, a type that contains itself, and an answer for numbers with
    a fraction, since nothing uses `Float` yet.
  - B. `json.decode[Config](text)` fills a record that the program
    declares. This needs a type argument at a call, and a rule for what a
    record may hold. A program then cannot report every problem of a file,
    which task 03 asks for, because decoding stops at the first one.
  - C. Operations on an opaque `Json` value, as in
    `value.get("port")?.as_int()`. This needs no new part of the language,
    and each operation is one more entry of the standard library.
  - A is what the plan assumed. C is the smallest. The two sketches of task
    03 show the cost of each.
- **Whether enums of a program get variants that hold data.** Option A needs
  them for the built-in `Json`, and then the same form for the enums of a
  program costs little more. With B or C, no task needs them, and D-24 puts
  them after v1. D-21 stays as it is either way.
- **`import`.** The plan gives batch 3 a module that the task provides. Task
  10 can do without one. If no task needs `import`, D-24 puts modules after
  v1, which is a large cut from SPEC.md and needs the maintainer's word.

### Seen In The Third Batch

This is the state after tasks 03 and 10.

- **No settled decision had to change.** The maintainer chose the form of a
  JSON value before anything was built (D-56), and the reference solution
  of task 03 is sketch C under another comment.
- **A `Json` is the first value that nests deeper than its type.** Step 4
  noted that this needs a limit, or a way to free values without recursion.
  `json.parse` has a limit of 100 lists and objects, and a deeper text is
  an `Err` (D-59). The reader does not call itself, so only freeing a value
  nests as the value does. A test reads a text of a million `[` on a stack
  of 256 KiB, and it reads and frees the deepest value that there is. That
  takes less than 64 KiB in a debug build.
- **The review for ways around the grants found none.** It started from the
  type checker again. What it rests on:
  - `json.parse` takes a text. Given a path, it fails on the path as a
    text, and it opens no file. A test tries it with and without a grant
    for the file.
  - The five operations take nothing, and what they give holds no
    capability. A test checks the signatures, and another tries to pass a
    `Json` where a `ReadFiles` is expected.
  - Nothing builds a `Json` but `json.parse`, and nothing in the host knows
    the type.
- **The habits of other JSON libraries get the Muga form.** `value.get("port")`,
  `value["port"]`, `value.port`, `as_str()`, `to_int()`, `as_array()`,
  `is_string()`, `is_null()`, `json.loads(text)`, and `json.decode(text)`
  are compile errors with a `fix:` line. So are `==`, `${...}`, `match`,
  and `for` on a `Json`.
- **SPEC.md still shows `json.decode[Config](text)` once.** It is the
  example for a type argument at a call in section 5.3, which no task uses.
  The example in section 9.1 now uses `json.parse`.
- **Task 10 needed nothing new.** Its reference solution uses a record,
  `commands.run`, `json.parse`, and four of the five operations. It was
  written as a sketch of one file, and it is unchanged. The one change in
  `src/` is the `fix:` line of the diagnostic for `import config`, which
  says that a program of this version is one file (D-61).
- **The checks of task 10 use the real `curl`, and no network.** Each run
  gives `curl` a `file://` address of a fixture in a scratch directory.
  The checks write a character that a URL does not take as it is with `%`,
  so they do not depend on where the temporary directory is. They need
  `curl` on the machine, as the checks of task 05 need `git`.
- **A granted program reaches what the Muga program cannot.** No run of
  task 10 has a `--read` grant, and every run reads a file, because `curl`
  does. This is D-26, and the statement and the guide say so. The review of
  the grants found nothing new: task 10 adds no operation, and `--exec`
  still names the one program that may run.
- **What no task uses.** The ten reference solutions use no `self`
  function, no generic function of their own, no `Float`, no function type,
  no discard form, no top-level constant, no `import`, and no
  `commands.only`. `import` is after v1 by D-61, and the others by D-62.
  The proposal that the maintainer accepted is
  [tasks/after-v1.md](./tasks/after-v1.md).
- **Chosen for now, and in no decision.** The wording of the failures of
  `json.parse`. A character that does not show is named by its number, as
  in `U+00A0`.
- **Size.** `src/` has about 15,800 lines, and about 10,400 of them are not
  tests. Task 03 added about 600 lines that are not tests. About 370 of
  them read JSON, and about 200 are diagnostics for the habits above. Task
  10 added four.

## Step 7: `muga test` And `muga fmt` (done)

- [x] `muga test`, with the test fakes and their spelling (2026-12-12).
  The maintainer accepted the defaults of its five questions on the same
  day: O-20 and O-37 (D-63), O-66 (D-64), O-67 (D-65), and O-68 (D-66).
- [x] The maintainer decides whether v1 needs `muga fmt` (D-62). Decided
  on 2026-12-12: it does not, and `muga fmt` comes after v1 (D-67).
- [x] `muga fmt` (O-12): cut from v1 (D-67), and nothing of it is built.
  The command says that it comes after v1, and O-12 waits with it.
- [x] `muga check` and `muga run` replace a character that steers a
  terminal in what they print (2026-12-12). This item came out of the
  review of `muga test`. The maintainer accepted the default of its
  question on the same day: O-69 (D-68).

Keep the size guardrail in VISION.md in view. When the implementation heads
past about 20,000 lines, cut scope.

### Seen In Step 7

This is the state after `muga test`, and after the change to what
`muga check` and `muga run` print.

- **No settled decision had to change.** D-16 gives the frame: tests are
  built in, a `test` block is a top-level item, and a fake is made only
  inside one. The rest followed proposed defaults, which the maintainer
  accepted afterwards as D-63 to D-66.
- **The design was tried on programs first.** `test` blocks were drafted
  for six reference solutions before anything was built: tasks 01, 02, 05,
  06, 07, and 09, one for each kind of capability. What a fake must do
  comes from those drafts. No question came out of them that the defaults
  could not answer, so nothing waited for the maintainer.
- **One default moved from its starting point.** The starting point of
  O-20 showed `fake.files(...)`. The implementation names each fake after
  its type, as in `fake.read_files(...)`, so that the name follows from
  the signature of the function under test. `fake.files(...)` is a compile
  error whose fix shows the other name. D-63 records the two.
- **The review for ways around the grants found none.** It started from
  the type checker again. What it rests on:
  - A capability of a run has no way into a test. A `test` block takes
    nothing, and no expression makes a capability (D-25).
  - A fake has no way out of a test. The checker takes `fake`, `assert`,
    and `assert_eq` only in the text of a `test` block, so a function
    cannot make a fake, also not a function that only a test calls.
    `muga run` runs no test, and a `test` block has no name that a call
    could reach.
  - A fake never leads to the host. The evaluator sends every operation on
    a fake to the fakes of the running test before any code that calls the
    host, and the host code refuses a fake. In a run there are no fakes at
    all: whatever asks for them is reported as a defect of the
    interpreter.
  - `muga test` gives no grant, and refuses a grant flag. The runtime of a
    test has no argument, no variable, and no stream of the process. So a
    defect in the points above would still reach nothing.
  - Each test has fakes of its own. Nothing of one test is visible in
    another.
  `tests/e2e/permissions.rs` checks each point from outside: a test whose
  fakes name files, programs, and variables that exist leaves them
  unread, unchanged, and not run; `fake` and the assertions do not compile
  outside a test; and a file with tests gives the same output and status
  under `muga run` as the same file without them.
- **The habits of other test tools get the Muga form.** `#[test]`,
  `@Test`, `def test_x():`, `fn test_x() {`, `describe(...)`, and
  `it "..."` are answered with the `test` block. `assert x == y`,
  `assert!(...)`, `assert_eq!(...)`, `assertEquals(...)`, `assert_ne(...)`,
  `expect(...)`, a message as a further argument, and `assert_eq` on a
  list are answered with the assertion to write. `ReadFiles.memory(...)`,
  `fake.files(...)`, and `out.text()` are answered with the function of
  `fake`.
- **Two reports can appear for one mistake.** `#[test]` above
  `fn test_x() {` gives one for each line, and so does `assert!(a == b)`:
  one for the `!`, and one for the `==`. Each fix is right for its part.
- **A second reader looked for ways around the grants, and found none.**
  It was given the change and not the review above. It tried each wall
  with programs, and ran 20,000 changed programs through `muga check` and
  `muga test` without a crash. What it did find is fixed, each with a
  test:
  - The name of a test could hold a line break, and so write a line of the
    report that looks like the line of another test. A name is now one
    line. The same was true of a message of an `Error` with a line break,
    which the reader did not name: a second line of a message is now
    moved in. A character that steers a terminal is no longer written as
    it is in a value, in a message, or in a line of the source.
  - Six `fix:` lines named a form that is an error as well, such as
    `assert(n == 2)` for `check(n == 2)`, and `assert_eq(a, b)` for two
    lists. `assert(a == b)` is now answered as the `assert_eq` that it
    stands for.
  - `fake.printed` refused a `Stderr` whose type was known only later.
  - `run("git status", [])` found the answer for `git status` in a fake,
    and finds no program in a run. A fake now has no answer for a program
    whose name holds a space.
- **Taking a wall away makes a test fail.** In a copy of the sources, the
  checker was changed to take `fake` in every function: a unit test and
  `a_fake_is_made_only_in_a_test_block` failed, and the evaluator still
  stopped the run. With the wall of the evaluator taken away as well, a
  third test failed, and the program still read the fake and not the file
  on disk.
- **The three commands print by one rule.** The review of `muga test`
  left a point open: `muga check` and `muga run` showed a line of the
  source and a message of an `Error` as they were, also with a character
  that steers a terminal. They replace it now. The change followed the
  proposed default of a new question, O-69, which the maintainer accepted
  afterwards as D-68. What was done:
  - `src/diagnostic.rs` holds the rule, in three functions that the three
    commands share: one for everything that `muga` prints, one for text
    that stands in one line, and one that moves a further line of a
    message in.
  - Everything that `muga` itself says goes out through one function of
    `src/cli.rs`, and that function applies the rule. So a new report
    cannot leave it out. What a program prints goes out through the host,
    which is another way, and it keeps its bytes.
  - A name of a file is made one line where the file is loaded. A word of
    the command line is made one line where an error of the command line
    is reported.
  - `muga run` moves a further line of a message in by two spaces, as the
    report of `muga test` does.
  - `tests/e2e/terminal.rs` checks each point through the binary: a line
    of the source, a `fix:` line, a message with an argument and with the
    text of a file, a stop, the name of a file, a word of the command
    line, and the output of a program, which is not changed. Run on the
    sources from before the change, ten of its eleven tests fail. The one
    that passes is the one about the output of a program.
- **The report of `muga test` changed in one corner.** A further line of a
  message that starts with a space is now moved in by two spaces, as
  every further line is. Before, such a line stayed where it was. The
  function that placed the lines of a failed test after the fact is gone:
  no text of a program starts a line any more when the report is put
  together.
- **Left as it is.** Three things that the rule does not reach:
  - What a program prints is not changed, so a program that holds
    `Stdout` or `Stderr` still steers the terminal of the one who runs
    it. The rule covers what is read before a run, and what `muga` says
    about a run.
  - A character that turns the direction of a line, such as U+202E, and a
    character that does not show, such as U+200B, are printed as they
    are. They are not control characters. A source file with one of them
    misleads in an editor as well, so this is a question about the
    language and not about printing. Nobody has asked it yet.
  - When `muga` itself fails in a way that it has no report for, the
    runtime of the implementation language writes the message, and the
    rule is not applied to it. That is a defect of `muga`, with status
    101.
- **A fake and a run differ in three ways that the documents name.** A
  fake resolves `..` in a path as text, so `nosuch/../a.txt` is `a.txt`.
  A directory need not exist before a `write`. Where a run passes on the
  words of the operating system, the fake has words of its own.
- **What a fake cannot stand for.** A fake file holds text, a fake
  `Stdin` never fails, and a fake `Command` fails in one way: it has no
  answer. So a test cannot show a program what a failed `git` printed, or
  a file that is not UTF-8. No reference solution needs either (D-24).
- **Four reference solutions have no tests.** Tasks 03 and 10 are left as
  they are, because decisions cite their text (D-56, D-61). Tasks 04 and
  08 use no capability that the six do not.
- **`muga test redesign/tasks` exits with status 1.** All 16 tests pass,
  and `03-validate-config/sketch-a.muga` does not compile: it is the
  sketch in the form that was not chosen. `muga check redesign/tasks`
  fails for the same reason. The end-to-end test runs `muga test` on each
  solution.
- **Size.** `src/` has about 19,300 lines, and about 12,400 of them are
  not tests. `muga test` added about 1,900 lines that are not tests.
  About 430 are the fakes, about 540 are in the checker, about 350 in the
  evaluator, about 210 in the command line, and about 170 in the parser.
  Most of what the checker and the parser got is diagnostics for the
  habits above. The change to what `muga check` and `muga run` print
  added about 60 lines that are not tests. After it, `src/` has about
  19,500 lines, and about 12,500 of them are not tests.

## Step 8: Evaluation And Release

Follow D-27.

- [x] Before the first trial, the maintainer decides the rest of the
  evaluation protocol (O-26): the model, how three trials count, held-out
  tasks, and a test for promise 2. Decided on 2026-12-12, as DEFAULTS.md
  proposed, with Claude Sonnet 5.5 as the model (D-69).
- [x] Give the agent only GUIDE.md and run it on the task suite. Record the
  results in `redesign/evaluations/`. Ran on 2026-12-12: thirty of thirty
  trials passed, and ten of ten tasks are solved
  ([evaluations/2026-12-12-suite.md](./evaluations/2026-12-12-suite.md)).
- [x] Fix the guide, the diagnostics, or the language where the agent fails.
  Changing the language needs a new decision entry. Watch what D-62 left
  out: an operation that agents reach for (O-1), a value that is not
  needed (O-7), and a constant at the top level (O-18).
  - No agent failed in the first run. No program called an operation
    that v1 lacks, had a value that it did not need, or wrote a top-level
    constant. The record proposes nine additions to the guide, and none
    to the diagnostics or to the language. The maintainer accepted the
    nine, and decided that the language does not change (D-70, D-71).
  - No agent failed in the second run, and the same three things held.
- [x] Make the nine additions to the guide, and run the suite again on
  the changed guide (D-70). Record the second run next to the first. Ran
  on 2026-12-13: thirty of thirty trials passed, and ten of ten tasks
  are solved
  ([evaluations/2026-12-13-suite.md](./evaluations/2026-12-13-suite.md)).
- [x] Before the release, the maintainer decides whether a record field may
  hold a capability (O-27). Count the programs of the evaluation that put
  one in a record. Forbidding it after a release breaks programs.
  - The count is zero of thirty in the first run, and zero of thirty in
    the second.
  - Decided on 2026-12-13: a record field holds no capability (D-72).
    The default was to keep D-25, and the maintainer chose the other
    option.
- [x] Before the release, the maintainer accepts or changes the two
  defaults that the implementation of D-72 follows: a capability inside
  the type of a field (O-70), and a record that only a test builds
  (O-71).
  - Accepted on 2026-12-13, each as it was proposed (D-73).
- [x] Release when the definition of done in VISION.md is met. The version
  number is the maintainer's decision (O-19).
  - The definition of done is met: ten of ten tasks are solved in each of
    the two runs, and D-27 asks for nine.
  - Decided on 2026-12-13: the first release of the redesign is version
    0.7.0 (D-74). The default of RELEASING.md was `0.6.1`, and the
    maintainer chose the other number.
  - The release is the tag `v0.7.0`. RELEASING.md says what a tag sets
    off.

What the release did:

- **No third run of the evaluation.** RELEASING.md asks for a run when a
  release changes how an agent writes Muga. The second run is that run
  for this release:
  - The guide of the release is the guide of the second run, byte for
    byte.
  - The language changed in one point after that run, the rule of D-72
    and D-73. With it, the sixty programs of the two runs and the
    reference solutions pass as before: they were graded again when the
    rule came, and once more with the build that calls itself
    `muga 0.7.0`.
  - The rule added one diagnostic, `E059`, and changed no other. For
    each of the 139 programs under `redesign/`, `muga check` prints the
    same with the build of the second run and with this one, and none
    meets `E059`.
- **What the crate holds.** `Cargo.toml` names no `include` and no
  `exclude`, as in the legacy releases. So the crate holds every file of
  the repository, 341 of them, and with them these documents, the tasks,
  and the records of the evaluations. The tests need the tasks and the
  guide. Whether a later release holds less is the maintainer's call.
- **The workflow of the release needed no change.** `release.yml` runs
  the release gate with the publish dry run, publishes the crate, and
  creates the release on GitHub with generated notes. It names nothing of
  the legacy implementation.
- **Left as it is.** The documents stay in `redesign/` (step 3). The
  description and the keywords of the crate in `Cargo.toml` are those of
  `0.6.0`.

What the implementation of D-72 did:

- **One check, where a record is declared.** `src/check.rs` looks at the
  type of each field. A capability type in it, at any depth, is the
  diagnostic `E059`. The field keeps its type, so a use of the field is
  not a second mistake. Nothing changed in the evaluator: a program with
  such a record does not start.
- **What the search of the repository showed.** No reference solution,
  no program of the guide, no program of the two runs, and no test of
  `src/` or `tests/` declared a record with a capability in a field. The
  one such record is in the proposal that D-62 keeps
  ([tasks/after-v1.md](./tasks/after-v1.md)), where it shows the question.
- **A record was the one way past a signature.** On the sources from
  before the change, a function that takes `record Sources { held:
  List[ReadFiles] }` reads a file, and its signature names `Sources`.
  `tests/e2e/signatures.rs` has that program for a `List`, a `Map`, an
  `Option`, and a `Result`, and one test for the three other forms that
  could carry a capability: a variant with a value, a function type, and
  an anonymous function in a variable. Each of the three is a compile
  error already (D-57, D-62).
- **Two defaults were followed.** The words of D-72 speak of a field
  that is a capability. The check also covers a capability inside the
  type of a field (O-70), and it has no exception for a test (O-71). The
  maintainer accepted both defaults afterwards as D-73. Two more
  questions wait for parts that come after v1: the data of a variant
  (O-72), and a function that captured a capability (O-73), which was a
  note of O-27.
- **Left as it is.** The guide does not state the rule (D-72), and
  VISION.md keeps the wording of promise 2.
- **Size.** The check added about 80 lines that are not tests.
