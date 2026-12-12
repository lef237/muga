# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. So were the
defaults for the eight questions that the implementation of the slice raised.
On 2026-12-12 the six defaults that tasks 04, 06, and 08 follow were
accepted and recorded as well, and so were the six that tasks 07 and 09
follow. On the same day the maintainer chose the type of a JSON value
(D-56), accepted the three defaults that task 03 follows, and decided that
a program of v1 is one file (D-61). On the same day the maintainer decided
when each question that is left is answered, and what comes after v1
(D-62). `muga test` was built after that. On the same day the maintainer
accepted the five defaults that it follows (D-63 to D-66), and decided that
`muga fmt` comes after v1 (D-67). The rows under
[Still Proposed](#still-proposed) are not settled. One of them, O-69, is
followed by the implementation already.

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

Tasks 04, 06, and 08 are the first batch of PLAN.md step 6. They needed six
questions: O-1 and O-9, which had a default, and O-54 to O-57, which came up
while the tasks were written. The implementation followed the default that
was proposed for each, and the maintainer accepted all six as proposed on
2026-12-12. Three of them had real trade-offs: O-54, O-56, and O-57. The
options that were considered are recorded with the decisions.

| Questions | Decision |
|---|---|
| O-9: `break` and `continue` | D-45 |
| O-55, and O-1 for tasks 04, 06, and 08: nine more operations, and the edges of the string operations | D-46 |
| O-54: what `only` does | D-47 |
| O-56: what `rename` does | D-48 |
| O-57: a check with wider grants than the minimum | D-49 |

On the same day the maintainer decided the type of `env.get`, which the plan
for task 09 had found unclear. It had no question number, and it is recorded
as D-50.

Tasks 07 and 09 are the second batch of PLAN.md step 6. They needed six
questions: O-1, O-24, and O-39, which had a default, and O-58 to O-60, which
came up while the tasks were written. The implementation followed the
default that was proposed for each, and the maintainer accepted all six as
proposed on 2026-12-12. Two of them had real trade-offs: O-58 and O-59. The
options that were considered are recorded with the decisions.

| Questions | Decision |
|---|---|
| O-1 for tasks 07 and 09: four more operations, and the details of `Stdin`, `Stderr`, and `Env` | D-51 |
| O-24, and O-39 except for a pattern with fields: what `match` works on, and no guards | D-52 |
| O-58: what a program reads from an `Error` | D-53 |
| O-59: the form of an arm | D-54 |
| O-60: names and arms that do nothing | D-55 |

One part of O-39 stays open: a pattern with fields, and a field under
another name. No enum that a program declares has a variant with fields,
and D-57 puts such variants after v1.

Tasks 03 and 10 are the third batch. The maintainer chose the type of a
JSON value from two sketches of task 03, before anything was implemented.
The sketches and their comparison are kept in
[tasks/03-validate-config/](./tasks/03-validate-config/comparison.md).

| Question | Decision |
|---|---|
| O-61: the type of a JSON value | D-56 |
| Variants that hold data, in the enums of a program: after v1 | D-57 |

The implementation of task 03 raised three more questions, O-62 to O-64,
and followed the default that was proposed for each. The maintainer
accepted all three as proposed on 2026-12-12. One part of each had a real
trade-off. The options that were considered are recorded with the
decisions.

| Questions | Decision |
|---|---|
| O-62: which texts `json.parse` accepts | D-58 |
| O-63: how `json.parse` fails, and how deep a text nests | D-59 |
| O-64: the edges of the five operations of a `Json` | D-60 |

On the same day the maintainer decided O-65 from a sketch of task 10: a
program of v1 is one file, and modules come after v1. The two ways that
were compared are in
[tasks/10-fetch-json/modules.md](./tasks/10-fetch-json/modules.md).

| Question | Decision |
|---|---|
| O-65: whether v1 has modules | D-61 |

The last item of step 6 asked which open questions no task needs. The
maintainer accepted the proposal for it as it was written. The proposal is
kept in [tasks/after-v1.md](./tasks/after-v1.md), with the options that
were considered.

| What was decided | Decision |
|---|---|
| The parts of SPEC.md that no task uses come after v1, and their questions wait with them | D-62 |
| The standard library of v1 is what the ten tasks use (O-1, for v1) | D-62 |
| When each open question is decided: the column **When** below | D-62 |

`muga test` is the first part of step 7 of PLAN.md. It needed the two
questions that waited for it, O-20 and O-37, and three more that came up
while it was built, O-66 to O-68. Before anything was built, `test` blocks
were drafted for the reference solutions of tasks 01, 02, 05, 06, 07, and
09, and what a fake must do comes from those drafts. The implementation
followed the default that was proposed for each question, and the
maintainer accepted all five as proposed on 2026-12-12. Four of them had
real trade-offs: O-20 in four parts, O-66, O-67, and O-68 in two parts.
The options that were considered are recorded with the decisions.

| Questions | Decision |
|---|---|
| O-20, O-37: the fakes of a test, and how they are spelled | D-63 |
| O-66: what a `test` block is | D-64 |
| O-67: what `assert` and `assert_eq` take | D-65 |
| O-68: the command `muga test` | D-66 |

The layout of the report of `muga test` is in no decision. It stays
Provisional in SPEC.md.

The maintainer decided on the same day that `muga fmt` comes after v1.
Its rules, O-12, wait with it under [Still Proposed](#still-proposed).

| What was decided | Decision |
|---|---|
| `muga fmt` comes after v1, and the rules of the formatter (O-12) wait with it | D-67 |

## Still Proposed

No task needs these questions: the ten tasks are written. O-20 and O-37
are no longer in this table: they are settled (D-63).

The **When** column says when each is decided. The maintainer accepted it
on 2026-12-12 (D-62), and moved O-12 from step 7 to the time after v1 on
the same day (D-67). The reasons are in
[tasks/after-v1.md](./tasks/after-v1.md). The defaults themselves are
still proposals: each is reviewed when its time comes.

- **after v1**: the question waits with the part that it is about, which
  is not part of v1. No reference solution uses that part, and neither
  step 7 nor step 8 needs it.
- **the maintainer**: no program answers it. The row names the latest time
  for the decision.
- **followed by default**: the implementation follows the default, and it
  waits for the maintainer's answer. It is not settled, and it is not
  recorded in DECISIONS.md. The full text is under the table.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39, D-46, D-51, and D-56 left: an operation is added only when the reference solution of a task uses it. The ten tasks are written, and task 10 added none. An operation is added after that by a new decision, when the evaluation shows that agents fail without it. | after v1 |
| O-5 | `fn(Int): Bool`. | after v1 |
| O-7 | `let _ = expr`. | after v1 |
| O-10 | A `self` function can be declared only for a record or enum of the same module. A dot call is resolved by the type of the value before the dot. The part about calls across modules waits for modules, after v1 (D-61). The first part waits for `self` functions that a program declares. | after v1 |
| O-12 | Two spaces, a line width of 100, and a trailing comma in every list that spans lines. Settle the rest when `muga fmt` is built. It waits for `muga fmt` (D-67). | after v1 |
| O-14 | No `unwrap`. `panic("message")` is added only if a task needs it. No task does. | after v1 |
| O-18 | Literals only. It waits for top-level constants. | after v1 |
| O-19 | The maintainer decides at release time. | the maintainer, at the release |
| O-21 | No. A module is a file in the directory of the entry file. It waits for modules (D-61). | after v1 |
| O-22 | None. A value of a type parameter can only be passed, stored, and returned. It waits for functions with type parameters. | after v1 |
| O-26 | What D-27 left: a trial passes when the final program meets the task's check under the task's grants. A task is solved when at least two of its three trials pass. The model is chosen at evaluation time and recorded with the results. No tasks are held out, and promise 2 has no separate test. | the maintainer, before the first trial of step 8 |
| O-27 | Keep D-25: a record field may hold a capability. The guide recommends passing capabilities as parameters. The programs of the evaluation show whether agents bundle capabilities. | the maintainer, before the release |
| O-36 | Absent from v1. | after v1 |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | after v1 |
| O-39 | What D-52 left: a field is bound under another name with `Rect { w: width, h }`. It waits with the variants that have fields (D-57). | after v1 |
| O-69 | In everything that `muga` itself prints, a control character is replaced by the mark `�`. What a program prints through `Stdout` and `Stderr` is passed on as it is. The details are under [O-69](#o-69-a-character-that-steers-a-terminal-in-what-muga-prints). | followed by default |

### O-69: A Character That Steers A Terminal, In What `muga` Prints

A person reviews what an agent wrote by reading what `muga check` prints.
An escape character, a carriage return, or a backspace in that text can
hide a line of it, or draw another line over it. The report of `muga test`
replaces such a character already (D-66). `muga check` and `muga run`
printed a line of the source and a message of an `Error` as they were.

**Proposed:** one rule for everything that `muga` itself prints, under
`muga check`, `muga run`, and `muga test`.

- **Which characters.** The control characters of Unicode: U+0000 to
  U+001F, and U+007F to U+009F. Among them are the escape character, the
  carriage return, the backspace, and the bell.
- **What stands in their place.** The mark `�` (U+FFFD), one mark for each
  character. So the marker under a line of the source still stands under
  the right column.
- **Where.** In everything that `muga` itself writes, to standard output
  and to standard error:
  - a diagnostic: its message, its line of the source, and its `fix:` line
  - the report of an `Err` from `main`: the message and each context
  - the report of a stop on a bug: the message, the line of the source,
    and the call stack
  - the report of a missing grant, and of a file without `main`
  - the report of `muga test`
  - the name of a file, wherever one of these shows it
  - an error of the command line, with the words of the command line that
    it repeats: an unknown command, an unknown option, an argument, and a
    path that cannot be read
- **What is not replaced.** What the program writes through `Stdout` and
  `Stderr`. That is the output of the program, and `muga run` passes it on
  byte for byte. The same holds for what a program writes to a file and
  what it gives to a command.
- **A line break.** `muga` writes the line breaks of a report itself, and
  text of the program does not start a line of the report.
  - A message of an `Error`, a context, and the message of a stop may have
    several lines. The line break stays, and each further line is moved in
    by two spaces. That is what the report of `muga test` does (D-66), and
    `muga run` now does the same.
  - Everything else is one line: the name of a file, a word of the command
    line, and the message and the `fix:` line of a diagnostic. A line
    break there is replaced by the mark, as the other control characters
    are.
- **A tab.** It stays in a message of an `Error`, in a context, and in the
  message of a stop. In a line of the source it is shown as one space, as
  before. Anywhere else it is replaced by the mark.
- The two values of a failed `assert_eq` stay as D-65 says: a control
  character is shown by its number, as in `\u{1b}`.
- The rule does not ask where the output goes. A report that is written
  to a file or a pipe holds the same marks.
- No exit status changes, and no layout of a report changes.

Four parts have a trade-off.

**What stands for the character.**

| Option | `ESC [ 2 K` in a line of the source | Cost |
|---|---|---|
| A. A mark | `�[2K` | The reader does not see which character it was. |
| B. Its number | `\u{1b}[2K` | The line gets longer, so the marker of a diagnostic no longer stands under what it marks. It reads like an escape of Muga, which has none. |
| C. Nothing | `[2K` | Nothing shows that a character was there. |

**Proposed: A.** It is what the report of `muga test` does, and one
character for one character keeps the columns. The values of an
`assert_eq` keep the number, because there the report shows a value as a
program writes it.

**A line break in a message of an `Error`, under `muga run`.**

| Option | `Err(error("first\nsecond"))` from `main` | Cost |
|---|---|---|
| A. It stays, and the next line is moved in by two spaces | `error: first`, then `  second` | A second line that starts with `kind:` stands where the kind of an `Error` stands. |
| B. It stays as it is, as before | `error: first`, then `second` | A message writes a line at the left edge, where the lines of `muga` start: a second `error:` line, or a line of another diagnostic. |
| C. The mark | `error: first�second` | A message that passes on what a command printed becomes one long line. |

**Proposed: A.** A message with several lines is common: when a command
fails, its message holds what the command wrote to standard error. With A
`muga run` and `muga test` have one rule. A program adds a `caused by:`
line of its own with `context`, so the only line that A lets it imitate is
`kind:`.

**The words of the command line.**

| Option | A path with an escape character that names no file | Cost |
|---|---|---|
| A. The same rule | ``muga: cannot read `a�[2K.muga`: ...`` | The one who typed the path sees a mark where their own character was. |
| B. As they are | The terminal acts on the character. | A path is not always typed by the one who reads the answer: `muga check dir` finds the names itself, and an agent writes command lines. |

**Proposed: A.** One rule without an exception. The person who runs `muga`
is trusted (D-26), and the names under a directory are not theirs.

**Which characters.**

| Option | Replaced | Cost |
|---|---|---|
| A. The control characters | U+0000 to U+001F, and U+007F to U+009F | A character that turns the direction of a line, such as U+202E, is printed as it is. So is one that does not show, such as U+200B. |
| B. Those, and the characters that turn the direction of a line or do not show | Also U+202A to U+202E, U+2066 to U+2069, U+200B to U+200F, and more | A list that someone keeps up to date. A line of the source with such a character misleads in an editor as well, and no rule about printing reaches that. |

**Proposed: A.** It is the set that the report of `muga test` and the
values of `assert_eq` have. A character of B changes how its own line
reads, and it reaches no other line. Whether a source file may hold one at
all is a question about the language, and this question does not ask it.

Misreading: someone who expects `muga run` to clean what a program prints
finds that it does not. That is quiet, and SPEC.md states it: a program
that holds `Stdout` or `Stderr` writes to the terminal of the one who runs
it. Someone who puts colours into a message of an `Error` sees a mark at
each one. That is visible at once.

What follows from it:

- What a person reads before a run cannot be redrawn by the program: the
  diagnostics, and the report of a missing grant.
- When a command fails, the colours of what it wrote to standard error
  show as marks in the message.
- A file with line ends of two characters, a carriage return and a line
  break, shows nothing new: the carriage return at the end of a line was
  never part of the line that a diagnostic shows. A message of an `Error`
  that holds such line ends shows a mark at the end of each line.
