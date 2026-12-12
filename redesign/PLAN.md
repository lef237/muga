# Muga Redesign Plan

This file is the working checklist for the redesign. It replaces the
ROADMAP.md of the legacy implementation for all new work.

The order follows D-28: a slice of three tasks runs end to end first, and the
open questions are settled in batches.

## Resume Cursor

Update this section at the end of every working session.

- [ ] **NOW:** Step 5. The maintainer decides whether the slice gets more
  trials before step 6 starts. The choices and what each costs are at the
  end of [evaluations/2026-12-12-slice.md](./evaluations/2026-12-12-slice.md).
  The record recommends going on to step 6.
- [ ] **NEXT:** Step 6. The other seven tasks.
- Last updated: 2026-12-12.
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
  - 19 questions are open. No slice task needs them. Each waits until the
    task that needs it is sketched (step 6), or until `muga test` or
    `muga fmt` is built (step 7).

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
later task brings each one in (step 6).

- `enum`, `match`, `self` functions, generic functions declared by the user,
  `import`, `test` blocks, `assert`, and `assert_eq`.
- `Float`, and the capabilities `Env`, `Stdin`, and `Stderr`. `--env` is
  refused on the command line.
- Narrowing a capability with `only`.
- `break` and `continue` (O-9). Both words are reserved.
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
- [ ] Decide whether the slice gets more trials before step 6 (the
  maintainer). D-27 asks for three trials for each task, and step 8 runs
  them on all ten tasks.

## Step 6: The Other Seven Tasks

Candidate tasks (adjust freely). Tasks 1, 2, and 5 are written.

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

For each remaining task:

- [ ] Write the task file and sketch its solution, as in step 1.
- [ ] Settle the open questions it needs, in a batch (D-28). Mark the open
  questions that no task needs as "after v1".
- [ ] Implement what it needs, and add it as an end-to-end test.
- [ ] Extend the guide.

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
