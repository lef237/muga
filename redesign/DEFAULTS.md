# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. So were the
defaults for the eight questions that the implementation of the slice raised.
On 2026-12-12 the six defaults that tasks 04, 06, and 08 follow were
accepted and recorded as well, and so were the six that tasks 07 and 09
follow. On the same day the maintainer chose the type of a JSON value
(D-56). The defaults under
[Followed By The Implementation](#followed-by-the-implementation) and the
rows under [Still Proposed](#still-proposed) are not settled.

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

## Followed By The Implementation

Tasks 03 and 10 are the third batch of PLAN.md step 6. The maintainer chose
the type of a JSON value before anything was implemented (D-56), and put
variants that hold data after v1 (D-57).

The implementation of task 03 raised three more questions, O-62 to O-64.
It follows the default proposed here for each, so that the task runs. None
is settled until the maintainer accepts it, and none is recorded in
DECISIONS.md. One part of each has a real trade-off, and that part has its
options below.

A fourth question, O-65, is about task 10 and `import`. Nothing follows it
yet. It is in the table under [Still Proposed](#still-proposed).

### O-62: Which Texts `json.parse` Accepts

**Proposed:** the text is JSON as RFC 8259 defines it, and nothing more.

- One value fills the whole text. Spaces, tabs, and line breaks may stand
  around it. The empty text, and anything after the value, is a failure.
- What other notations add is a failure: a comment, a `,` before a closing
  bracket, a string between `'`, a key without quotes, `NaN`, `Infinity`,
  `+1`, `.5`, `01`, and `True`.
- A string takes the escapes of JSON. Two `\u` escapes that write one
  character as a pair are joined. One half of a pair alone is a failure,
  because a `String` holds whole characters. A line break or another
  control character inside a string is a failure, as JSON says.
- A number of any size is accepted. What a program can read from it is
  O-64.
- A byte order mark at the start is a failure that names it. `json.parse`
  takes a text, and a text has no such mark.

The part with a trade-off is an object that has the same key twice, as in
`{"port": 80, "port": 8080}`. RFC 8259 says that the keys should differ, and
it leaves open what a reader does.

| Option | `{"port": 80, "port": 8080}` | Cost |
|---|---|---|
| A. A failure | `Err`: the key `port` is in the object twice | A text that other tools read is refused. |
| B. The last value | `8080` | Quiet. A program that checks the file sees one value, and a tool that keeps the first sees the other. |
| C. The first value | `80` | Quiet in the same way. |

**Proposed: A.** A `Map` holds a key once, so B and C both drop a value
without a word. Task 03 checks a file that another program will read. With
B or C it would report `ok` for a file whose meaning depends on the reader.
No fixture has the same key twice, and the statement of task 03 says so.

Misreading: someone who expects the last value to win, or the first, gets
an `Err` that names the key and the place. Someone whose file has comments
or a `,` before `}` gets an `Err` that says JSON has none. All of them are
loud.

### O-63: How `json.parse` Fails, And How Deep A Text Nests

**Proposed:**

- A text that is not JSON gives an `Err` of the kind `InvalidData`. Its
  message is `line 3, column 8: ` and what is wrong there, as in
  `expected a value, found ...`. Lines and columns count from 1, and a
  column counts characters.
- It reports the first problem only, as a parser does.
- A program adds what the text was with `.context(...)`, as task 03 does
  with the path.

The part with a trade-off is how deep lists and objects may nest. Freeing a
nested value uses the stack of the evaluator, one level after the other.
PLAN.md noted in step 4 that a value never nests deeper than its type, and
that JSON needs a limit or another way to free values. Reading is not the
problem: the reader keeps the lists and objects that are open in memory,
and it does not call itself.

| Option | A text of 100,000 `[` | Cost |
|---|---|---|
| A. A limit of 100, and a failure beyond it | `Err`: the text nests deeper than 100 lists and objects | A text that nests deeper cannot be read. |
| B. A larger limit, such as 10,000 | `Err` | The evaluator must keep more of its stack free for one operation, on every run. |
| C. No limit | A value | Freeing must work without recursion as well, which is more code for a case no task has. |

**Proposed: A.** A text that a person or a service writes nests a few
levels deep. Task 03 nests three. The limit is a constant, so it is the
same on every machine, and a hostile text gives an `Err` and never a
crash.

Misreading: someone whose text nests deeper gets an `Err` that names the
limit. That is loud.

### O-64: The Edges Of The Five Operations

**Proposed:**

- No operation converts. `as_string()` gives `None` for `7`, and `as_int()`
  gives `None` for `"7"`. `as_bool()` gives `Some` for `true` and `false`
  only: `0`, `"true"`, and `null` give `None`.
- `null` gives `None` from each of the five (D-56).
- `as_int()` gives `None` for an integer that does not fit an `Int`. It
  never wraps around, and it never gives the nearest number.
- `-0` is `0`.
- What `as_object()` and `as_list()` give are an ordinary `Map` and `List`.
  An update of one gives a new value, and the `Json` stays as it was
  (D-31).
- A `Json` is passed, returned, and kept in lists, maps, and records. The
  other uses are compile errors, each with a fix: `==`, `${...}`, `match`,
  `for`, brackets, a field, a key of a map, and `json.encode`.

The part with a trade-off is a number that is written with a fraction or an
exponent, and whose value is whole: `80.0` and `8e3`.

| Option | `as_int()` of `80.0` | Cost |
|---|---|---|
| A. `None`: only digits, with an optional `-`, are an `Int` | `None` | `80.0` is not read as the number that it equals. |
| B. `Some(80)`: the value decides | `Some(80)` | `8e3`, `1e400`, and `0.1e1` need rules for when a value is whole and fits. The answer no longer follows from how the number is written. |

**Proposed: A.** It is the rule of `text.to_int()` (D-46), so the two agree.
The statement of task 03 defines a whole number this way, and a fixture has
a port of `8e3`.

Misreading: someone who expects `80.0` to be `80` gets `None`. The type
makes the program handle it, but the reason is not shown, so this one is
quiet. The guide states it. Someone who expects a large integer to be cut to
64 bits gets `None`, and never a wrong number.

## Still Proposed

Each row is reviewed when the work that needs it is sketched (PLAN.md step 6
and step 7), so that the answer rests on a real program.

The **When** column says what that work is:

- **now**: the third batch needs it. The implementation of task 03 follows
  O-62 to O-64. Nothing follows O-65 yet: task 10 waits for it.
- **later**: task 10 once it is implemented, `muga test`, `muga fmt`, or the
  evaluation.
- **after v1**: not part of v1.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39, D-46, D-51, and D-56 left: an operation is added only when the reference solution of a task uses it. Task 10 is the one task that is left, and its sketch uses no operation that is not in the list. | later |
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
| O-39 | What D-52 left: a field is bound under another name with `Rect { w: width, h }`. It waits with the variants that have fields (D-57). | after v1 |
| O-62 | JSON as RFC 8259 defines it, and nothing more. An object with the same key twice is a failure. See [above](#o-62-which-texts-jsonparse-accepts). | now |
| O-63 | An `Err` of the kind `InvalidData` that names the line and the column of the first problem. A text that nests deeper than 100 lists and objects is a failure. See [above](#o-63-how-jsonparse-fails-and-how-deep-a-text-nests). | now |
| O-64 | No operation converts. `as_int()` gives `None` for `80.0`, for `8e3`, and for an integer that does not fit an `Int`. See [above](#o-64-the-edges-of-the-five-operations). | now |
| O-65 | A program of v1 is one file, and modules come after v1. D-14 stays the design for them. Task 10 is written as one file. The two ways, what each costs, and the reasons are in [tasks/10-fetch-json/modules.md](./tasks/10-fetch-json/modules.md). | now |
