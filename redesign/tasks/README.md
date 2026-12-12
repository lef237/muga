# Muga v1 Task Suite

Status: six of ten tasks written (2026-12-12). Tasks 01, 02, and 05 form the
slice that the implementation ran first (D-28). Tasks 04, 06, and 08 are the
first batch of the other seven ([../PLAN.md](../PLAN.md), step 6).

The task suite is the definition of done for v1 (D-24). The evaluation
protocol is in D-27.

## Layout

Each task has a statement file and a directory:

```text
NN-short-name.md          statement, fixtures, minimum grants, what it exercises
NN-short-name/
  input/ or setup.sh      fixtures; some tasks name the directory after its role
  expected*.*             expected output
  solution.muga           reference solution, written by hand against SPEC.md
```

- Only the "Statement" section of a task file is given to the agent, together
  with the guide.
- The reference solutions of tasks 01, 02, and 05 were written by hand
  before an implementation existed. The implementation runs them unchanged.
  Everything they use is settled by the decisions up to D-40.
- The reference solutions of tasks 04, 06, and 08 were written by hand
  against SPEC.md and the proposed defaults, before the implementation had
  what they need. They use six open questions at their proposed defaults:
  O-1, O-9, and O-54 to O-57 ([../DEFAULTS.md](../DEFAULTS.md)).
- `tests/e2e/tasks.rs` runs every case of the six task files with the
  minimum grants. Task 08 has one more run with wider grants (O-57).
- The expected outputs were checked against independent programs: on
  2026-12-11 a Python script for tasks 01 and 02, and `git` itself for task
  05; on 2026-12-12 a Python script for tasks 04, 06, and 08, written from
  the statements.
- The fixtures are compared byte for byte, and task 04 counts their bytes.
  `.gitattributes` keeps Git from changing their line endings.

## Tasks

The numbers follow the candidate list in [../PLAN.md](../PLAN.md).

| Task | Grants | Status |
|---|---|---|
| [01 Count lines and words](./01-count-lines-words.md) | `--read` | written, runs |
| [02 Convert CSV to JSON](./02-csv-to-json.md) | `--read`, `--write` | written, runs |
| 03 Validate a JSON configuration file | `--read` | not written |
| [04 List the N largest files](./04-largest-files.md) | `--read` | written, runs |
| [05 Summarize the git log by author](./05-git-log-authors.md) | `--exec` | written, runs |
| [06 Rename files that match a pattern](./06-rename-files.md) | `--read`, `--write` | written, runs |
| 07 Search files for a pattern | `--read`, standard input | not written |
| [08 Collect `TODO` comments into a report](./08-todo-report.md) | `--read`, `--write` | written, runs |
| 09 Read settings from environment variables | `--env` | not written |
| 10 Fetch JSON with `curl` | `--exec` | not written |

## Standard Library Operations Used So Far

