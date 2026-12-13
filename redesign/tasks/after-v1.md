# What v1 Leaves Out: A Proposal

Status: written on 2026-12-12 for the maintainer, as the basis for the last
item of step 6 of [../PLAN.md](../PLAN.md). The maintainer accepted it on
the same day as it was written, with the recommended option for each item
that has a trade-off (D-62). This file is kept as the record of that
decision, and the text below reads as it did before the choice. So where
it says "proposed" or "today", it means the time before D-62.

What changed after the choice: SPEC.md and DEFAULTS.md say what v1 has,
and the three `fix:` lines at the [end of this file](#not-part-of-this-proposal)
are in `muga`. O-27 was decided on 2026-12-13, after the two runs of the
evaluation: the maintainer chose option B of
[A Capability In A Record](#a-capability-in-a-record-o-27), and not the
default A (D-72).

The ten tasks are written, and their reference solutions run. D-24 says
that a feature that no task needs is not part of v1. This file goes through
what is still open, and through what SPEC.md describes and no task uses,
and proposes where each belongs.

## How Each Item Was Checked

Each item was put to three questions:

1. Does a reference solution of the ten tasks use it? The ten
   `solution.muga` files were searched for every form and every operation.
2. Does step 7 need it, which builds `muga test` and `muga fmt`?
3. Does step 8 need it, which runs the evaluation and makes the release?

What the search of the reference solutions showed:

- No solution declares a `self` function, a function with a type
  parameter, a parameter of a function type, or a top-level constant.
- An anonymous function appears twice, in tasks 04 and 05. Both are
  arguments of `sort_by`, and neither uses a name from outside its body.
- Six solutions declare a record. None changes a field of a record, and
  none keeps a capability in one.
- No solution leaves a value unused. `commands.run` is called twice, in
  tasks 05 and 10, and both calls read what the program printed.
- No solution multiplies, divides, or writes a negative number.

## The Seventeen Open Questions

### Proposed: After v1

For eight questions, no reference solution uses what the question is about,
and neither step 7 nor step 8 needs it. Three more are marked "after v1"
already.

| ID | Question | Reason | What `muga` says today |
|---|---|---|---|
| O-1 | The standard library beyond what the ten tasks use | D-24 is the rule: the library of v1 is the list in SPEC.md section 14. An operation joins it by a new decision, when the evaluation shows that agents fail without it. | An error that lists the operations of the type. |
| O-5 | The syntax of function types | No solution declares a function that takes a function. `sort_by` is the one place that takes an anonymous function. | "not supported yet" |
| O-7 | A form that discards a value | No solution leaves a value unused. See [below](#a-value-that-is-not-needed-o-7). | "not supported yet" for `let _ = expr` |
| O-10 | Where `self` functions may be declared | No solution declares a `self` function. The question waits with them. | "not supported yet" |
| O-14 | Whether `panic` or `unwrap` exists | The default adds `panic` only if a task needs it, and none does. A program reports a problem with an `Err`. | `panic` is not declared. `unwrap` is no operation of an `Option`, and the error names `or_err`. |
| O-18 | Which expressions a top-level constant may use | No solution has a top-level constant. The question waits with them. See [below](#top-level-constants-o-18). | "not supported yet" |
| O-22 | Which operations a type parameter allows | No solution declares a function with a type parameter. The question waits with them. | "not supported yet" |
| O-38 | The record update form `with` | No solution changes a field of a record. | "not supported yet", with a fix |
| O-21 | Modules in subdirectories | Marked already: it waits for modules (D-61). | |
| O-36 | Time and randomness | Marked already. | |
| O-39 | A pattern that binds a field under another name | Marked already: it waits for variants with fields (D-57). | |

Each of these fails as a compile error, so nobody gets a program that means
something else (D-17).

### Proposed: Decided In Step 7

| ID | Question | Reason |
|---|---|---|
| O-12 | The rules of the formatter | `muga fmt` is what needs them. |
| O-20 | The API of test fakes | `muga test` is what needs it. |
| O-37 | Calls on a type name, as in `ReadFiles.memory(...)` | It is a spelling for the fakes, and it is decided with O-20. |

### Left To The Maintainer

No program answers these three.

| ID | Question | When | Reason |
|---|---|---|---|
| O-19 | The version number of the first release | At the release | It is the maintainer's call under RELEASING.md. |
| O-26 | What D-27 left of the evaluation protocol: the model, how three trials count, held-out tasks, a test for promise 2 | Before the first trial of step 8 | It decides what "solved" means, so it is fixed before any result is seen. DEFAULTS.md has a proposal for each part. |
| O-27 | Whether a record field may hold a capability | Before the release | It touches a settled decision (D-25) and promise 2. See [below](#a-capability-in-a-record-o-27). |

## Parts Of SPEC.md With No Question Number

SPEC.md describes these, and no reference solution uses them. None is
implemented. For each, the proposal is the form of D-57: it comes after v1,
and the decision that it rests on stays the design.

| Part | In SPEC.md | The design stays in | What `muga` says today |
|---|---|---|---|
| `Float`: the type, numbers such as `1.5`, `to_float()`, and the rules for dividing and printing one | sections 2, 3, and 8 | D-13, D-37 | "not supported yet" |
| A function with a type parameter, as in `fn first[T](items: List[T])` | section 5.3 | D-06 | "not supported yet" |
| A type argument at a call, as in `json.decode[Config](text)` | section 5.3 | D-06, D-33 | "not supported yet" |
| A function type, and an anonymous function in a variable or as an argument of a program's own function | sections 3 and 5.4 | D-19 | "not supported yet" |
| A type on a parameter of an anonymous function | section 5.4 (Provisional) | | "not supported yet" |
| A `self` function that a program declares | section 5.2 | D-09 | "not supported yet" |
| The record update form `u.with(age: 31)` | section 6 | D-07 | "not supported yet", with a fix |
| A top-level constant | section 1 | D-25 | "not supported yet" |
| `commands.only("git")` | section 10.1 (Provisional) | D-47 | `Command` has no operation `only` |
| `map`, `filter`, `join`, `to_float`, and `json.decode`, which appear in examples only | sections 2, 5.3, and 5.4 | | An error that lists the operations of the type |

Three notes:

- The example `json.decode[Config](text)` in section 5.3 is the only place
  that shows a type argument at a call. D-56 chose `json.parse`, so the
  example would go, and the rule of D-06 would stay as a sentence.
- An anonymous function as an argument of `sort_by` is part of v1: tasks 04
  and 05 use it.
- The rule of D-09 about the two call styles holds in v1 for the operations
  of the standard library.

Two parts of SPEC.md belong to step 7, as PLAN.md says:

| Part | In SPEC.md | Reason |
|---|---|---|
| `test` blocks, `assert`, and `assert_eq` | section 11 (D-16) | `muga test` runs them. |
| `muga test` and `muga fmt` | section 12 | They are step 7. No task needs them either: see [below](#muga-test-and-muga-fmt). |

Two parts are marked "after v1" already: variants that hold data (D-57),
and modules (D-61).

## Implemented, And Used By No Reference Solution

`src/` has about 10,400 lines that are not tests. About 230 of them belong
to the forms below. No code was removed. The numbers of lines are
estimates.

| Form | Lines | What changes when it is taken out |
|---|---|---|
| `*`, `/`, and `%` | about 25 | A program cannot multiply or divide. Division by zero leaves the list of bugs that stop a program (section 9.2). |
| The prefix `-` | about 10 | `-1` is written `0 - 1`. |
| `<=` and `>=` | about 12 | `a <= b` is written `!(a > b)`. |
| A map literal with entries, as in `{"a": 1}` | about 40 | A map starts as `{}` and grows with `set`. |
| A map with `Int` keys | about 15 | The keys of a map are `String` only. D-30 allows both. |
| The escapes `\\`, `\t`, and `\$` | 3 | A text cannot hold a backslash, a tab, or `${` as it is written. |
| A name from outside in the body of an anonymous function | about 50 | The rule of a `sort_by` cannot depend on a local, such as a flag for the direction. |
| `json.encode` of an `Int`, a `Bool`, an `Option`, and a record | about 25 | `json.encode` writes strings, lists, and maps only. SPEC.md section 14.5 lists all of them. |
| `muga check` on a directory | about 45 | `muga check` takes one file. SPEC.md marks the directory form as Provisional. |
| A capability in a list, a map, an `Option`, or a record | none | Nothing is implemented for it: a capability is a value like any other. Forbidding it adds a check. See [below](#a-capability-in-a-record-o-27). |

The search worked at the level of forms and operations. A narrower case,
such as `==` on a `Bool`, is not listed.

**Recommendation: keep all of them.**

- Each is a part of something that the tasks do use: arithmetic,
  comparison, maps, strings, `sort_by`, and `json.encode`. D-24 is about
  features, and a feature with a hole in it is harder to explain than a
  whole one. The guide would need a line for each hole.
- Without them, the most common forms of other languages fail: `a * b`,
  `-1`, and `a <= b`.
- Together they are about 2% of the implementation.
- Each has tests. The keys of a map and the comparisons are fixed by
  decisions (D-30, D-41).

The one row with a real question is the last. It is O-27.

## The Items With A Trade-Off

These are the places where "after v1" costs a user something, or where the
answer is not given by D-24 alone.

### A Capability In A Record (O-27)

D-25 allows it, and the implementation does. No task uses it.

```muga
record Tools { files: ReadFiles, out_files: WriteFiles, commands: Command }

fn report(tools: Tools, path: String): Result[Unit] {
  ...
}
```

The signature of `report` says `Tools`. A reviewer opens the record to see
three capabilities, and cannot tell from the signature which of them
`report` uses. That weakens promise 2.

| Option | What it means | Cost |
|---|---|---|
| A. Keep D-25 (the default) | A record field may hold a capability. The guide shows capabilities as parameters, and no example bundles them. | Promise 2 depends on a habit, and not on a rule. |
| B. v1 forbids a capability as a record field | A compile error whose fix says to pass the capability as a parameter. A list of one type, as in `List[ReadFiles]`, stays allowed, because the signature still shows the type. | A new decision that changes one line of D-25, about 30 lines, and a change to section 10.1. A program with six capabilities passes six parameters. |
| C. Decide before the release, from the evaluation | Step 8 produces thirty programs by an agent that saw only the guide. Count the ones that put a capability in a record. | Nothing now. The question stays open through step 7. |

- **Recommended: C, and A until then.** Nothing shows a problem yet, and
  reopening a settled decision should rest on a program. Step 8 gives that
  evidence for free.
- **The deadline is the release.** Allowing it later breaks no program.
  Forbidding it later breaks every program that used it. So if v1 ships
  with A, B is no longer cheap.
- **Misreading:** under B, someone who bundles capabilities gets a compile
  error with a fix. Under A, nobody is surprised, and the cost is the
  reviewer's.

### A Value That Is Not Needed (O-7)

A value that is not `Unit` must be used (D-17), and so must every `let`
variable (D-43). A program that runs a command for what it does, and not
for what it prints, has a `String` left over:

```muga
commands.run("git", ["add", "."])?            // error: this value of type `String` is not used
let added = commands.run("git", ["add", "."])?   // error: `added` is never used
```

The `fix:` line of the first error says "bind it with `let`, or remove the
expression", which leads to the second error. What works today is to use
the text, for example to print it when it is not empty.

Running a command for its effect is common in automation tools (D-02). The
two tasks that run a command both read its output, so the suite does not
show the case.

| Option | What it means | Cost |
|---|---|---|
| A. After v1, and nothing else | Today's state. | An agent that runs `git add` meets two errors, and the first fix points at the second. |
| B. After v1, and a better `fix:` line | The error for a discarded result of `commands.run` says to use the output, such as printing it when it is not empty. The guide gets one line. | About 10 lines of diagnostics, and no decision. |
| C. Accept the default `let _ = expr` now | The form is part of v1, though no task uses it. | About 50 lines. It is against D-24, unless a task is changed to run a command for its effect. |

- **Recommended: B.** It follows D-24, and it removes the trap. Printing
  what a command wrote is also what a careful tool does.
- **Watch at step 8:** if agents still stumble here, C is small.
- **Misreading:** someone who writes `let _ = expr` or `_ = expr` gets a
  compile error under A and B. That is loud.

### Top-Level Constants (O-18)

Agents often start a file with a constant, as in `const LIMIT = 80` or
`let limit = 80`. Both are compile errors today, and neither has a `fix:`
line. What works is the number where it is used, or a function:

```muga
fn limit(): Int {
  80
}
```

| Option | What it means | Cost |
|---|---|---|
| A. After v1, and nothing else | Today's state. | The error shows no way out. |
| B. After v1, and a `fix:` line that shows the function | | About 10 lines of diagnostics, and no decision. |
| C. Constants with literals only, in v1 | The default of O-18. | About 100 to 150 lines: an item, a place in the namespaces of D-32, and the rule that a constant never holds a capability. No task uses one. |

- **Recommended: B.** The reference solutions did without a constant, and
  the longest has 127 lines of code.
- **Watch at step 8.**

### `Float`

Without `Float`, a program of v1 has no fraction.

- An average, a percentage, or a size in megabytes is written with whole
  numbers, as in `size * 10 / 1048576`.
- A JSON number with a fraction or an exponent is read and kept, and no
  operation gives it to the program: `as_int()` gives `None` (D-60). A
  program can tell that the value is not a whole number, and cannot use it.

| Option | What it means | Cost |
|---|---|---|
| A. After v1 | D-13 and D-37 stay the design. | The two limits above. |
| B. `Float` in v1 | The type, its literals, arithmetic, comparison, `to_float()`, a way back to `Int`, `as_float()` on a `Json`, and `json.encode`. | About 300 to 500 lines, and new questions: rounding, how a `Float` is printed with a fixed number of digits, and what a comparison with a value that is not a number gives. No task has a fraction. |

- **Recommended: A.** It is the largest of the parts that no task uses, and
  its questions have no program to answer them.
- This is the gap that a user of v1 is most likely to notice. The guide
  says that there is no `Float`.

### The Standard Library (O-1)

Three reference solutions join strings in a loop (tasks 06, 08, and 10),
and none has `join`, `map`, `filter`, or `keys`. An agent that reaches for
one of them gets an error that lists the operations that exist, so the miss
is loud and it shows the way.

- **Recommended: after v1 by the rule of D-24.** An operation costs about
  20 to 30 lines, so adding one is cheap. Which ones are worth adding is
  what the evaluation shows: the operations that agents reach for and fail
  without.

### `muga test` And `muga fmt`

Both are step 7 in PLAN.md, and this proposal leaves them there. No task
needs either: the evaluation gives an agent `muga check` and `muga run`
(D-27). So D-24 would allow moving them as well.

- **`muga test`** carries a promise. Tests beside the code, with fakes for
  the capabilities, are how a person checks I/O code without running it on
  real files (D-16).
- **`muga fmt`** carries none. PLAN.md already says that it comes last.
- **Recommended:** keep step 7 as planned, and ask whether v1 needs
  `muga fmt` when step 7 starts. It is the first thing to cut if the size
  or the time presses.

## How The Decision Would Be Recorded

When the maintainer accepts the proposal, or changes it:

- One decision in the form of D-57 lists the questions and the parts that
  come after v1, and names the decision that stays the design for each.
- SPEC.md is then rewritten as it was for D-57 and D-61: each section says
  what v1 has, and keeps the design for later in a short note. The
  examples that use `filter`, `join`, and `json.decode` are replaced.
- O-12, O-20, and O-37 stay open until step 7. O-19, O-26, and O-27 stay
  open until the maintainer decides them.

## Not Part Of This Proposal

Three changes to diagnostics would follow from the recommendations above.
Each is a `fix:` line, and none changes the language:

- The error for a discarded result of `commands.run` names a use for the
  output.
- The error for a top-level constant shows the function form.
- The error for a `self` function shows the ordinary function and its call,
  as in `fn is_adult(user: User): Bool` and `is_adult(u)`.
