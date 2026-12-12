# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. So were the
defaults for the eight questions that the implementation of the slice raised.
On 2026-12-12 the six defaults that tasks 04, 06, and 08 follow were
accepted and recorded as well, and so were the six that tasks 07 and 09
follow. The rows under [Still Proposed](#still-proposed) are not settled.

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
another name. No enum that a program declares has a variant with fields yet
(D-52).

## Still Proposed

Each row is reviewed when the work that needs it is sketched (PLAN.md step 6
and step 7), so that the answer rests on a real program.

The **When** column says what that work is:

- **now**: task 03 needs it, and its reference solution waits for the
  answer. Nothing is implemented.
- **later**: a later task, `muga test`, or `muga fmt`.
- **after v1**: not part of v1.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39, D-46, and D-51 left: an operation is added only when the reference solution of a task uses it. The other two tasks add the rest. | later |
| O-5 | `fn(Int): Bool`. | later |
| O-7 | `let _ = expr`. | later |
| O-10 | A `self` function can be declared only for a record or enum of the same module. A dot call is resolved by the type of the value before the dot. | later |
| O-12 | Two spaces, a line width of 100, and a trailing comma in every list that spans lines. Settle the rest when `muga fmt` is built. | later |
| O-14 | No `unwrap`. `panic("message")` is added only if a task needs it. | later |
| O-18 | Literals only. | later |
| O-19 | The maintainer decides at release time. | later |
| O-20 | Settle when `muga test` is built. Starting point: a standard module that can be used only inside `test` blocks, as in `fake.files(...)`. | later |
| O-21 | No. A module is a file in the directory of the entry file. | later |
| O-22 | None. A value of a type parameter can only be passed, stored, and returned. | later |
| O-26 | What D-27 left: a trial passes when the final program meets the task's check under the task's grants. A task is solved when at least two of its three trials pass. The model is chosen at evaluation time and recorded with the results. No tasks are held out, and promise 2 has no separate test. | later |
| O-27 | Keep D-25: a record field may hold a capability. The guide recommends passing capabilities as parameters. | later |
| O-36 | Absent from v1. | after v1 |
| O-37 | No. Test fakes get another spelling (O-20). | later |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | later |
| O-39 | What D-52 left: a field is bound under another name with `Rect { w: width, h }`. | later |
| O-61 | A value that only operations look into: `json.parse(text): Result[Json]`, and `as_object`, `as_list`, `as_string`, `as_int`, and `as_bool`, each of which gives an `Option`. The options, two sketches of task 03, and the reasons are in [tasks/03-validate-config/comparison.md](./tasks/03-validate-config/comparison.md). | now |