The operations that the six reference solutions use are listed in
[SPEC.md section 14](../SPEC.md#14-standard-library). The part that tasks
01, 02, and 05 use is the standard library of the slice (D-39). Tasks 04,
06, and 08 added nine operations, which wait for the maintainer (O-1). An
operation that no task uses is not part of v1 (D-24).

## What The Six Tasks Do Not Cover

The six reference solutions use no `enum`, no `match`, no `self` function,
no generic function declared by the user, no `import`, no `test` block, and
no `Env`, `Stdin`, or `Stderr`. The implementation leaves these out until a
later task needs them. If none of the remaining four tasks needs one of
them, D-24 says it is not part of v1.

Narrowing is covered since the first batch, because it is part of promise
3. Task 08 narrows its `ReadFiles` to the source directory and has a run
that only a narrowed capability passes. Task 06 narrows its `WriteFiles`
before the loop that renames.

## Findings From The Sketches

Writing the three sketches was the first test of the decisions against
programs of task size.

No sketch needed a change to a settled decision (D-01 to D-25). The sketches
did run into the points below. All of them are now settled, and each names
its decision.

1. **`if` without `else`.** SPEC.md only shows `if cond { a } else { b }`.
   Task 02 uses `if` without `else` for early returns, and `else if` chains
   in the row splitter. The early returns also need `return` to fit the type
   of the block (both settled by D-36).
2. **Empty collections.** Tasks 02 and 05 start from an empty list or map and
   fill it in a loop. The draft had no spelling for either, and said a
   local's type comes from its initializer, which an empty literal cannot
   give (settled by D-30).
3. **Standard modules.** Task 02 calls `json.encode` without an `import`
   (settled by D-36). An agent is also likely to write
   `let json = json.encode(rows)`, which is an error (D-32).
4. **Constructors.** `Ok(unit)` closes every `main`, and failures are written
   `Err(error("..."))`. The lowercase `ok` and `err` of the draft cannot be
   used as patterns once case tells a variant from a binding (settled by
   D-29 and D-36).
5. **Counting reads the variable twice.**
   `counts = counts.set(name, counts.get(name).or(0) + 1)` mentions `counts`
   as the receiver and again inside an argument. A rule that only moves `x`
   in `x = x.f(...)` when `x` appears once would copy the map on every step
   (settled by D-31: the arguments are evaluated first).
6. **Strings built one character at a time.** The row splitter in task 02
   appends with `field = "${field}${ch}"`. This has the same cost question as
   lists (settled by D-31).
7. **A map cannot be sorted directly.** Task 05 copies the map into a list of
   records before sorting. There are no tuples (D-20) and no `entries()`. It
   costs four lines. Watch whether agents reach for `entries()` during the
   evaluation.
8. **Sorting on two keys.** Without tuples, a key function cannot return two
   keys. Task 05 uses a comparison function that returns `Bool`.
9. **The child's standard input.** `git shortlog -sn` reads the log from
   standard input when it is not a terminal, so with an empty standard input
   it prints nothing. The reference solution uses `git log`. The guide should
   say that a child process receives an empty standard input (D-38).
10. **A failing command.** Task 05 relies on `run` failing when `git` exits
    with a status other than 0 (D-39). Without that, a program that forgets
    to check the status prints nothing and exits with 0.

## Findings From The First Batch

Tasks 04, 06, and 08 needed no change to a settled decision (D-01 to D-44).
Each point below names the open question that it belongs to. None of them
is settled.

1. **Leaving a loop early.** Task 04 stops after `N` lines, and tasks 06
   and 08 skip the files and lines that do not count. Without `break` and
   `continue`, each of these wraps the rest of the loop body in an `if`
   (O-9).
2. **A size is not a length.** Two fixtures of task 04 are not valid UTF-8,
   and one holds characters of more than one byte. `read` fails on the
   first kind and counts the second kind wrongly, so the task needs
   `files.size` (O-1).
3. **A number from the arguments.** Task 04 is the first task that reads a
   number. `to_int` returns an `Option`, so `"three"` and `"0"` take two
   different paths: `or_err` for the first, and a comparison for the second
   (O-55).
4. **A path is taken apart with `split("/")`.** Task 06 changes only the
   file name, so it splits the path and joins all pieces but the last
   again. There is no `join`, and the loop that replaces it is three lines.
   Watch whether agents reach for `join` or for an operation that gives the
   file name.
5. **`split` on a marker gives the text after it.** Task 08 takes the note
   after the first `TODO:` and joins the later pieces again. An operation
   that splits once, or one that gives the position of a text, would be
   shorter. No other task has needed one so far (D-24).
6. **A plan before the changes.** Task 06 must rename nothing when one of
   the renames is not possible. The reference solution builds the whole
   list first, with a map as a set of the paths that are taken. `rename`
   that fails on a path that exists is the second line of defense, and not
   the check itself (O-56).
7. **Narrowing needs a reason that a check can see.** Under the minimum
   grants no run can tell whether a program narrows. Task 08 therefore has
   one run with wider grants and a link that leads out of the source
   directory (O-57).
8. **A failure cannot be skipped.** Task 08 fails on a link that leads
   outside. It cannot skip the file and go on, because nothing reads the
   kind of an `Error` yet. Batch 2 brings that in, and the statement of
   task 08 asks for the failure, so it does not depend on it.
