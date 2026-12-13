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
`muga fmt` comes after v1 (D-67). On the same day the maintainer accepted
the default for what `muga` prints of a character that steers a terminal
(D-68), which `muga check` and `muga run` follow. On the same day, before
the first trial of the evaluation, the maintainer accepted the default for
the rest of the evaluation protocol and chose the model (D-69). On
2026-12-13, after the first run of the evaluation, the maintainer decided
that the guide gets nine additions and that the suite runs again on it
(D-70), and that the language of v1 does not change (D-71). The second
run passed as the first did, and it settled no question here. The rows
under [Still Proposed](#still-proposed) are not settled.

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

The review of `muga test` left one question: what `muga check` and
`muga run` do with a character that steers a terminal in what they print.
It became O-69. The implementation followed the default that was proposed
for it, and the maintainer accepted it as proposed on 2026-12-12. Four
parts of it had a real trade-off: what stands for the character, a line
break in a message of an `Error`, the words of the command line, and which
characters. The options that were considered are recorded with the
decision.

| Question | Decision |
|---|---|
| O-69: a character that steers a terminal, in what `muga` prints | D-68 |

Step 8 of PLAN.md starts with one question: what D-27 left of the
evaluation protocol, O-26. The maintainer accepted its default as it was
proposed on 2026-12-12, before the first trial, and chose the model that
the default leaves to that time: Claude Sonnet 5.5, the model of the
slice. The options that were considered are recorded with the decision.

| Question | Decision |
|---|---|
| O-26: how a trial and three trials count, the model, held-out tasks, and a test for promise 2 | D-69 |

## Still Proposed

No task needs these questions: the ten tasks are written. O-20 and O-37
are no longer in this table: they are settled (D-63). So is O-26 (D-69).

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

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39, D-46, D-51, and D-56 left: an operation is added only when the reference solution of a task uses it. The ten tasks are written, and task 10 added none. An operation is added after that by a new decision, when the evaluation shows that agents fail without it. In the first run no agent failed without one, and v1 gets none (D-71). | after v1 |
| O-5 | `fn(Int): Bool`. | after v1 |
| O-7 | `let _ = expr`. | after v1 |
| O-10 | A `self` function can be declared only for a record or enum of the same module. A dot call is resolved by the type of the value before the dot. The part about calls across modules waits for modules, after v1 (D-61). The first part waits for `self` functions that a program declares. | after v1 |
| O-12 | Two spaces, a line width of 100, and a trailing comma in every list that spans lines. Settle the rest when `muga fmt` is built. It waits for `muga fmt` (D-67). | after v1 |
| O-14 | No `unwrap`. `panic("message")` is added only if a task needs it. No task does. | after v1 |
| O-18 | Literals only. It waits for top-level constants. | after v1 |
| O-19 | The maintainer decides at release time. | the maintainer, at the release |
| O-21 | No. A module is a file in the directory of the entry file. It waits for modules (D-61). | after v1 |
| O-22 | None. A value of a type parameter can only be passed, stored, and returned. It waits for functions with type parameters. | after v1 |
| O-27 | Keep D-25: a record field may hold a capability. The guide recommends passing capabilities as parameters. The programs of the evaluation show whether agents bundle capabilities. None of the sixty programs of its two runs puts a capability into a record field. | the maintainer, before the release |
| O-36 | Absent from v1. | after v1 |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | after v1 |
| O-39 | What D-52 left: a field is bound under another name with `Rect { w: width, h }`. It waits with the variants that have fields (D-57). | after v1 |
