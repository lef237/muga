# Muga v1 Task Suite

Status: three of about ten tasks written (2026-12-11). These three form the
slice that the implementation runs first (D-28).

The task suite is the definition of done for v1 (D-24). The evaluation
protocol is in D-27.

## Layout

Each task has a statement file and a directory:

```text
NN-short-name.md          statement, fixtures, minimum grants, what it exercises
NN-short-name/
  input/ or setup.sh      fixtures
  expected.*              expected output
  solution.muga           reference solution, written by hand against SPEC.md
```

- Only the "Statement" section of a task file is given to the agent, together
  with the guide.
- The reference solutions were written by hand before an implementation
  existed. The implementation now runs them unchanged: `tests/e2e/tasks.rs`
  runs every case of the three task files with the minimum grants.
  Everything they use is settled by the decisions up to D-40.
- The expected outputs were checked on 2026-12-11 against independent
  programs: a Python script for tasks 01 and 02, and `git` itself for task
  05.

## Tasks

The numbers follow the candidate list in [../PLAN.md](../PLAN.md).

| Task | Grants | Status |
|---|---|---|
| [01 Count lines and words](./01-count-lines-words.md) | `--read` | written, runs |
| [02 Convert CSV to JSON](./02-csv-to-json.md) | `--read`, `--write` | written, runs |
| 03 Validate a JSON configuration file | `--read` | not written |
| 04 List the N largest files | `--read` | not written |
| [05 Summarize the git log by author](./05-git-log-authors.md) | `--exec` | written, runs |
| 06 Rename files that match a pattern | `--read`, `--write` | not written |
| 07 Search files for a pattern | `--read`, standard input | not written |
| 08 Collect `TODO` comments into a report | `--read`, `--write` | not written |
| 09 Read settings from environment variables | `--env` | not written |
| 10 Fetch JSON with `curl` | `--exec` | not written |

## Standard Library Operations Used So Far

The operations that the three reference solutions use are listed in
[SPEC.md section 14](../SPEC.md#14-standard-library). That list is the
standard library of the slice (D-39). An operation that no task uses is not
part of v1 (D-24).

## What The Slice Does Not Cover

The three sketches use no `enum`, no `match`, no `self` function, no generic
function declared by the user, no `import`, no `test` block, and no `Env`,
`Stdin`, or `Stderr`. They also never narrow a capability with `only`
(D-03). The implementation of the slice can leave these out until a later
task needs them. If none of the remaining seven tasks needs one of them, D-24
says it is not part of v1. At least one of the remaining tasks should narrow
a capability, because narrowing is part of promise 3.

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
