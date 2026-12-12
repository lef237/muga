# Proposed Defaults For The Open Questions

Status: proposed on 2026-12-11. Everything the three-task slice needs was
accepted on the same day and is now recorded as decisions. So were the
defaults for the eight questions that the implementation of the slice raised.
On 2026-12-12 the six defaults that tasks 04, 06, and 08 follow were
accepted and recorded as well. The rows under
[Still Proposed](#still-proposed) are not settled. Tasks 07 and 09 follow
six of them, which
[Followed By The Implementation](#followed-by-the-implementation) describes.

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

## Followed By The Implementation

Tasks 07 and 09 are the second batch of PLAN.md step 6. They need six of the
open questions: O-1, O-24, and O-39, which had a default, and O-58 to O-60,
which came up while the tasks were written. The implementation follows the
default proposed here for each, so that the two tasks run. None is settled
until the maintainer accepts it, and none is recorded in DECISIONS.md.

### O-1: Four More Operations

Each one is used by a reference solution (D-24).

| Operation | Used by | Proposed meaning |
|---|---|---|
| `input.read(): Result[String]` | 07 | All of standard input as text. It is read once, and every call gives the same text. Input that is not valid UTF-8 is an `Err` of kind `InvalidData`. |
| `err.println(text): Unit` | 07 | Writes the text and a line break to standard error, at once. |
| `env.get(name): Result[Option[String]]` | 09 | The type is settled by D-50. The details below are proposed. |
| `e.message(): String` | 07 | What an `Error` says, as one text. See O-58. |

- **Standard input is read whole**, as a file is (D-39). No task reads it
  line by line. A second `read` could also give the empty text, which is
  what a stream gives after its end. That would be a quiet surprise, so
  every call gives the same text.
- **Standard error keeps the order of the program.** Standard output is
  written in larger pieces when it does not lead to a terminal. Before a
  line goes to standard error, what the program printed so far is written
  out. A closed pipe ends the program quietly, and another write failure
  ends it with status 1, as D-42 says for standard output.
- **`env.get` in detail:**
  - A grant names one variable by its exact name. `--env APP` does not cover
    `APP_MODE`.
  - A variable that was not granted is not looked up. So the `Err` does not
    tell whether the variable is set.
  - `--env NAME=value` is refused on the command line. A grant never sets a
    variable.
  - A variable that is set to the empty text gives `Some("")`. Task 09
    states that the empty text is a value, and not valid for its settings.
  - A value that is not valid UTF-8 is an `Err` of kind `InvalidData`. An
    empty name is an `Err`.
- No reference solution lists the environment, reads a part of standard
  input, or narrows one of the three new capabilities, so none of that is
  added.

Misreading: someone who expects `env.get` to return the text itself, or an
`Option`, gets a compile error that names the type and the fix. Someone who
expects `input.read_line()` gets a compile error that shows `read()` and
`lines()`.

### O-24: No Guards

The default stands as proposed. `Some(n) if n > 1 => ...` is a compile error
that says to test the condition inside the arm. Neither reference solution
wanted a guard: task 09 tests the range of a number inside the arm, with
`if`.

### O-39: What `match` Works On

The default stands as proposed for the parts that the two tasks reach.

- `match` takes a value of an enum, an `Option`, or a `Result`. Task 07
  matches on the `Result` of `files.read`, and task 09 on an enum of its own
  and on the `Option` inside the result of `env.get`.
- A number, a text, or a `Bool` as a pattern is an error that suggests an
  `if` chain. So is a `match` on a value of another type.
- Patterns do not nest. `Ok(Some(text))` is an error that says to name the
  value and to use `match` on it inside the arm. Task 09 writes
  `match env.get(name)? { None => ..., Some(text) => ... }`: the `?` takes
  the `Result` away first.
- The part about a field under another name, `Rect { w: width, h }`, is not
  implemented. No enum that a program declares has a variant with fields
  yet (see below).

The implementation adds three details:

- `_` alone is the arm for every other value. SPEC.md had it as
  provisional. `Some(_)` ignores the value inside.
- A lowercase name alone is not a pattern. `other => ...` is an error that
  says to write `_`. The value already has a name, or gets one with `let`
  before the `match`.
- The enum is known from the type of the value. When nothing has determined
  that type yet, the first variant that an arm names does.

Not a question, and stated here so that it is not missed: an enum that a
program declares has variants without data only, for now. D-21 stands.
Variants that hold a value or fields are added when a task uses one (D-24),
and until then the compiler says that they are not supported yet.

Misreading: someone who writes `match n { 0 => ..., _ => ... }`,
`Some(Some(x))`, `Shape.Circle`, or `x if cond` gets a compile error with
the Muga form. All of them are loud.

### O-58: What A Program Reads From An `Error`

Until now a failure could only be passed up with `?`. Task 07 goes on after
a file that cannot be read, and writes what went wrong to standard error.
With `match` on a `Result` a program holds an `Error` for the first time, so
what an `Error` gives needs an answer. SPEC.md says that an `Error` has a
message, a kind, and a context chain.

| Option | The line of task 07 | What a program can do |
|---|---|---|
| A. The message, as one text | `err.println("${path}: ${e.message()}")` | Show the failure, or put it into a new `Error`. |
| B. The parts | `e.message()`, `e.context()` as a list, `e.kind()` as a text | Also rebuild the report in another layout, and compare the kind with a text. |
| C. The kind as an enum | `match e.kind() { NotFound => ..., _ => ... }` | Also branch on the kind of a failure. |

**Proposed: A.**

- `e.message()` gives the context entries, the last one first, and then the
  first message, joined by `: `. That is the report that the runtime writes
  for `main`, on one line and without the kind.
- D-12 says that code which needs to branch on kinds of failure returns its
  own enum. With `enum` and `match` that is now possible, and A keeps it the
  one way.

Why not B: a kind as text invites `if e.kind() == "NotFound"`, which is C
without the check that `match` gives. Why not C: the four kinds are
provisional, and C would make them part of the language. Every failure of
the standard library would then need a kind that never changes.

Misreading: someone who writes `"${e}"`, `e.to_string()`, or `e.kind()`
gets a compile error whose fix names `message()`. That is loud. Someone who
expects `message()` to leave out the context gets a longer text. That is
quiet, and nothing is lost. The guide states it.

### O-59: The Form Of An Arm

SPEC.md says that an arm is `pattern => expr`. One arm of task 07 does two
things: it writes a line, and it counts the failure.

| Option | The arm of task 07 | Notes |
|---|---|---|
| A. An expression or a block, and a comma after every arm | `Err(e) => { ...two lines... },` | One rule for the comma. |
| B. As A, and no comma is needed after a block | `Err(e) => { ...two lines... }` | Two ways to write the same arm. |
| C. An expression only | `Err(e) => report(err, path, e),` | The arm cannot assign, so the count needs another way, and every arm with two steps needs a function. |

**Proposed: A.**

- After `=>`, a `{` starts a block, as it does after `else`. So `None => {}`
  is an empty block, of type `Unit`. A map as the value of an arm is written
  in parentheses, and `=> {"key": 1}` is an error that says so.
- An assignment is a statement. `None => count = count + 1` is an error
  whose fix is the block: `None => { count = count + 1 },`.
- The last arm may go without its comma, like the last element of a list.

Misreading: someone who expects B leaves out the comma after `}`. That is a
compile error whose fix says that a comma ends every arm, also an arm that
ends with `}`. Someone who expects `{}` to be an empty map gets a type error.
Both are loud.

### O-60: Names And Arms That Do Nothing

| Case | Proposed | What else exists |
|---|---|---|
| `Err(e) => ...` where the arm never uses `e` | an error; `Err(_)` says that the value is not needed | allowed |
| a second arm for a variant | an error | the second arm is ignored |
| an arm after the arm for `_` | an error | ignored |
| an arm for `_` after arms for every variant | an error | allowed, in case a variant is added later |
| a `match` whose only arm is for `_` | an error | allowed |

- D-43 makes an unused `let` variable and an unused parameter an error. It
  leaves the variable of a `for` loop alone, because there is no way to say
  that it is not needed. A pattern has one, `_`. So dropping a failure is
  visible in the code: `Err(_)`.
- An arm that can never run reads as if it could.
- A spare arm for `_` would hide the place when a variant is added later.
  Without it, the compiler then points at every `match` that has no arm for
  the new variant, which is what the exhaustive `match` of D-21 is for.
- The name that a pattern gives follows the other rules of names: it cannot
  take a name that is visible (D-32), and it cannot be reassigned.

Misreading: each case is a compile error with a fix, so each is loud.

## Still Proposed

Each row is reviewed when the work that needs it is sketched (PLAN.md step 6
and step 7), so that the answer rests on a real program.

The **When** column says what that work is:

- **now**: tasks 07 and 09 need it, and the implementation follows the
  default. The section above gives the details.
- **later**: a later task, `muga test`, or `muga fmt`.
- **after v1**: not part of v1.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39 and D-46 left: an operation is added only when the reference solution of a task uses it. Tasks 07 and 09 added four. The other two tasks add the rest. | now, and later |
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
| O-24 | No guards. | now |
| O-26 | What D-27 left: a trial passes when the final program meets the task's check under the task's grants. A task is solved when at least two of its three trials pass. The model is chosen at evaluation time and recorded with the results. No tasks are held out, and promise 2 has no separate test. | later |
| O-27 | Keep D-25: a record field may hold a capability. The guide recommends passing capabilities as parameters. | later |
| O-36 | Absent from v1. | after v1 |
| O-37 | No. Test fakes get another spelling (O-20). | later |
| O-38 | Keep `u.with(age: 31)` as a special form. `with` cannot be the name of a `self` function. | later |
| O-39 | `match` works on enums only, including `Option` and `Result`. A literal pattern is an error that suggests `if`. A field is bound under another name with `Rect { w: width, h }`. Patterns do not nest. | now, and later for the field |
| O-58 | `e.message()` gives the message with its context entries, as one text. Nothing else can be read from an `Error`. | now |
| O-59 | The body of an arm is an expression or a block. A comma ends every arm, also an arm with a block, and the last arm may go without it. | now |
| O-60 | A name in a pattern must be used, and `_` stands for a value that is not needed. An arm that can never run is an error. | now |
