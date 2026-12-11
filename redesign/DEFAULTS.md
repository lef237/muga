# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. The rows under
[Raised By The Implementation](#raised-by-the-implementation) and
[Still Proposed](#still-proposed) are not settled.

This file follows D-28. It proposes one default for every open question in
[SPEC.md](./SPEC.md). The maintainer changes the defaults they disagree with.
The rest are then recorded in [DECISIONS.md](./DECISIONS.md) and folded into
SPEC.md.

## Accepted

The seven questions with real trade-offs were accepted one option each. The
options that were considered are recorded with each decision.

| Question | Decision |
|---|---|
| O-4: constructors, patterns, and qualified variants | D-29 |
| O-2, O-23, O-44: empty collections, maps, and local types | D-30 |
| O-28: the cost of value updates | D-31 |
| O-30: namespaces | D-32 |
| O-31: element access | D-33 |
| O-34: `?` and `return` inside anonymous functions | D-34 |
| O-41: what `main` requests | D-35 |

The other 18 defaults that the slice needs were accepted as one batch.

| Questions | Decision |
|---|---|
| O-3, O-6, O-11, O-16, O-32, O-33, O-42, O-43, O-45: syntax details | D-36 |
| O-8, O-13, O-17, O-35: numbers, exit statuses, diagnostics, output failures | D-37 |
| O-15, and the rest of O-25: paths and child processes | D-38 |
| O-40, and O-1 for the slice: the standard library | D-39 |
| O-29: the review gate | D-40 |

## Raised By The Implementation

Implementing the slice raised eight questions that the decisions do not
answer (O-46 to O-53). The implementation follows the default proposed here
for each, so that the three tasks run. None is settled until the maintainer
accepts it.

### O-46: The Order Of Strings

Task 05 sorts authors with `a.name < b.name` when two counts are equal.

| Option | `"Zoe" < "adam"` | `"Eve" < "Émile"` | Notes |
|---|---|---|---|
| A. By Unicode scalar value | `true` | `true` | The same as comparing the UTF-8 bytes. The same on every machine. |
| B. Ignoring case, then A | `false` | `true` | Needs the Unicode case tables, and a rule for strings that differ only in case. |
| C. By the locale of the machine | depends | depends | The same program prints a different order on another machine. |

**Proposed: A.** A reviewer can predict the result without knowing the
machine, and the expected output of a task stays the same everywhere. It
needs no tables. If a later task needs an order for people to read, that task
adds an operation with its own name (D-24), and `<` keeps one meaning.

Misreading: someone who expects B gets uppercase names before lowercase
names. Nothing fails, so the guide must state the order in one line.

### O-47: The Exit Status After The Reader Closes The Pipe

D-37 says that the program ends quietly, as in `tool | head -1`.

| Option | Status | Notes |
|---|---|---|
| A. Success | 0 | The reader got everything it asked for. A shell with `pipefail` does not report a failure. |
| B. Failure | 1 | The same status as an `Err` from `main`, but nothing is written to standard error. |
| C. As if a signal ended it | 141 | What a shell reports for a program ended by the pipe signal. It adds a fifth status to the table of D-37. |

**Proposed: A.** Ending quietly and reporting a failure contradict each
other: a script that checks the status would see a failure with no message.
The work that the program skips is only output that nobody reads.

What A costs: a program that writes a file after its last line of output does
not write it, and the status is still 0. If a task shows that this matters,
this question comes back.

### O-53: A Symbolic Link That Leads Out Of The Grants, In `walk`

`files.walk("input")` meets `input/report -> /srv/reports/today.txt`, and
only `--read input` was granted. `files.read` on that path is refused in
every option (D-38).

| Option | `walk` returns | Notes |
|---|---|---|
| A. List it when it leads to a file | `input/report` among the paths | A program that reads every path fails with `PermissionDenied`, and the message names the link. To decide, `walk` asks the system what the link leads to. |
| B. Skip it | the other paths | The program runs, and its result silently leaves the file out. |
| C. Fail | an `Err` of kind `PermissionDenied` | No program can list a directory that holds such a link, even one that would not read it. |

**Proposed: A.** The person who runs the tool learns that the directory
reaches outside what they granted, and decides between a second grant and
removing the link. B hides that. C stops tools that only print names.

What A costs: `walk` tells the program whether a link that was already in the
directory leads to a file, for a target outside the grants. It reads nothing
from the target. A program cannot create links in the slice.

### The Other Five

| ID | Proposed default |
|---|---|
| O-48 | `==` and `!=` accept `Int`, `Bool`, and `String`. `<`, `<=`, `>`, and `>=` accept `Int` and `String`. Every other type is a compile error. Lists, maps, records, and options are compared by hand until a task needs more (D-24). |
| O-49 | A `let` binding and a parameter of a named function must be used. The variable of a `for` loop and a parameter of an anonymous function may stay unused: `for i in 0..3 { ... }` only repeats, and a function passed to an operation must take every argument that the operation gives it. |
| O-50 | `return` always takes a value. In a function that returns `Unit`, it is `return unit`, in the same way that `: Unit` is never omitted (D-36). |
| O-51 | `muga check` exits with 0 when it has no diagnostic, with 1 when it has one or more, and with 2 when it cannot start: a path that cannot be read, a directory with no `.muga` file, or a bad command line. |
| O-52 | The standard error of a child that exits with status 0 is dropped. Output that is not valid UTF-8 is an `Err` with the kind `InvalidData`. |

## Still Proposed

No slice task needs these. Each row is reviewed when the work that needs it
is sketched (PLAN.md step 6 and step 7), so that the answer rests on a real
program.

The **When** column says what that work is:

- **later**: a later task, `muga test`, or `muga fmt`.
- **after v1**: not part of v1.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39 left: an operation is added only when the reference solution of a task uses it. This includes the file operations and file name patterns of task 06. | later |
| O-5 | `fn(Int): Bool`. | later |
| O-7 | `let _ = expr`. | later |
| O-9 | Both exist. They act on the innermost loop, and there are no labels. | later |
| O-10 | A `self` function can be declared only for a record or enum of the same module. A dot call is resolved by the type of the value before the dot. | later |
| O-12 | Two spaces, a line width of 100, and a trailing comma in every list that spans lines. Settle the rest when `muga fmt` is built. | later |
| O-14 | No `unwrap`. `panic("message")` is added only if a task needs it. | later |
| O-18 | Literals only. | later |
| O-19 | The maintainer decides at release time. | later |
| O-20 | Settle when `muga test` is built. Starting point: a standard module that can be used only inside `test` blocks, as in `fake.files(...)`. | later |
| O-21 | No. A module is a file in the directory of the entry file. | later |
| O-22 | None. A value of a type parameter can only be passed, stored, and returned. | later |
| O-24 | No guards. | later |
| O-26 | What D-27 left: a trial passes when the final program meets the task's check under the task's grants. A task is solved when at least two of its three trials pass. The model is chosen at evaluation time and recorded with the results. No tasks are held out, and promise 2 has no separate test. | later |
| O-27 | Keep D-25: a record field may hold a capability. The guide recommends passing capabilities as parameters. | later |
| O-36 | Absent from v1. | after v1 |
| O-37 | No. Test fakes get another spelling (O-20). | later |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | later |
| O-39 | `match` works on enums only, including `Option` and `Result`. A literal pattern is an error that suggests `if`. A field is bound under another name with `Rect { w: width, h }`. Patterns do not nest. | later |
