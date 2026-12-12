# Muga v1 Task Suite

Status: ten of ten tasks written (2026-12-12). Tasks 01, 02, and 05 form
the slice that the implementation ran first (D-28). Tasks 04, 06, and 08 are
the first batch of the other seven, tasks 07 and 09 the second, and tasks 03
and 10 the third ([../PLAN.md](../PLAN.md), step 6).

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
  what they need. The maintainer accepted those defaults afterwards, each
  as it was proposed (D-45 to D-49).
- The reference solutions of tasks 07 and 09 were written by hand against
  SPEC.md and the proposed defaults. The maintainer accepted those defaults
  afterwards, each as it was proposed (D-51 to D-55).
- The reference solution of task 03 is the second of two sketches that
  were written before the maintainer chose the type of a JSON value (D-56).
  Its directory keeps both, `sketch-a.muga` and `sketch-c.muga`, and their
  [comparison](./03-validate-config/comparison.md), as the record of that
  decision. Its details followed proposed defaults, which the maintainer
  accepted afterwards (D-58 to D-60).
- The reference solution of task 10 was written as a sketch of one file,
  before the maintainer decided that a program of v1 is one file (D-61).
  It is unchanged. Its directory keeps
  [modules.md](./10-fetch-json/modules.md), which compares the two ways to
  finish the task, as the record of that decision.
- `tests/e2e/tasks.rs` runs every case of the ten task files with the
  minimum grants. Task 08 has one more run with wider grants (D-49), and
  task 10 one with a grant for another program. The checks of task 05 need
  `git`, and those of task 10 need `curl`. No check uses the network:
  `curl` reads the fixtures of task 10 through `file://` addresses.
- The expected outputs were checked against independent programs: on
  2026-12-11 a Python script for tasks 01 and 02, and `git` itself for task
  05; on 2026-12-12 a Python script for tasks 04, 06, and 08, another one
  for tasks 07 and 09, and one each for tasks 03 and 10, each written from
  the statements.
- The fixtures are compared byte for byte, and task 04 counts their bytes.
  `.gitattributes` keeps Git from changing their line endings.
- Six reference solutions end with `test` blocks, 16 tests in all: tasks
  01, 02, 05, 06, 07, and 09. They were written in step 7, to try the test
  blocks and the fakes of `muga test` on programs that exist, one task for
  each kind of capability. They follow proposed defaults (O-20, O-37, and
  O-66 to O-68 in [../DEFAULTS.md](../DEFAULTS.md)). No task statement
  asks for tests, and a program of an evaluation need not have any.
  `tests/e2e/testing.rs` runs `muga test` on each of the six.

## Tasks

The numbers follow the candidate list in [../PLAN.md](../PLAN.md).

| Task | Grants | Status |
|---|---|---|
| [01 Count lines and words](./01-count-lines-words.md) | `--read` | written, runs |
| [02 Convert CSV to JSON](./02-csv-to-json.md) | `--read`, `--write` | written, runs |
| [03 Validate a configuration file](./03-validate-config.md) | `--read` | written, runs |
| [04 List the N largest files](./04-largest-files.md) | `--read` | written, runs |
| [05 Summarize the git log by author](./05-git-log-authors.md) | `--exec` | written, runs |
| [06 Rename files that match a pattern](./06-rename-files.md) | `--read`, `--write` | written, runs |
| [07 Search files for a text](./07-search-text.md) | `--read`, standard input | written, runs |
| [08 Collect `TODO` comments into a report](./08-todo-report.md) | `--read`, `--write` | written, runs |
| [09 Read settings from environment variables](./09-env-settings.md) | `--env` | written, runs |
| [10 Fetch JSON with `curl`](./10-fetch-json.md) | `--exec` | written, runs |

## Standard Library Operations Used So Far

