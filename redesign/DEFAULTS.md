# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. So were the
defaults for the eight questions that the implementation of the slice raised.
The rows under [Still Proposed](#still-proposed) are not settled. Six of
them are already followed by the implementation of tasks 04, 06, and 08
(2026-12-12). They are described under
[Followed By The Implementation](#followed-by-the-implementation), and they
wait for the maintainer.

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

Implementing the slice raised eight more questions, O-46 to O-53. The
implementation followed the default that was proposed for each, and the
maintainer accepted all eight as proposed. Three of them had real trade-offs:
O-46, O-47, and O-53. The options that were considered are recorded with the
decisions.

| Questions | Decision |
|---|---|
| O-46, O-48: the order of strings, and the types that `==` and `<` accept | D-41 |
| O-47, O-51: the exit status after a closed pipe, and the statuses of `muga check` | D-42 |
| O-49, O-50: which bindings must be used, and `return` without a value | D-43 |
| O-52, O-53: the output of a child process, and links that lead out of the grants | D-44 |

## Followed By The Implementation

Tasks 04, 06, and 08 are the first batch of PLAN.md step 6. They need six of
the open questions: O-1 and O-9, which had a default, and O-54 to O-57,
which came up while the tasks were written. The implementation follows the
default proposed here for each, so that the three tasks run. None is settled
until the maintainer accepts it, and none is recorded in DECISIONS.md.

### O-1: Nine More Operations

Each one is used by a reference solution (D-24).

| Operation | Used by | Proposed meaning |
|---|---|---|
| `text.split(separator): List[String]` | 06, 08 | The pieces between the separators. See O-55 for the edges. |
| `text.trim(): String` | 08 | Without the `White_Space` characters at both ends. |
| `text.contains(part): Bool` | 06, 08 | Whether `part` occurs. The empty string occurs in every text. |
| `text.replace(from, to): String` | 06 | Every occurrence, from left to right. |
| `text.to_int(): Option[Int]` | 04 | See O-55 for what it accepts. |
| `files.size(path): Result[Int]` | 04 | The size in bytes. It follows a link, and it needs the grant that `read` needs. |
| `files.only(path): ReadFiles` | 08 | See O-54. |
| `out_files.only(path): WriteFiles` | 06 | See O-54. |
| `out_files.rename(from, to): Result[Unit]` | 06 | See O-56. |

- Task 04 needs `size` because two of its files are not valid UTF-8, so
  `read` fails on them, and because the size of a text is not its number of
  characters.
- O-1 expected file name patterns for task 06. The task takes a plain text
  to look for, so `contains` and `replace` are enough, and no pattern
  language is proposed.
- No reference solution uses `starts_with`, `ends_with`, `join`, `index_of`,
  or a string length, so none is added.

### O-9: `break` And `continue`

The default stands as proposed: both exist, they act on the innermost loop,
and there are no labels. Task 04 uses `break`, and tasks 06 and 08 use
`continue` to skip the files and lines that do not count.

The implementation adds three details:

- `break` takes no value, because a loop gives no value (SPEC.md section
  8).
- Each is an expression of the type that `return` has (D-36), so
  `let label = if done { break } else { "more" }` is allowed, and nothing can
  be built on one: `(break).x` is an error.
- Inside an anonymous function, neither can act on a loop around the
  function (in line with D-34).

Misreading: `break outer` and `break value` exist in other languages. Both
are compile errors that say `break` takes no label and no value.

### O-54: What `only` Does

D-03 says that narrowing returns a capability with less authority. It does
not say what happens when the path lies outside the grants, how a path is
written afterwards, or what a second `only` means. Task 08 calls
`report(files.only(src), src)`, and task 06 calls `out_files.only(dir)`.

| Option | `files.only("data")` with `--read .` | Reading `data/a.txt` afterwards | With `--read src` only |
|---|---|---|---|
| A. A limit that is checked at each access | a `ReadFiles` | `inside.read("data/a.txt")` | a `ReadFiles` that reaches nothing; each access is an `Err` |
| B. A check when `only` runs | `Result[ReadFiles]` | `inside.read("data/a.txt")` | `only` returns an `Err` |
| C. A new root | a `ReadFiles` | `inside.read("a.txt")` | as A or B |

**Proposed: A.**

- An access must lie under the path of every `only` and under a grant. Each
  is checked in the two forms of D-38: as written, and after symbolic links
  are resolved. So a link under `data` that leads outside `data` is refused,
  also when a grant covers where it leads. This is what task 08 checks.
- `only` on a narrowed capability adds a limit. Nothing removes one, so a
  function that receives a narrowed capability cannot widen it.
- The path of `only` is resolved when `only` runs.
- The `Err` names the path that was given to `only`, so the reader of the
  message knows that a wider grant would not help.

Why not B: a path can be partly covered, as `only(".")` is with
`--read src`. Then "outside the grants" has no single answer at the time of
`only`, and every narrowing would need a `?`. Why not C: the paths that
`walk` returns and the paths in the arguments are written from the working
directory, and under C they would stop working on the narrowed capability.

Misreading: someone who expects C writes `inside.read("a.txt")`. That is an
`Err` whose message says that `a.txt` is outside `data`. Someone who expects
B sees no failure at `only`, and the first access fails with the same kind
of message. Both are loud.

`commands.only("git")` stays as SPEC.md has it, provisional and not
implemented, until a task uses it.

### O-55: The Edges Of The String Operations

Languages differ on these, so each needs an answer.

| Case | Proposed | What else exists |
|---|---|---|
| `"a,,b".split(",")` | `["a", "", "b"]`: empty pieces are kept | dropping empty pieces |
| `"".split(",")` | `[""]`: one piece more than there are separators, with no exception | `[]` |
| `"abc".split("")` | stops the program, and the message names `chars()` | the characters; an `Err` |
| `"aaa".replace("aa", "b")` | `"ba"`: every occurrence, from left to right | only the first occurrence |
| `"abc".replace("", "-")` | stops the program | `"-a-b-c-"` |
| `" 5".to_int()`, `"5 ".to_int()` | `None` | `Some(5)` |
| `"+5".to_int()`, `"1_000".to_int()`, `"0x10".to_int()` | `None` | `Some(...)` |
| `"12abc".to_int()` | `None` | `Some(12)` |
| a number that does not fit in an `Int` | `None` | stopping the program |

- An empty separator and an empty text to replace are bugs in the program,
  like an index out of range (D-33), so they stop it.
- `to_int` accepts digits, with `-` in front for a negative number. That
  covers every text that interpolation writes for an `Int`. A text from the
  outside is trimmed first, as in `text.trim().to_int()`.

Misreading: two of these are quiet. Someone who expects `"".split(",")` to
be empty gets one empty piece, and someone who expects `replace` to change
only the first occurrence gets all of them. The guide states both in the
table of the standard library. The other rows fail loudly: a stop, or a
`None` that the program must handle.

### O-56: What `rename` Does

Task 06 renames files inside a directory.

| Option | `rename("a.txt", "b.txt")` when `b.txt` exists | Notes |
|---|---|---|
| A. It fails | an `Err`, and both files are unchanged | The program decides what to do. |
| B. It replaces `b.txt` | `b.txt` now holds the content of `a.txt` | What the operating system does. A file is lost without a message. |
| C. A second operation replaces | `rename` fails, and another operation overwrites | Added when a task needs it (D-24). |

**Proposed: A**, and C if a task ever needs to replace.

- Both paths need a write grant. No read grant is needed, because the
  content is not read.
- A directory is not renamed: it would move every file under it in one
  step. A symbolic link is renamed itself, and what it leads to is not
  touched.
- The check that `to` is free and the rename are two steps. Another process
  can create `to` in between, and then it is replaced. That race is outside
  the threat model, like the one in D-38.
- A program with a write grant and no read grant learns from the `Err`
  whether a path under that grant exists. `write` already shows this for a
  directory.

Misreading: someone who expects B gets an `Err` that says the new path
exists already. That is loud. Under B, someone who expects A would lose a
file quietly.

### O-57: A Check With Wider Grants Than The Minimum

D-24 says that the tasks are solved with the minimum necessary grants, and
the checks of every task run under them. Under the minimum grants no check
can tell whether a program narrows a capability, because the grant already
stops what `only` would stop. PLAN.md asks that at least one task narrows.

Task 08 has a fourth run for this. A symbolic link under the source
directory leads to a file outside it, and the run gets `--read . --write .`.
The statement says that the program must read nothing outside the source
directory, and that it must fail on such a link. Only a program that calls
`files.only(src)` passes.

| Option | What it tests | Cost |
|---|---|---|
| A. The run is part of task 08 | That an agent narrows when the task asks it to keep a boundary. | One run of one task leaves the minimum grants. |
| B. The reference solution narrows, and no run checks it | Nothing. An agent that never narrows passes every task. | `only` is in v1 only because a reference solution chose to use it. |
| C. A test of its own in the evaluation (step 8) | The same as A, outside the ten tasks. | The task suite stops being the whole definition of done (D-24). |

**Proposed: A.** The statement names the boundary, so the run tests the task
and not a hidden rule. Taking the run out again is a change of one test and
one paragraph.

## Still Proposed

Each row is reviewed when the work that needs it is sketched (PLAN.md step 6
and step 7), so that the answer rests on a real program.

The **When** column says what that work is:

- **now**: tasks 04, 06, and 08 need it, and the implementation follows the
  default. The section above gives the details.
- **later**: a later task, `muga test`, or `muga fmt`.
- **after v1**: not part of v1.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39 left: an operation is added only when the reference solution of a task uses it. Tasks 04, 06, and 08 added nine. The other four tasks add the rest. | now, and later |
| O-5 | `fn(Int): Bool`. | later |
| O-7 | `let _ = expr`. | later |
| O-9 | Both exist. They act on the innermost loop, and there are no labels. | now |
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
| O-54 | `only` never fails. An access must lie under the path of every `only` and under a grant, each checked as D-38 checks a grant. Paths are still written from the working directory. | now |
| O-55 | `split` keeps empty pieces, and `"".split(",")` is one empty piece. An empty separator and an empty text to replace stop the program. `replace` changes every occurrence. `to_int` accepts digits with an optional `-`, and gives `None` for everything else. | now |
| O-56 | `rename` fails when something exists at the new path. Both paths need a write grant and no read grant. A directory is not renamed, and a symbolic link is renamed itself. | now |
| O-57 | Yes, when the statement names the boundary that the run tests. Task 08 has one such run. | now |
