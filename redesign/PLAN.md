# Muga Redesign Plan

This file is the working checklist for the redesign. It replaces the
ROADMAP.md of the legacy implementation for all new work.

The order follows D-28: a slice of three tasks runs end to end first, and the
open questions are settled in batches.

## Resume Cursor

Update this section at the end of every working session.

- [ ] **NOW:** Step 6, the second batch: tasks 07 and 09.
- [ ] **NEXT:** Step 6, the third batch: tasks 03 and 10.
- Last updated: 2026-12-12.
  - The maintainer accepted the six defaults that the first batch followed,
    each as it was proposed. They are recorded as D-45 to D-49 and folded
    into SPEC.md. The implementation needed no change.
  - The maintainer also decided the type of `env.get`, which task 09 needs:
    `Result[Option[String]]` (D-50). It is not implemented yet.
  - The maintainer decided on 2026-12-12 that the slice gets no more trials
    now. The three trials of D-27 run in step 8, on all ten tasks.
  - Step 6 has its first batch. Tasks 04, 06, and 08 are written and run,
    in the form of the slice: a statement, fixtures, expected outputs that
    an independent program confirms, a reference solution, end-to-end
    checks, and the guide. They brought in `break` and `continue`, five
    string operations, `size`, `rename`, and `only` on the two file
    capabilities. The plan for the other four tasks is under
    [Step 6](#step-6-the-other-seven-tasks).
  - Six of the ten tasks run. The release gate passes.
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
  - `muga test` and `muga fmt` still answer "not implemented yet" with
    status 2.
  - `Cargo.toml` sets `publish = false` until the first release of the
    redesign (RELEASING.md).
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
  - 18 questions are open. Each waits until the task that needs it is
    sketched (step 6), or until `muga test` or `muga fmt` is built (step 7).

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
brought in `break`, `continue`, and `only` on the two file capabilities, so
they are no longer in this list.

- `enum`, `match`, `self` functions, generic functions declared by the user,
  `import`, `test` blocks, `assert`, and `assert_eq`.
- `Float`, and the capabilities `Env`, `Stdin`, and `Stderr`. `--env` is
  refused on the command line.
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

Candidate tasks (adjust freely). Tasks 1, 2, 4, 5, 6, and 8 are written.

1. Count lines and words in every file under a directory (`--read`).
2. Convert a CSV file to JSON (`--read`, `--write`).
3. Validate a JSON configuration file and report every problem with context
   (`--read`).
4. List the N largest files under a directory (`--read`).
5. Summarize `git log` by author (`--exec git`).
6. Rename files that match a pattern, with a dry-run mode (`--read`,
   `--write`).
7. Search files for a pattern and print matches with line numbers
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
| 2. The other capabilities, and `match` | 07, 09 | `Stdin`, `Stderr`, `Env` and `--env`; `enum` and `match`, at least on `Option` and `Result`; a way to read what an `Error` says | O-39, O-24, more of O-1. The type of `env.get` is settled by D-50 |
| 3. JSON in, and more than one file | 03, 10 | reading JSON; `import` of a module that the task provides; `self` functions; a record that contains itself, if JSON values are a type of the language | O-10, O-21, more of O-1; one new question, on the type of a JSON value |

For each batch:

- [x] Batch 1 (2026-12-12). The maintainer accepted the six defaults that
  it followed (D-45 to D-49).
- [ ] Batch 2.
- [ ] Batch 3.
- [ ] Settle the open questions that the batches followed (D-28). Mark the
  open questions that no task needs as "after v1".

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
  implementation leaves out so far.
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

## Step 7: `muga test` And `muga fmt`

- [ ] `muga test`, with the test fakes (O-20).
- [ ] `muga fmt` (O-12). It comes last because no task needs it.

Keep the size guardrail in VISION.md in view. When the implementation heads
past about 20,000 lines, cut scope.

## Step 8: Evaluation And Release

Follow D-27.

- [ ] Give the agent only GUIDE.md and run it on the task suite. Record the
  results in `redesign/evaluations/`.
- [ ] Fix the guide, the diagnostics, or the language where the agent fails.
  Changing the language needs a new decision entry.
- [ ] Release when the definition of done in VISION.md is met. The version
  number is the maintainer's decision (O-19).