The operations that the ten reference solutions use are listed in
[SPEC.md section 14](../SPEC.md#14-standard-library). The part that tasks
01, 02, and 05 use is the standard library of the slice (D-39). Tasks 04,
06, and 08 added nine operations (D-46). Tasks 07 and 09 added four:
`input.read`, `err.println`, `env.get`, and `e.message` (D-50, D-51). Task
03 added six: `json.parse`, and the five operations of a `Json` (D-56).
Task 10 added none. An operation that no task uses is not part of v1
(D-24).

## What The Ten Tasks Do Not Cover

The ten reference solutions use no `self` function, no generic function
declared by the user, no `import`, no `Float`, and no variant that holds a
value in an enum of their own. The implementation leaves these out.

- Variants that hold a value come after v1 (D-57).
- `import` comes after v1: a program of v1 is one file (D-61).
- The others come after v1 as well (D-62). [after-v1.md](./after-v1.md) is
  the proposal that the maintainer accepted. It also lists what is
  implemented and used by no reference solution, all of which stays.
- For the others, D-24 says that what no task needs is not part of v1. The
  last item of step 6 records that.

Every capability is covered since the second batch: task 07 takes `Stdin`
and `Stderr`, and task 09 takes `Env`.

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
Where a point belonged to an open question, it names the decision that
settled the question afterwards.

1. **Leaving a loop early.** Task 04 stops after `N` lines, and tasks 06
   and 08 skip the files and lines that do not count. Without `break` and
   `continue`, each of these wraps the rest of the loop body in an `if`
   (D-45).
2. **A size is not a length.** Two fixtures of task 04 are not valid UTF-8,
   and one holds characters of more than one byte. `read` fails on the
   first kind and counts the second kind wrongly, so the task needs
   `files.size` (D-46).
3. **A number from the arguments.** Task 04 is the first task that reads a
   number. `to_int` returns an `Option`, so `"three"` and `"0"` take two
   different paths: `or_err` for the first, and a comparison for the second
   (D-46).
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
   the check itself (D-48).
7. **Narrowing needs a reason that a check can see.** Under the minimum
   grants no run can tell whether a program narrows. Task 08 therefore has
   one run with wider grants and a link that leads out of the source
   directory (D-49).
8. **A failure cannot be skipped.** Task 08 fails on a link that leads
   outside. It cannot skip the file and go on, because nothing reads the
   kind of an `Error` yet. Batch 2 brings that in, and the statement of
   task 08 asks for the failure, so it does not depend on it.

## Findings From The Second Batch

Tasks 07 and 09 needed no change to a settled decision (D-01 to D-50).
Where a point belonged to an open question, it names the decision that
settled the question afterwards.

1. **Going on after a failure.** Task 07 reports a file that cannot be read
   and searches the others. That needs three things at once: `match` on a
   `Result` (D-52), a way to say what the `Error` says (D-53), and `Stderr`.
   Point 8 of the first batch expected the kind of an `Error` here. The
   task needs the message only, and nothing reads the kind.
2. **The run that reads standard input still has a `--read` grant.** The
   `main` of task 07 takes `ReadFiles`, so the program does not start
   without a `--read` flag (D-35), also when it reads no file. The statement
   says so under the minimum grants. A program cannot ask for a capability
   only when it needs one.
3. **A program cannot choose its status.** Tools that search often exit with
   status 1 when nothing was found. Task 07 exits with 0 then, and with 1
   only after a failure, because a status is not a result (D-37). The
   statement names both statuses.
4. **Two streams, one order.** Task 07 writes the lines that it found to
   standard output and its reports to standard error. The checks compare
   each stream alone. For someone who reads both in one terminal, a line on
   standard error is written after everything that the program printed
   before it (D-51).
5. **An arm with two steps.** The arm of task 07 that reports a failure also
   counts it. An arm is therefore an expression or a block (D-54). The
   reference solution did not need a second function for it.
6. **An enum of three names.** Task 09 keeps the mode as
   `enum Mode { Dev, Test, Prod }`. Two defaults depend on the mode, and the
   `match` for each is three lines. No variant holds a value, so the
   implementation has only that part of D-21 (D-24).
7. **A `Result` of an `Option`.** `env.get(name)?` handles the missing
   grant, and the `match` handles the variable that is not set (D-50). The
   reference solution never writes a nested pattern (D-52).
8. **A value of an enum has no text.** Task 09 prints the mode, so it has a
   function `mode_name` with a `match`. An enum cannot be interpolated or
   compared. Watch whether agents reach for `"${mode}"` or `mode == Prod`.
   Both are compile errors that show the `match`.
9. **The empty text is a value.** `APP_NAME=` sets the variable. Task 09
   states that this is not valid, and `env.get` gives `Some("")`, so the
   program tells it apart from a variable that is not set (D-51).
10. **A missing `--env` flag is a failure at run time.** The check for a
    grant of a capability happens before the program starts, and the check
    for one variable happens at the access (D-35). Task 09 has a run for
    each.

## Findings From The Third Batch

Tasks 03 and 10 needed no change to a settled decision (D-01 to D-55). The
maintainer chose the type of a JSON value before task 03 was implemented
(D-56). Where a point belonged to an open question, it names the decision
that settled the question afterwards.

1. **A missing key and a value of the wrong kind are two answers.** Task 03
   reports them with two different lines. `fields.get(key)` answers the
   first, and `value.as_string()` the second, so the reference solution has
   a `match` inside an arm of a `match` in each of its four checks. A
   pattern still holds no other pattern (D-52).
2. **`null` is one more wrong kind.** The five operations of a `Json` give
   `None` for `null`, as for every other kind that was not asked for
   (D-56). Task 03 states that a key whose value is `null` is not missing,
   and task 10 reports an author of `null` as a value that is not an
   object. Neither needs to know that the value was `null`.
3. **A whole number is defined by how it is written.** Both statements say
   so, and one fixture of task 03 has a port of `8e3`. `as_int` follows the
   rule of `to_int` (D-60). Watch whether agents expect `8e3` or `80.0` to
   count.
4. **A list that grows through functions.** Each check of task 03 takes the
   lines so far and gives them back with its own lines, because a function
   cannot change a list of its caller (D-07). It reads well. Watch whether
   agents try to push into a parameter.
5. **Read everything, then print.** Task 10 prints nothing when one issue
   is wrong. The reference solution fills a list of records first and
   prints after that. Three of its fixtures have a correct issue before the
   wrong one, so a program that prints as it reads fails them.
6. **The checks cannot see what a program gives to `curl`.** Task 10 states
   the arguments, with `--` before the address. A program that leaves the
   `--` out passes every run. A person who reviews the program sees it in
   one line, which is promise 2 at work, and not a check.
7. **`--exec curl` reads files.** No run of task 10 has a `--read` grant,
   and every run reads a fixture, because `curl` reads it. This is the wide
   grant that D-26 describes, shown by a task.
8. **Strings are joined in a loop, for the third time.** Task 10 joins the
   labels with `, `, as task 06 joins the pieces of a path and task 08 the
   pieces of a note. There is still no `join` (D-24). Watch whether agents
   reach for it.
9. **No task needed a second file.** The longest reference solution, task
   03, has 127 lines of code. A program of v1 is one file (D-61).
