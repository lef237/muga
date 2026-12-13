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
run passed as the first did, and it settled no question here. On the same
day, after the second run, the maintainer decided O-27, and did not take
its default: a record field holds no capability (D-72). The rows under
[Still Proposed](#still-proposed) are not settled. Two of them, O-70 and
O-71, are followed by the implementation already.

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

O-27 was the question about the language that D-62 left for the time
before the release. Its default was to keep D-25: a record field may hold
a capability. The maintainer decided it on 2026-12-13, after the two runs
of the evaluation, and chose the other option of the proposal: in v1 a
record field holds no capability. The options are in
[tasks/after-v1.md](./tasks/after-v1.md), and the decision records the
one that was not chosen.

| Question | Decision |
|---|---|
| O-27: whether a record field may hold a capability | D-72 |

The words of D-72 leave four details open, O-70 to O-73. Each has a
default under [Still Proposed](#still-proposed), and the implementation
follows two of them.

## Still Proposed

No task needs these questions: the ten tasks are written. O-20 and O-37
are no longer in this table: they are settled (D-63). So are O-26 (D-69)
and O-27 (D-72).

The **When** column says when each is decided. The maintainer accepted it
on 2026-12-12 (D-62), and moved O-12 from step 7 to the time after v1 on
the same day (D-67). The reasons are in
[tasks/after-v1.md](./tasks/after-v1.md). The defaults themselves are
still proposals: each is reviewed when its time comes. The rows of O-70 to
O-73 are new since then, and their **When** is part of what is proposed.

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
| O-36 | Absent from v1. | after v1 |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | after v1 |
| O-39 | What D-52 left: a field is bound under another name with `Rect { w: width, h }`. It waits with the variants that have fields (D-57). | after v1 |
| O-70 | The rule of D-72 covers the whole type of a field: a capability inside a `List`, a `Map`, an `Option`, or a `Result` is the same compile error, at any depth. The details are under [O-70](#o-70-a-capability-inside-the-type-of-a-field). | followed by default |
| O-71 | The rule of D-72 has no exception for a test: a test passes its fakes as arguments, and keeps none in a record. The details are under [O-71](#o-71-a-record-that-only-a-test-builds). | followed by default |
| O-72 | The data of a variant holds no capability, as a field of a record holds none. It waits with the variants that hold data (D-57). The details are under [O-72](#o-72-the-data-of-a-variant). | after v1 |
| O-73 | A function that is kept, or passed to a function of the program, uses no capability from outside its body. It waits with function types (D-62). The details are under [O-73](#o-73-a-function-that-captured-a-capability). | after v1 |

The four questions below came up when D-72 was implemented. D-72 says that
a record field holds no capability, and its example is a field whose type
is a capability type. Each question asks how far that rule reaches.

### O-70: A Capability Inside The Type Of A Field

A field can hold a capability inside another type:

```muga
record Sources { all: List[ReadFiles], spare: Option[WriteFiles] }

fn first(sources: Sources, path: String): Result[String] {
  sources.all[0].read(path)
}
```

The signature of `first` names `Sources`, and `first` reads a file. Before
D-72 a program with these two declarations ran.

| Option | What it means | Cost |
|---|---|---|
| A. The rule covers the whole type of a field | A field whose type names a capability type is the compile error of D-72, also when the name stands inside a `List`, a `Map`, an `Option`, or a `Result`, and inside several of them. | A record holds no list of capabilities either. Such a list is a parameter, as in `sources: List[ReadFiles]`. |
| B. The rule covers a field that is a capability, and nothing more | `record Sources { all: List[ReadFiles] }` compiles. | A list of one element passes the rule of D-72. Promise 2 rests on a habit again. |

**Proposed: A.**

- The reason of D-72 is what a signature shows, and `Sources` shows as
  little as `Tools` does.
- The proposal that D-72 chose from says that a list of one type, as in
  `List[ReadFiles]`, stays allowed, "because the signature still shows the
  type". That holds for a parameter. In a field, no signature shows it.
- With A, one argument covers all of v1. A function reaches a capability
  only through a parameter. A parameter of a capability type shows it in
  the signature, and so does one of a `List`, a `Map`, an `Option`, or a
  `Result` that names the type. A record holds none. A variant holds no
  data (D-57), and no program names a function type (D-62). So every
  capability type that a function can use stands in its signature.
- B is what allowing more later gives, and that breaks no program. A after
  a release with B breaks every program that used the form (D-62).

Misreading: someone who puts the capability into a list to get past the
error gets the same error. That is loud.

What follows from it:

- The diagnostic names the type of the field and the capability inside
  it, as in "has the type `List[ReadFiles]`, which holds the capability
  `ReadFiles`". Its marker stands under the name of the capability.
- A record that holds such a record gets no second diagnostic.
- A parameter, a return type, and a local variable hold capabilities
  inside another type as before.

### O-71: A Record That Only A Test Builds

A fake is a value of its capability type (D-63). A test could keep its
fakes in one record:

```muga
record World { files: ReadFiles, out: Stdout }

fn show(world: World, path: String): Result[Unit] {
  world.out.println(world.files.read(path)?)
  Ok(unit)
}

test "prints the file" {
  let out = fake.stdout()
  let world = World { files: fake.read_files({"a.txt": "one"}), out: out }
  show(world, "a.txt")?
  assert_eq(fake.printed(out), "one\n")
}
```

Before D-72 this test passed.

| Option | What it means | Cost |
|---|---|---|
| A. No exception | `World` is the compile error of D-72, in every file. A test passes its fakes as arguments, as `main` passes the capabilities of a run. | A test that needs five fakes names five of them at a call. |
| B. A record that only `test` blocks build may hold a capability | The test above passes. | A new kind of record, and a rule for which functions may take one. `show` is a function of the program, and its signature names `World`. |

**Proposed: A.**

- A record is declared at the top level, for the functions and the tests
  of a file alike. To reach `show`, the record is the type of a parameter
  of `show`, and that is the case that D-72 closes.
- The functions that a test calls take capabilities as parameters, so a
  test has each fake at hand as a value of its own.
- D-64 has the same form: a function that several tests share takes its
  fakes as parameters.
- Nothing uses the form: none of the 16 tests of the reference solutions,
  and no test of the guide.

Misreading: someone who writes a record of fakes gets the compile error
of D-72, whose fix names the parameter. That is loud.

### O-72: The Data Of A Variant

In v1 a variant of an enum that a program declares holds no data (D-57).
So an enum holds no capability, and v1 has nothing to check. The question
is for the time when such variants come:

```muga
enum Source {
  Disk(ReadFiles),
  Nothing,
}

fn first(source: Source, path: String): Result[String] {
  ...
}
```

The signature of `first` names `Source`, as the signature of `report`
names `Tools` in D-72.

**Proposed:** the data of a variant holds no capability, also not inside
another type (O-70). It is decided with the variants that hold data.

- The reason of D-72 holds for it word for word.
- Starting without it and forbidding it later would break programs
  (D-62).
- `Option` and `Result` are not touched. Their variants hold a
  capability, as in `Some(files)`, and the type names it:
  `Option[ReadFiles]`.
- In v1 the error for a variant with a value says to keep the value in a
  record beside the enum. For a capability, that record is the error of
  D-72, and its fix names the parameter.

### O-73: A Function That Captured A Capability

This was a note in the row of O-27: a parameter of function type can
carry any capability that its creator captured, so the wording of promise
2 may need a caveat.

In v1 the question does not come up:

- An anonymous function is written only as an argument of `sort_by`
  (D-62), and `sort_by` calls it before it returns.
- It may use a capability of the function around it, and the signature of
  that function names the capability.
- It is not kept in a variable, it is not passed to a function of the
  program, and no program names its type. Each of the three is a compile
  error.

The question is for the time when function types come:

```muga
fn each(paths: List[String], show: fn(String): Unit): Unit {
  for path in paths {
    show(path)
  }
}

fn main(out: Stdout): Result[Unit] {
  each(["a", "b"], fn(path) { out.println(path) })
  Ok(unit)
}
```

`each` prints through `show`, and its signature names no `Stdout`.

| Option | What it means | Cost |
|---|---|---|
| A. A function that is kept, or passed to a function of the program, uses no capability from outside its body | The capability is a parameter of the anonymous function, and the function type names it: `show: fn(Stdout, String): Unit`. `each` takes `out` and hands it to `show`. | A capability travels through every function between the one that holds it and the one that uses it. |
| B. Promise 2 gets a caveat | A function that takes a function can do what that function was made to do. The signature shows that it takes one, and the signature of the caller names the capability. | For such a function, the signature alone no longer tells what it may do. |
| C. The function type names what the function captured | An annotation on the type, as in an effect system. | D-03 looked at effect annotations and did not take them. |

**Proposed: A, decided with function types.** It is the stricter start,
for the reason of D-72: allowing more later breaks no program. With A, a
function in a record field carries no capability either, so the rule of
D-72 needs no second part for it.
