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
(D-62). `muga test` is built since then, and it follows the defaults under
[Followed By The Implementation](#followed-by-the-implementation). They
and the rows under [Still Proposed](#still-proposed) are not settled.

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

## Followed By The Implementation

`muga test` is the first part of step 7 of PLAN.md. It needed the two
questions that waited for it, O-20 and O-37, and three more that came up
while it was built, O-66 to O-68. The implementation follows the default
proposed here for each. None is settled until the maintainer accepts it,
and none is recorded in DECISIONS.md.

Before anything was built, `test` blocks were drafted for the reference
solutions of tasks 01, 02, 05, 06, 07, and 09. What a fake must do comes
from those drafts. The blocks are now in the six `solution.muga` files, 16
tests in all, and `muga test` passes on each file. Between them they use
every function of `fake`.

`muga fmt` is not started, and O-12 stays under
[Still Proposed](#still-proposed).

### O-20: The API Of Test Fakes

**Proposed:** a standard module `fake`, with one function for each
capability type and one that reads a fake back.

| Function | What it gives |
|---|---|
| `fake.args(list): Args` | The arguments are the `List[String]`. |
| `fake.stdin(text): Stdin` | `read()` gives the text. |
| `fake.stdout(): Stdout` | It keeps what is printed. |
| `fake.stderr(): Stderr` | It keeps what is printed. |
| `fake.read_files(files): ReadFiles` | A tree of files in memory. `files` is a `Map[String, String]` from each path to the text of the file. |
| `fake.write_files(files): WriteFiles` | It writes into the tree of the fake `ReadFiles` that it is given, within the limits that `only` put on that one. |
| `fake.command(answers): Command` | `answers` is a `Map[String, String]` from a command line to what the command prints. |
| `fake.env(variables): Env` | `variables` is a `Map[String, String]` from each name to its value. |
| `fake.printed(out): String` | Everything that was printed to a fake `Stdout` or `Stderr`, each line with its line break. |

- `fake` needs no `import`, and its name is taken in every file, as `json`
  is (D-32). It is used only inside a `test` block (O-66).
- A fake is a value of its capability type. A test passes it to the
  functions of the program, also to `main`, and every operation of the type
  works on it. A fake reaches nothing outside the program: no file, no
  program, no variable, and no stream of the process.
- The tree of files:
  - A path is read from one root, with `.` and `..` resolved. So `a.txt`,
    `./a.txt`, and `/a.txt` are one file.
  - The tree has no directories of its own. A directory is there while a
    file is under it, so `write` and `rename` take every path.
  - A file holds text. The tree has no links.
  - `only` limits a fake as it limits a capability of a run, by the path as
    written.
  - A failure has the kind of the same failure in a run. It has the same
    message where the runtime words the failure itself, as in
    ``cannot read `a.txt`: it does not exist``. Where a run passes on the
    words of the operating system, as for a `read` of a directory, the
    fake has words of its own.
  - A map that does not make a tree is a mistake of the test, and it stops
    the test as a bug does (SPEC.md section 9.2): a path that names no
    file, such as `""` or `.`; one file under two spellings, such as
    `a.txt` and `./a.txt`; and a path that is a file and also the
    directory of another file.
- A fake `Command` runs nothing. The key of an answer is the program and
  its arguments, joined by one space each, as in `git log --format=%an`. A
  command line without an answer is an `Err`, and its message lists the
  command lines that have one. A program whose name holds a space has no
  answer, so `run("git status", [])` fails in a test as it fails in a run.
- A fake `Env` grants every variable. A variable that the map does not have
  is not set, so `get` gives `Ok(None)` for it.

Four parts have a trade-off.

**The names.**

| Option | A fake `ReadFiles` | Cost |
|---|---|---|
| A. The type in `snake_case` | `fake.read_files(...)`, `fake.write_files(...)`, `fake.command(...)` | `read_files` reads like a verb. |
| B. The name that the guide gives the parameter | `fake.files(...)`, `fake.out_files(...)`, `fake.commands(...)`, `fake.out()`, `fake.err()`, `fake.input(...)` | A second list of names to know. `fake.err()` reads like a failure. |

**Proposed: A.** The signature of the function under test names the types,
and the name of each fake follows from the type by one rule. The starting
point of this question showed `fake.files(...)`, which is B. A name of B is
a compile error whose fix shows the name of A.

**How a test reads what was written.**

| Option | After `out_files.write("out/a.json", text)` | Cost |
|---|---|---|
| A. One tree: the fake `WriteFiles` is made from a fake `ReadFiles` | `files.read("out/a.json")?` | A test that only writes still makes a `ReadFiles`. |
| B. Two fakes, and a function that reads back | `fake.written(out_files)` gives a map | A program that writes a file and reads it again sees the old text. One more function. |

**Proposed: A.** It is what a run does: the two capabilities reach one
file system. Reading back needs no new operation, and after a `rename` a
`walk` shows the new names.

**A directory that does not exist.**

| Option | `write("out/a.json", text)` when nothing is under `out` | Cost |
|---|---|---|
| A. The tree has no directories: the write works | `Ok` | A run fails where the test passes, when the directory is missing. |
| B. A directory exists while a file is under it: the write fails | `Err` | A test puts a placeholder file into each directory that the program writes to. |

**Proposed: A.** A map of files has no entry for an empty directory, and B
needs one. The failure that A hides is loud in a run: an `Err` that names
the directory.

**The answers of a fake `Command`.**

| Option | Written as | Cost |
|---|---|---|
| A. By command line | `{"git log --format=%an": "Ada\nBob\n"}` | `["a b"]` and `["a", "b"]` give one key. |
| B. By program | `{"git": "Ada\nBob\n"}` | A test does not see the arguments, and one program gives one answer. |
| C. A function from the program and the arguments | `fake.command(fn(program, args) { ... })` | A second operation that takes a function, and a test that is longer than what it tests. |

**Proposed: A.** What a program gives to a command is what a reviewer
wants to see (D-26), and with A a test fails when an argument changes. The
checks of task 10 cannot see whether the program puts `--` before the
address, and a test with A can.

Misreading: someone who expects a fake `Env` to refuse a variable that the
map does not have gets `Ok(None)`. Someone who expects `write` to fail in
a directory that does not exist gets `Ok`. Both are quiet, and the guide
states both. Someone who writes the key of an answer in another form gets
an `Err` that shows the command line as the fake saw it. That is loud.

### O-37: Calls On A Type Name

**Proposed:** no, as the default said. Nothing is called through the name
of a type, so D-09 keeps its two call styles. `ReadFiles.memory(...)` is a
compile error, and its fix shows the function of `fake` for that type.

### O-66: What A `test` Block Is

**Proposed:**

- `test "name" { ... }` is a top-level item. The name is a string without
  `${...}`, on the line of `test`. It is not empty, it holds no line break
  and no tab, and a file has it once. So a name cannot start a line of the
  report.
- The body is a block that gives no value. It does not end with `Ok(unit)`.
- `expr?` works in the body. A failure that `?` passes on ends the test,
  and the test has failed.
- `return` is a compile error in a `test` block. `break` and `continue`
  act on a loop of the block, as in a function.
- A test takes nothing. It calls the functions of the file, also `main`.
- `assert`, `assert_eq`, and the module `fake` are used only inside a
  `test` block. Anywhere else each is a compile error with a fix.
- `muga check` and `muga run` check the `test` blocks of a file as they
  check its functions. `muga run` never runs one.

The part with a trade-off is where `assert` and `fake` may be used.

| Option | A function that several tests share | Cost |
|---|---|---|
| A. Only in the text of a `test` block | It returns values, and the tests assert on them. It takes its fakes as parameters. | A group of assertions is written again in each test. |
| B. In every function | It asserts, and it makes fakes. | `assert` in a program is a stop that nothing catches, which is `panic` under another name (O-14). A program can make a capability, which D-16 and D-25 rule out. |
| C. In functions that are marked for tests | It asserts, and it makes fakes. | A new kind of function, and a rule for who may call it. |

**Proposed: A.** It is the rule of D-16 as it is written, and the checker
enforces it by where the code stands. Allowing more later breaks no
program.

Misreading: someone who ends a test with `Ok(unit)`, or writes `return`
in one, gets a compile error with a fix. Someone who asserts in a function
gets a compile error that says to return an `Err`. All are loud.

### O-67: What `assert` And `assert_eq` Take

**Proposed:**

- `assert(condition)` takes a `Bool`, and fails when it is `false`.
- `assert_eq(actual, expected)` takes two values of one type, and fails
  when they differ. The types are those of `==`: `Int`, `Bool`, and
  `String` (D-41).
- Neither takes a message. The report of a failure shows the line, and for
  `assert_eq` both values. A `String` is shown as a program writes it, with
  its quotes and with `\n` for a line break, so a space at the end or a
  missing line break is visible. A character that steers a terminal is
  shown by its number, as in `\u{1b}`. Muga has no such escape: the form
  is that of the report only.
- A failed assertion ends its test. Nothing catches it.
- `assert(a == b)` is a compile error whose fix is `assert_eq(a, b)`, so
  the check has one spelling (D-08). `assert(a != b)` stays: there is no
  `assert_ne`.
- A test that expects a failure takes the `Result` apart with `match`, and
  writes `Ok(_) => assert(false)` for the arm that must not run.
- The spellings of other languages are compile errors whose fix shows the
  Muga form: `assert x == y` without parentheses, `assert!(...)`,
  `assertEquals(...)`, `assert_ne(...)`, `expect(...)`, a message as a
  further argument, and, inside a test, `fail(...)` and `panic(...)`.

The part with a trade-off is what `assert_eq` compares.

| Option | `assert_eq(split_row(line), ["a", "b"])` | Cost |
|---|---|---|
| A. The types of `==` | A compile error. The test compares `fields.len()` and `fields[1]`. | Three lines where one would do. |
| B. Every value without a capability: lists, maps, options, records, and enums as well | It compares the two lists. | A second meaning of "equal" beside `==`, with questions that no program answers yet: the order of a map, and two `Err` values. The report needs a text for every value. |

**Proposed: A.** D-41 says that lists, maps, records, and options are
compared by hand until a task needs more. Widening the list later breaks
no program, and `==` and `assert_eq` then widen together.

Misreading: someone who gives `assert_eq` two lists gets a compile error
whose fix shows the length and one element. That is loud.

### O-68: The Command `muga test`

**Proposed:**

- `muga test [file or dir]` runs every `test` block of a file, or of every
  `.muga` file under a directory. Without a path it takes the working
  directory.
- It takes no grant flags, and a test starts with no capability. A `test`
  block reaches the outside world through nothing: the runtime of a test
  has no grant, no argument, no variable, and no stream of the process.
- It takes one path at most, no option, and no arguments after `--`. Each
  of these is an error of the command line.
- The tests of a file run in the order of the file, each one alone. A test
  that fails does not stop the others. A stop on a bug (SPEC.md section
  9.2) fails the test that it happens in.
- A file with a compile error runs no test. Its diagnostics go to standard
  error, as with `muga check`.
- The report goes to standard output: one line for each test, the place
  and the reason under a test that failed, and one last line with the
  counts. When a file has a compile error, one more line says how many
  files ran no test.
- A test fails in three ways, and the report tells them apart: an
  assertion failed; a failure ended the test, which shows the message, the
  context, and the kind of the `Error`, and the `?` that passed it on; and
  the test stopped on a bug, which shows the call stack as a run does.
- A program cannot write a line of the report. Under `FAILED`, only the
  line `error:` and the line `call stack:` start at the left edge, where
  the line of a test starts: a second line of a message is moved in by two
  spaces. In a message of an `Error`, in a line of the source, and in the
  name of a file, a character that steers a terminal is replaced by a
  mark.
- A file under a directory that cannot be read gives status 2, as with
  `muga check`. The tests of the other files still run.
- The exit statuses:

| Status | Meaning |
|---|---|
| 0 | Every test passed. This includes a path without a `test` block. |
| 1 | A test failed, or a file has a compile error. |
| 2 | The command did not start: a path that cannot be read, a directory with no `.muga` file, or a bad command line. |

```text
FAILED  count.muga: prints one line for each file
error: the assertion failed: the two values differ
  --> count.muga:20:3
    |
 20 |   assert_eq(fake.printed(out), "2 notes/a.txt\n")
    |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  actual:   "2 notes/a.txt\n1 notes/sub/b.txt\n"
  expected: "2 notes/a.txt\n"

ok      count.muga: fails without an argument, and prints nothing
2 tests: 1 passed, 1 failed
```

This is the report of the first program with tests in
[GUIDE.md](./GUIDE.md), with one expected text cut short. An end-to-end
test keeps the guide and `muga test` in step.

The layout of the report is Provisional.

Two parts have a trade-off.

| Option | A path without a `test` block | Cost |
|---|---|---|
| A. Status 0, and a line that says so | `no tests in tool.muga` | A script that expects tests does not notice that there are none. |
| B. Status 1 | | Most programs have no test, and `muga test .` on them would fail. |

**Proposed: A.**

| Option | A file with a compile error | Cost |
|---|---|---|
| A. Status 1, as `muga check` gives | The tests of the other files still run. | It differs from `muga run`, where a compile error is status 2. |
| B. Status 2, as `muga run` gives | | For a directory, "did not start" is said of a run that ran other tests. |

**Proposed: A.** `muga test` takes a directory, as `muga check` does, so
it follows the statuses of `muga check` (D-42).

Misreading: someone who gives `muga test` a grant flag gets an error of
the command line that says a test takes no grant. That is loud.

## Still Proposed

No task needs these questions: the ten tasks are written. O-20 and O-37
are no longer in this table: `muga test` follows a default for each, under
[Followed By The Implementation](#followed-by-the-implementation).

The **When** column says when each is decided. The maintainer accepted it
on 2026-12-12 (D-62). The reasons are in
[tasks/after-v1.md](./tasks/after-v1.md). The defaults themselves are
still proposals: each is reviewed when its time comes.

- **after v1**: the question waits with the part that it is about, which
  is not part of v1. No reference solution uses that part, and neither
  step 7 nor step 8 needs it.
- **step 7**: decided when `muga test` or `muga fmt` is built.
- **the maintainer**: no program answers it. The row names the latest time
  for the decision.

| ID | Proposed default | When |
|---|---|---|
| O-1 | What D-39, D-46, D-51, and D-56 left: an operation is added only when the reference solution of a task uses it. The ten tasks are written, and task 10 added none. An operation is added after that by a new decision, when the evaluation shows that agents fail without it. | after v1 |
| O-5 | `fn(Int): Bool`. | after v1 |
| O-7 | `let _ = expr`. | after v1 |
| O-10 | A `self` function can be declared only for a record or enum of the same module. A dot call is resolved by the type of the value before the dot. The part about calls across modules waits for modules, after v1 (D-61). The first part waits for `self` functions that a program declares. | after v1 |
| O-12 | Two spaces, a line width of 100, and a trailing comma in every list that spans lines. Settle the rest when `muga fmt` is built. | step 7 |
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
