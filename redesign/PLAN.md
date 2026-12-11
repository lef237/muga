# Muga Redesign Plan

This file is the working checklist for the redesign. It replaces the
ROADMAP.md of the legacy implementation for all new work.

The order follows D-28: a slice of three tasks runs end to end first, and the
open questions are settled in batches.

## Resume Cursor

Update this section at the end of every working session.

- [ ] **NOW:** Step 4. Implement the slice, starting with the lexer.
- [ ] **NEXT:** Step 5. Try the slice with an agent.
- Last updated: 2026-12-11.
  - Step 3 is done. The `legacy` branch is pushed. The legacy implementation
    is removed, and `src/` holds a skeleton: `muga --help` and
    `muga --version` work, and every command answers "not implemented yet"
    with status 2. The release gate passes.
  - `Cargo.toml` sets `publish = false` until the first release of the
    redesign (RELEASING.md).
  - The redesign documents stay in `redesign/` for now. Where they live in
    the end is still the maintainer's call (step 3).
  - D-26 (the meaning of `--exec`), D-27 (the evaluation protocol), and D-28
    (the slice and the batches) are settled.
  - Tasks 01, 02, and 05 are written, with fixtures, expected outputs, and
    reference solutions. No implementation has run the reference solutions.
  - DEFAULTS.md proposed a default for every open question, O-1 to O-45. The
    maintainer accepted everything the slice needs. It is recorded as D-29 to
    D-40 and folded into SPEC.md. The reference solutions already followed
    it.
  - 19 questions are still open. No slice task needs them. Each waits until
    the task that needs it is sketched (step 6), or until `muga test` or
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

## Step 4: Implement The Slice

Build only what tasks 01, 02, and 05 need
([tasks/README.md](./tasks/README.md) lists what they leave out). Each task
becomes an end-to-end test as soon as the features it uses exist.

1. Lexer
2. Parser, including diagnostics for habits from other languages (SPEC.md
   section 12)
3. Name resolution and type checking
4. Typed intermediate representation
5. Tree-walking evaluator
6. Capability runtime and the grant flags of `muga run`
7. The standard library operations of the slice
8. `muga check`

The slice is done when the three reference solutions pass their checks, and
the first tests of promise 3 pass: programs that read, write, or run
something outside their grants are stopped (D-27).

## Step 5: Try The Slice With An Agent

- [ ] Write the first draft of the guide (`redesign/GUIDE.md`). It covers
  the syntax and the standard library operations of the slice, and it is
  short enough to fit in an agent's context.
- [ ] Give an agent only the guide and each of the three statements. Record
  what it gets wrong in `redesign/evaluations/`.
- [ ] Fix the guide, the diagnostics, or the language. Changing the language
  needs a new decision entry.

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
