# Muga Language And Tool Specification (Redesign Draft)

Status: draft v0, assembled on 2026-10-23 from [DECISIONS.md](./DECISIONS.md).
Updated on 2026-12-11 with D-26 to D-44. D-41 to D-44 settle the questions
that the implementation of the slice raised. Updated on 2026-12-12 with D-45
to D-50: what tasks 04, 06, and 08 use, and the type of `env.get`. Updated
on the same day with D-51 to D-55: what tasks 07 and 09 use. Updated on the
same day with D-56 to D-61: JSON values, which tasks 03 and 10 use, and a
program of one file. On the same day the open questions got a proposal for
when each is decided, and the parts that no task uses were listed. Both are
proposals, and nothing in the sections changed for them.

How to read this draft:

- A rule that cites a decision (D-nn) is settled.
- **Provisional** marks a spelling or detail chosen only to make the examples
  concrete. It may change without a new decision entry.
- **Open** marks a question that needs a maintainer decision. All open
  questions are listed in [Open Questions](#open-questions). Each one has a
  proposed default in [DEFAULTS.md](./DEFAULTS.md) (D-28). A default is not
  part of this draft until the maintainer accepts it.

## 1. Program Structure

A program of v1 is one `.muga` file (D-61). The file passed to `muga run`
must declare `main`.

```muga
fn greeting(name: String): String {
  "hello, ${name}"
}

fn main(args: Args, out: Stdout): Result[Unit] {
  out.println(greeting(args.list().get(0).or("world")))
  Ok(unit)
}
```

- The top level contains only `fn`, `record`, `enum`, `test`, and immutable
  constants (D-25). Which expressions a constant may use is Open (O-18).
- Lowercase names share one namespace in each scope: standard modules,
  functions, constants, parameters, and local variables. Types and variants
  share a second namespace (D-32). So a local cannot be named `json`,
  because that is a standard module.
- The only functions outside modules are `error`, `assert`, and `assert_eq`
  (D-32).
- Standard modules such as `json` are available without `import`.
  `import json` is an error that says so (D-36).
- There are no external packages, manifests, or lockfiles in v1.

Modules come after v1 (D-61). `import config` is a compile error that says
"not supported yet", and its fix says that a program of this version is one
file. D-14 stays the design for them:

- Each file is a module. `import name` loads `name.muga` from the same
  directory, and its items are used as `name.item`.
- There are no visibility modifiers. Every top-level item is visible to the
  modules that import its module.
- Lowercase names then share their namespace with the imported modules as
  well (D-32).
- Modules in subdirectories (O-21), and how calls resolve across modules
  (a part of O-10), wait with them.

## 2. Lexical Structure

- Comments run from `//` to the end of the line. There are no block comments
  (D-25).
- Statements end at line breaks. There are no semicolons (Provisional).
- A statement continues on the next line in three cases (D-36):
  - brackets are still open
  - the line ends with a binary operator, `=`, `=>`, or a comma
  - the next line starts with `.`
- Literals:
  - `Int`: `42`
  - `Float`: `1.5`, with digits on both sides of the point (Provisional)
  - `Bool`: `true`, `false`
  - `Unit`: `unit` (D-36)
  - `String`: `"..."`, with the escapes `\"`, `\\`, `\n`, `\t`, and `\$`
    (Provisional), and interpolation `${expr}` (D-18)
- `${...}` holds any expression, including one with a string literal inside,
  as in `"${names.join(", ")}"`. A `$` that is not followed by `{` is an
  ordinary character (D-36).
- Naming: values, functions, and modules use `snake_case`, and types and
  variants use `PascalCase`. The compiler enforces this (D-36).

## 3. Types

| Type | Meaning |
|---|---|
| `Int` | 64-bit signed integer. Overflow stops the program (D-13, D-10). |
| `Float` | 64-bit IEEE 754 floating point (D-13). |
| `Bool` | `true` or `false`. |
| `String` | Immutable UTF-8 text. |
| `Unit` | The type of expressions with no useful value. Its one value is written `unit` (D-36). |
| `List[T]` | An ordered list. Literals are `[1, 2, 3]` and the empty `[]` (D-30). |
| `Map[K, V]` | A key-value map. Keys are `String` or `Int`. Iteration follows insertion order. Literals are `{"a": 1, "b": 2}` and the empty `{}` (D-30). |
| `Option[T]` | `Some(value)` or `None` (D-29). |
| `Result[T]` | `Ok(value)`, or `Err(error)` carrying an `Error` (D-12, D-29). |
| `Error` | The built-in error value (D-12). |
| `Json` | A value that `json.parse` read from a JSON text. Only its operations look into it (D-56, section 14.5). |
| `record`, `enum` | User-defined nominal types (D-20, D-21). |
| function types | Values created with `fn`. Their type syntax is Open (O-5). |
| capability types | `ReadFiles`, `WriteFiles`, `Command`, `Env`, `Stdin`, `Stdout`, `Stderr`, `Args` (names Provisional, D-03). |

- There is no null. Absence is expressed with `Option`.
- There are no implicit conversions. Convert explicitly, for example with
  `count.to_float()` (D-13).
- All values have value semantics. No value can be changed through another
  name (D-07).

## 4. Bindings

```muga
let name = "muga"
let mut total = 0
total = total + 1
```

Rules (D-17):

- `let` declares an immutable binding, and `let mut` a mutable one.
- `x = e` reassigns `x`. This is allowed only when `x` was declared with
  `let mut`, and the type of `e` must equal the type of `x`.
- Declaring a name that is already visible in an enclosing scope is an error
  (no shadowing). This includes the names of modules and functions (D-32).
- An unused `let` binding is an error, and so is an unused parameter of a
  named function. The variable of a `for` loop and a parameter of an
  anonymous function may stay unused (D-43).
- A `let mut` binding that is never reassigned is an error.
- Every binding is initialized at its declaration. There is no `let x` without
  a value.
- Function parameters are immutable bindings.
- A local variable's type is inferred from the whole function body. An empty
  collection, as in `let mut names = []`, takes its element type from how the
  body uses it. A type that the body never determines is an error (D-30).
- Local variables carry no type annotations. `let x: Int = 1` is an error
  that suggests `let x = 1` (D-30).

## 5. Functions

### 5.1 Declarations

```muga
fn area(w: Int, h: Int): Int {
  w * h
}
```

- Parameter types and return types are required (D-25). `: Unit` is never
  omitted (D-36).
- A block evaluates to its last expression. `return expr` exits early.
  `return` always takes a value: in a function that returns `Unit`, it is
  `return unit` (D-43).
- `return` is an expression that fits any type, so it can end a block or a
  `match` arm, as in `if n < 0 { return Err(error("negative")) }` (D-36).
  It gives no value. What is built around it still has one type, which the
  rest of the function determines: `let x = return 1` and `(return 1).len()`
  are errors, because nothing determines it.
- There is no overloading. Within a module, a name refers to one function,
  except that `self` functions are told apart by the type of `self` (5.2).

### 5.2 `self` Functions And Call Style

A function whose first parameter is named `self` can only be called with a
dot. Every other function can only be called directly (D-09).

```muga
fn is_adult(self: User): Bool {
  self.age >= 18
}

u.is_adult()    // ok
is_adult(u)     // error: call it as u.is_adult()
max(1, 2)       // ok
1.max(2)        // error: call it as max(1, 2)
```

- `read(self: ReadFiles, ...)` and `read(self: Stdin, ...)` can coexist,
  because calls are resolved by the static type of the value before the dot.
  There is no dynamic dispatch.
- Fields and `self` functions belong to their type. One type cannot have a
  field and a `self` function with the same name (D-32).
- `a.f(x)` has one reading. When `a` is a module, it calls the module's
  function `f`. Otherwise it uses the field or the `self` function `f` of the
  type of `a` (D-32).
- Which types a program may declare `self` functions for is Open (O-10).
  How calls resolve across modules waits for modules (D-61).

### 5.3 Generic Functions

```muga
fn first[T](items: List[T]): Option[T] {
  items.get(0)
}

let config = json.decode[Config](text)?
```

- Type arguments are inferred at the call site. When they cannot be
  inferred, they are written explicitly in brackets (D-06).
- Brackets after a name hold type arguments when they start with a type name,
  and an index otherwise (D-33).
- There are no constraints. Which operations, such as `==`, are allowed on
  type parameters is Open (O-22).
- Records and enums cannot have type parameters (D-06).

### 5.4 Anonymous Functions

```muga
let adults = users.filter(fn(u) { u.age >= 18 })
```

- Anonymous functions use the `fn` keyword (D-19). Parameter types are
  inferred from the expected function type. Parameter annotations are written
  only when no expected type exists, such as when an anonymous function is
  bound to a local variable (Provisional).
- Anonymous functions capture values when they are created. Reassigning a
  captured variable inside an anonymous function is an error, so state is
  never shared through a closure (Provisional, follows from D-07).
- `?` and `return` are errors inside an anonymous function. The suggested fix
  is a `for` loop that builds the result. Use `map` and `filter` when a step
  cannot fail, and a `for` loop otherwise (D-34).

```muga
let mut texts = []
for path in paths {
  texts = texts.push(files.read(path)?)
}
```

## 6. Records

```muga
record User { name: String, age: Int }

let u = User { name: "a", age: 30 }
let older = u.with(age: u.age + 1)
```

- A record literal lists every field.
- `u.name` reads a field. Assigning to a field (`u.age = 31`) is an error. The
  suggested fix is `u = u.with(age: 31)` on a `let mut` binding (D-07).
- There are no tuples. Use a record to return several values (D-20).

## 7. Enums And `match`

```muga
enum Shape {
  Circle(Float),
  Rect { w: Float, h: Float },
  Empty,
}

fn area(s: Shape): Float {
  match s {
    Circle(r) => 3.14 * r * r,
    Rect { w, h } => w * h,
    Empty => 0.0,
  }
}
```

- A variant carries no data, one value, or named fields. `Rect(Float, Float)`
  is an error that suggests named fields (D-21).
- `match` must be exhaustive. Its arms have the form `pattern => expr`.
- `match` is the only way to branch on variants. There is no `if let`
  (D-21).
- `_` alone matches every other value, and there are no guards (D-52).
- A variant is written the same way where it is built and where it is
  matched, and it is never qualified by its enum: `Circle(r)`, not
  `Shape.Circle(r)`. Variant names are unique within a module (D-29).

The details of `match` (D-52, D-54, D-55):

- `match` takes a value of an enum, an `Option`, or a `Result`. A pattern is
  a variant, with a name or `_` for the value that the variant holds, or `_`
  alone for every other value. A number, a text, or a `Bool` as a pattern is
  an error that suggests `if`. A pattern holds no other pattern, and a
  lowercase name alone is not a pattern (D-52).
- An arm is `pattern => expr`, or `pattern => { ... }` with a block. A comma
  ends each arm, also an arm with a block, and the last arm may go without
  it. After `=>`, a `{` starts a block and never a map (D-54).
- The name that a pattern gives a value is visible in its arm only. It
  follows the rules of names: it cannot take a name that is visible
  (D-32), it cannot be reassigned, and it must be used (D-55).
- An arm that can never run is an error: a second arm for a variant, an arm
  after the arm for `_`, an arm for `_` after arms for every variant, and a
  `match` whose only arm is for `_` (D-55).
- The arms give values of one type, which is the type of the `match`. An arm
  that ends with `return`, `break`, or `continue` fits every type (D-36,
  D-45).
- A value of an enum is not compared with `==` (D-41), not interpolated
  (D-36), and not encoded by `json.encode`. A `match` tells its variants
  apart.
- A variant that holds data in an enum that a program declares, and with it
  a pattern with fields, comes after v1: no task uses one (D-24, D-57). The
  example above shows the design that D-21 keeps for that time. In v1 the
  compiler says that such a variant is not supported yet. The variants of
  `Option` and `Result` hold their values. How a pattern binds a field under
  another name is Open, and it waits with them (O-39).
- A variant cannot take the name of a built-in type or variant, of an enum,
  or of a record of the same file.

## 8. Expressions And Control Flow

- `if cond { a } else { b }` is an expression. `cond` must be a `Bool`;
  nothing else counts as true or false.
- `else` may be omitted when the block is `Unit`. `else if` chains exist
  (D-36).
- Loops (D-25):
  - `for x in list`
  - `for i in 0..n`, where the range excludes `n` (Provisional)
  - `for entry in map`, with `entry.key` and `entry.value` (D-20)
  - `while cond`
- Loops evaluate to `Unit`.
- `break` and `continue` (D-45):
  - `break` ends the innermost loop, and `continue` goes on with its next
    round.
  - Each is written alone. There are no labels, and `break` takes no value.
  - Each is an expression that gives no value, like `return` (D-36).
  - Outside a loop each is a compile error. This includes an anonymous
    function whose loop is around it, and the condition of a `while` and
    the collection of a `for`, which belong to the code around the loop.
- Element access (D-33):
  - `xs[i]` returns the element at `i`, and stops the program when `i` is out
    of range.
  - `xs.get(i)` returns an `Option`.
  - A map has only `m.get(key)`, which returns an `Option`.
- Operators:
  - `+ - * / %` require both operands to have the same numeric type (D-13).
  - Integer division truncates toward zero, and the remainder takes the sign
    of the dividend. `Float` division by zero follows IEEE 754 and does not
    stop the program (D-37).
  - `== != < <= > >=` compare values of the same type. `==` and `!=` accept
    `Int`, `Bool`, and `String`. `< <= > >=` accept `Int` and `String`. Every
    other type is an error (D-41).
  - Strings are ordered by Unicode scalar value, so `"Zoe" < "adam"` is
    `true` (D-41).
  - `&& || !` operate on `Bool`. `&&` and `||` evaluate the right side only
    when it decides the result.
  - `+` on `String` is an error that suggests interpolation (D-18).
  - Operators bind in this order, from loosest to tightest (Provisional):
    `||`, then `&&`, then the comparisons, then `+ -`, then `* / %`, then the
    prefix `!` and `-`, then calls, `.name`, `[i]`, and `?`. Comparisons do
    not chain: `a < b < c` is an error.
- Discarding a value that is not `Unit` is an error (D-17). The syntax for an
  intentional discard is Open (O-7).
- Interpolation `${expr}` accepts `Int`, `Float`, `Bool`, and `String` only.
  Any other type is an error that asks for an explicit conversion (D-36).
- A `Float` prints in the shortest form that reads back as the same value,
  always with a decimal point (D-37).

## 9. Errors And Stopping

### 9.1 `Result` And `?`

```muga
fn load(files: ReadFiles): Result[Json] {
  let text = files.read("config.json").context("cannot read the config file")?
  json.parse(text)
}
```

- `Result[T]` fails with `Error` (D-12). Its variants are `Ok(value)` and
  `Err(error)`. `error("message")` creates an `Error`, so a failure is written
  `Err(error("message"))` (D-29).
- `expr?` inside a function that returns `Result` returns the failure from
  the function (D-11).
- `?` on an `Option` is an error. Convert first with
  `opt.or_err("message")?` (D-25).
- `.context("message")` adds a context entry to a failing `Result`.
- An `Error` has a message, a kind, and a context chain. The kinds are
  `NotFound`, `PermissionDenied`, `InvalidData`, and `Other` (Provisional).
- A function that goes on after a failure takes the `Result` apart with
  `match` (section 7). `e.message()` gives what an `Error` says as one
  `String`: its context entries, the last one first, and then its message,
  joined by `: `. A program cannot read the kind (D-53).

### 9.2 Stopping On Bugs

- Out-of-range list indexing with `xs[i]`, `Int` overflow, and `Int` division
  by zero stop the program (D-10, D-33, D-37). Whether an explicit `panic` or
  `unwrap` exists is Open (O-14).
- `split` with an empty separator and `replace` with an empty text to look
  for stop the program as well (D-46).
- When the program stops, it writes the message, the source location, and
  the call stack to standard error, and exits with status 3 (D-37).
- Code cannot catch a stop. The runtime still releases resources, such as
  open files.

The layout of the report is Provisional:

```text
error: the program stopped: the index 2 is out of range: the list has 2 elements
  --> tool.muga:2:3
   |
 2 |   items[2]
   |   ^^^^^^^^
call stack:
  third at tool.muga:2:3
  main at tool.muga:7:18
```

## 10. Capabilities

### 10.1 Capability Values

- Capabilities are ordinary values (D-03). They can be passed as arguments,
  stored in records and lists, and captured by anonymous functions.
- User code cannot create a capability. Only the runtime (through `main`) and
  tests (through fakes, section 11) can (D-25). A top-level constant can
  never hold one.
- Narrowing returns a new capability with less authority. The original is
  unchanged (D-03). The rules of `only` (D-47):
  - `files.only(path)` and `out_files.only(path)` return a capability of the
    same type that is limited to `path` and everything under it. `only` is
    the one operation that returns a capability.
  - `only` never fails. An access through the narrowed capability is
    allowed when the path lies under `path` and under a granted path. Each
    of the two is checked as section 10.4 says for a grant: on the path as
    written, and after symbolic links are resolved. `path` itself is
    resolved when `only` runs.
  - `only` on a narrowed capability adds a limit, and an access must pass
    every limit. Nothing removes a limit, so narrowing never adds
    authority.
  - Paths keep their meaning. After `let inside = files.only("data")`, the
    file is `inside.read("data/a.txt")`.
  - An access outside a limit is an `Err` of kind `PermissionDenied`. Its
    message names the path that was given to `only`.
  - `commands.only("git")` limits command execution to one program
    (Provisional). No task uses it, so it is not implemented (D-24).

### 10.2 `main`

```muga
fn main(files: ReadFiles, commands: Command, out: Stdout): Result[Unit] {
  ...
}
```

- Every parameter of `main` must have a capability type. Each type may appear
  at most once, in any order, and the runtime supplies the values by type
  (D-35).
- `main` always returns `Result[Unit]` (D-36). On `Err`, the runtime writes
  the error and its context chain to standard error and exits with status 1
  (D-25).

The layout of that report is Provisional. The context that was added last
comes first. A kind other than `Other` is shown on a last line.

```text
error: cannot load the settings
  caused by: cannot read `settings.json`: it does not exist
  kind: NotFound
```

### 10.3 Granting

```text
$ muga run tool.muga --read data/ --write out/ --exec git --env HOME -- arg1 arg2
```

| Capability | Flag (Provisional) | Granted by default |
|---|---|---|
| `ReadFiles` | `--read <path>` (repeatable) | no |
| `WriteFiles` | `--write <path>` (repeatable) | no |
| `Command` | `--exec <program>` (repeatable) | no |
| `Env` | `--env <NAME>` (repeatable) | no |
| `Stdin`, `Stdout`, `Stderr`, `Args` | none | yes |

- If `main` requires a capability that was not granted, the program does not
  start. The error lists each missing capability and its flag, with a
  placeholder such as `--exec <program>` (D-04, D-35).
- An access outside a grant is an `Err` of kind `PermissionDenied`. Its
  message names the flag that would allow the access (D-35).
- Arguments after `--` reach the program through `Args`.
- A program whose `main` takes a capability needs its grant in every run,
  also in a run that does not use the capability. Task 07 searches standard
  input when it gets no path, and that run still has a `--read` grant.
- `--exec <program>` is the widest grant. It lets the Muga program run that
  program with any arguments, and the granted program is trusted in full.
  What it does on the Muga program's behalf, such as reading other files or
  reaching the network, is outside promise 3 (D-26).
- There is no network capability in v1 (D-05).
- The methods of each capability are listed in section 14.

### 10.4 Paths, Child Processes, And Output

Paths (D-38):

- A relative path is resolved against the working directory.
- An access is allowed when the path lies under a granted path. The check
  runs twice: on the path as written, with `.` and `..` resolved, and on the
  path after symbolic links are resolved.
- The two checks may be met by two grants: with `--read a --read b`, a
  symbolic link under `a` that leads into `b` is followed.
- `--read input` and `--read input/` mean the same.
- `WriteFiles` does not allow reading.
- Another process can change the file system between the check and the open.
  That race is outside the threat model (D-26).
- A grant covers paths. A hard link is a second path to a file, so a hard
  link under a granted path gives access to its file, wherever the other
  paths to that file are.
- `walk` lists a symbolic link that leads to a file outside every grant,
  under the name of the link, and `read` on that path is refused. To decide,
  `walk` asks the system what the link leads to. So the program learns
  whether the target is a file, and it reads nothing from the target (D-44).
- `rename` acts on an entry of a directory and not on what a link leads to.
  The links on the way to the directory are resolved for the check, and the
  last name is kept. Both paths need a write grant, and neither is read
  (D-48).

Child processes (D-38, D-44):

- A child process inherits the environment and the working directory. Its
  standard input is empty.
- `--exec git` matches the program name as the code writes it. A bare name is
  looked up on `PATH`. A name that contains `/` must equal the grant exactly.
- The standard error of a child that exits with status 0 is dropped. Output
  that is not valid UTF-8 is an `Err` of kind `InvalidData` (D-44).

Environment variables (D-38, D-50):

- `--env NAME` grants one variable.
- `env.get(name)` returns a `Result[Option[String]]`:
  - For a variable that was not granted, an `Err` of kind
    `PermissionDenied`. Its message names the flag, `--env NAME`.
  - For a variable that was granted, `Ok(Some(value))` when it is set, and
    `Ok(None)` when it is not.
- The details (D-51):
  - A grant names one variable by its exact name. A variable that was not
    granted is not looked up, so the answer does not depend on whether it
    is set.
  - `--env NAME=value` is an error of the command line. A grant does not
    set a variable.
  - A variable that is set to the empty text gives `Ok(Some(""))`.
  - A value that is not valid UTF-8 is an `Err` of kind `InvalidData`, and
    an empty name is an `Err`.
  - No operation lists or changes the environment.

Standard input (D-51):

- `input.read()` returns all of standard input as text. It is read once,
  and every call gives the same text. There is no operation that reads a
  part of it, as there is none for a file (D-39).
- Input that is not valid UTF-8 is an `Err` of kind `InvalidData`.

Output (D-37, D-42):

- Writes to `Stdout` and `Stderr` return `Unit`, so they take no `?`.
- When the reader has closed the pipe, as in `tool | head`, the program ends
  quietly, with status 0 (D-42).
- Any other write failure ends the program with a message and status 1.
- A line on `Stderr` is written at once, and what the program wrote to
  `Stdout` before it is written out first. So the two keep the order of the
  program where they lead to one place. The two rules above hold for
  `Stderr` as well (D-51).

## 11. Tests

```muga
fn count_lines(files: ReadFiles, path: String): Result[Int] {
  let text = files.read(path)?
  Ok(text.lines().len())
}

test "counts lines" {
  let files = ReadFiles.memory(...)   // Provisional, O-20
  assert_eq(count_lines(files, "a.txt")?, 2)
}
```

- `test "name" { ... }` is a top-level item in any file (D-16).
- A test body behaves like a function that returns `Result[Unit]`, so `?`
  works, and a failure fails the test (Provisional).
- `assert(cond)` and `assert_eq(actual, expected)` check results
  (Provisional).
- Fake capabilities, such as in-memory files or captured output, can only be
  created inside test blocks (D-16). Their API is Open (O-20).

## 12. Tools

| Command | Purpose |
|---|---|
| `muga run <file> [grants] [-- args]` | Check and run a program (D-04, D-15). |
| `muga check <file or dir>` | Report diagnostics without running. |
| `muga test [file or dir]` | Run `test` blocks. |
| `muga fmt [file or dir]` | Format source files. The formatting rules are Open (O-12). |

Exit statuses of `muga run` (D-37, D-42). A program cannot choose its
status.

| Status | Meaning |
|---|---|
| 0 | `main` returned `Ok`, or the reader of standard output closed the pipe. |
| 1 | `main` returned an `Err`. |
| 2 | The program did not start: a compile error, a missing grant, or a bad flag. |
| 3 | The program stopped on a bug (section 9.2). |

Exit statuses of `muga check` (D-42).

| Status | Meaning |
|---|---|
| 0 | No diagnostic. |
| 1 | One or more diagnostics. |
| 2 | The check did not start: a path that cannot be read, a directory with no `.muga` file, or a bad command line. |

Given a directory, `muga check` checks every `.muga` file under it
(Provisional).

Each diagnostic is text in English with a code, a location, the source line,
an explanation, and, when a fix exists, a `fix:` line (D-15, D-37). Codes are
numbered in order of creation. The exact wording below is an illustration.

```text
error[E012]: `total` is reassigned, but it was declared with `let`
  --> tool.muga:7:3
   |
 7 |   total = total + 1
   |   ^^^^^
  fix: declare it as `let mut total = 0` on line 3
```

The compiler recognizes habits from other languages and suggests the Muga
form (D-08, D-17). The cases include:

| Written | Suggested Muga form |
|---|---|
| reassigning a `let` binding | declare it with `let mut` |
| `const x = ...` | `let x = ...` |
| `var x = ...`, `x := ...` | `let mut x = ...` |
| `null`, `nil`, `undefined` | `Option` with `None` |
| `"a" + b` | `"a${b}"` |
| `(a, b)` tuple | a record |
| `x => ...`, `\|x\| ...` | `fn(x) { ... }` |
| `if let` | `match` |
| `match n { 1 => ... }`, `match text { "a" => ... }` | an `if` chain |
| `Ok(Some(x)) => ...`, `Some(1) => ...` | a name for the value, and `match` or `if` inside the arm |
| `Some(x) if x > 1 => ...`, `A \| B => ...`, `other => ...` | `if` inside the arm, one arm for each variant, `_` |
| prefix `try expr` | `expr?` |
| `v.push(1)` with the result discarded | `v = v.push(1)` |
| `f(x)` for a `self` function, `x.f()` for an ordinary function | the declared call style |
| `Rect(Float, Float)` variant | `Rect { w: Float, h: Float }` |
| `ok(x)`, `Ok(())`, `Err("text")` | `Ok(x)`, `Ok(unit)`, `Err(error("text"))` |
| `Shape.Circle(r)`, `Shape::Circle(r)` | `Circle(r)` |
| `Map.new()`, `HashMap::new()`, `dict()`, `[:]` | `{}` |
| `let x: Int = 1` | `let x = 1` |
| a local named like a module or a function, as in `let json = json.encode(rows)` | another name |
| `?` or `return` inside an anonymous function | a `for` loop that builds the result |
| `import json` for a standard module | no `import` |
| `import config` for another file | the functions in the same file: a program of v1 is one file (D-61) |
| a name in the wrong case, as in `fn LoadConfig` or `record user` | `load_config`, `User` |

## 13. Implementation Constraints

- Rust, edition 2024, with `unsafe_code = "forbid"`, `warnings = "deny"`, and
  Clippy lints denied.
- No external crates.
- Pipeline: lexer, parser, name resolution, type checking, typed intermediate
  representation, tree-walking evaluator (D-23).
- Inside the implementation, errors propagate as values (`Result`). No
  non-local exit may skip cleanup. Resource handles carry generation numbers,
  so a stale handle fails safely instead of reaching another resource. These
  follow the runtime lessons in VISION.md.
- Updating a value that nothing else holds happens in place (D-31). Values
  are reference counted, and an update copies a value only when it is shared.
  In `x = x.f(args)` on a `let mut` variable, the evaluator evaluates the
  arguments first and then moves the value out of `x`. Appending with
  `s = "${s}..."` works the same way.
- Nesting and recursion depth have limits that produce diagnostics instead of
  crashes (Provisional). The source may nest 150 levels deep, which is a
  compile error beyond that. Evaluation may nest 50,000 levels deep, counting
  each expression and loop that runs inside another, and the program stops
  beyond that (section 9.2).
- Target size: 10,000 to 20,000 lines of Rust, excluding tests (VISION.md).

## 14. Standard Library

The standard library holds only what the reference solutions of the task
suite use (D-24, D-39). This list covers all ten tasks. Task 10 uses nothing
that the others do not (O-1).

The operations of tasks 01, 02, and 05 are settled by D-39. The nine that
tasks 04, 06, and 08 added are settled by D-46, and each of them cites it
in the tables. The four that tasks 07 and 09 added are settled by D-51, and
the type of `env.get` by D-50. The six that task 03 added are settled by
D-56, and their details by D-58 to D-60.

Operations that appear only in the examples of this draft, such as
`json.decode`, `map`, `filter`, `join`, and `to_float`, are not part of the
library. Each joins the list when a task uses it. D-56 chose `json.parse`
over `json.decode` for task 03.

### 14.1 Capabilities

The receiver names show the types: `args: Args`, `files: ReadFiles`,
`out_files: WriteFiles`, `commands: Command`, `out: Stdout`, `err: Stderr`,
`input: Stdin`, and `env: Env`.

| Operation | Meaning |
|---|---|
| `args.list(): List[String]` | The arguments after `--`. |
| `files.read(path): Result[String]` | The whole file as text. Fails when the file is not valid UTF-8 (D-39). |
| `files.walk(dir): Result[List[String]]` | Every regular file under `dir`, at any depth, in ascending path order. Each path starts with `dir` as given. Does not follow symbolic links to directories. A symbolic link to a file is listed under its own name (Provisional), also when the file is outside every grant (D-44). |
| `files.size(path): Result[Int]` | The size of the file in bytes. A symbolic link is followed, and the checks are those of `read`. Fails for a directory (D-46). |
| `files.only(path): ReadFiles` | The capability, limited to `path` and everything under it (section 10.1; D-46, D-47). |
| `out_files.write(path, text): Result[Unit]` | Creates or replaces the whole file. The parent directory must exist. |
| `out_files.rename(from, to): Result[Unit]` | Gives the file `from` the path `to`. Fails when something exists at `to`, when `from` is a directory, and when the directory of `to` does not exist. A symbolic link is renamed itself. Both paths need a write grant (D-46, D-48). |
| `out_files.only(path): WriteFiles` | The capability, limited to `path` and everything under it (section 10.1; D-46, D-47). |
| `commands.run(program, args): Result[String]` | Runs the program and returns its standard output. Fails when the program cannot be started or exits with a status other than 0. The error carries the status and the standard error. Fails with the kind `InvalidData` when the output is not valid UTF-8. The standard error of a program that exits with status 0 is dropped (D-44). |
| `out.println(text): Unit` | Writes the text and a line break. |
| `err.println(text): Unit` | Writes the text and a line break to standard error, at once (section 10.4; D-51). |
| `input.read(): Result[String]` | All of standard input as text. Every call gives the same text. Fails with the kind `InvalidData` when the input is not valid UTF-8 (section 10.4; D-51). |
| `env.get(name): Result[Option[String]]` | The value of an environment variable, or `None` when it is not set. Fails when no `--env` grant names the variable (section 10.4; D-50, D-51). |

### 14.2 Strings

| Operation | Meaning |
|---|---|
| `text.lines(): List[String]` | Pieces between line breaks. A final line break does not start another piece. A `\r` before a line break is dropped. |
| `text.words(): List[String]` | Runs of characters that are not whitespace. Whitespace is every character with the Unicode property `White_Space` (Provisional). |
| `text.chars(): List[String]` | One string for each character (Unicode scalar value). There is no character type. |
| `text.split(separator): List[String]` | The pieces between the occurrences of the separator, found from left to right. There is one piece more than there are occurrences, so empty pieces are kept, and `"".split(",")` is one empty piece. An empty separator stops the program (D-46). |
| `text.trim(): String` | The text without the characters with the Unicode property `White_Space` at its start and at its end (D-46). |
| `text.contains(part): Bool` | Whether `part` occurs in the text. The empty string occurs in every text (D-46). |
| `text.replace(from, to): String` | The text with every occurrence of `from` replaced by `to`, found from left to right. An empty `from` stops the program (D-46). |
| `text.to_int(): Option[Int]` | The `Int` that the text writes: one or more ASCII digits, with an optional `-` in front. Everything else is `None`: a `+`, whitespace, `_`, another base, and a number that does not fit (D-46). |
| `==`, `!=`, `<` | Equality and ordering of strings. The order is by Unicode scalar value, so every uppercase ASCII letter comes before every lowercase one (D-41). |

### 14.3 Lists, Maps, And Ranges

| Operation | Meaning |
|---|---|
| `list.len(): Int` | Number of elements. |
| `list[i]` | The element at `i`. Stops the program when `i` is out of range (D-33). |
| `list.get(i): Option[T]` | The element at `i`, or `None`. |
| `list.push(x): List[T]` | A list with `x` added at the end. |
| `list.sort_by(before): List[T]` | A sorted list. `before(a, b)` returns `true` when `a` must come before `b`. The sort is stable. |
| `map.get(key): Option[V]` | The value for `key`, or `None`. |
| `map.set(key, value): Map[K, V]` | A map with `key` set to `value`. A key that is already in the map keeps its place in the order (Provisional). |
| `for entry in map` | Entries in insertion order, with `entry.key` and `entry.value` (D-20, D-30). |
| `a..b` | The integers from `a` up to, but not including, `b`. |

### 14.4 `Option`, `Result`, And `Error`

| Operation | Meaning |
|---|---|
| `option.or(default): T` | The value, or `default` for `None`. |
| `option.or_err(message): Result[T]` | The value, or a failure with `message` (D-25). |
| `result.context(message): Result[T]` | Adds a context entry to a failure (D-12). |
| `error(message): Error` | A new error value (D-29). |
| `e.message(): String` | What an `Error` says: its context entries, the last one first, and then its message, joined by `: ` (D-51, D-53). |

### 14.5 Standard Modules

| Operation | Meaning |
|---|---|
| `json.encode(value): String` | JSON text for a `String`, `Int`, `Float`, `Bool`, `List`, `Map` with `String` keys, `Option`, or record. The text has no spaces or line breaks. The entries of a map and the fields of a record keep their order. `None` becomes `null`, and `Some(x)` becomes the JSON of `x` (Provisional). It does not take a `Json` (D-56). |
| `json.parse(text): Result[Json]` | The value that a JSON text writes (D-56). Fails with the kind `InvalidData` when the text is not JSON. The message names the line and the column of the first problem (D-59). |

What `json.parse` accepts:

- The text is JSON as RFC 8259 defines it, and nothing more. A comment, a
  `,` before a closing bracket, a string between `'`, and a byte order mark
  are failures (D-58).
- An object that has the same key twice is a failure (D-58).
- A text that nests deeper than 100 lists and objects is a failure (D-59).

### 14.6 `Json`

Each operation gives the value as one kind, or `None` when the value is of
another kind (D-56). `null` gives `None` from each of them.

| Operation | Meaning |
|---|---|
| `value.as_object(): Option[Map[String, Json]]` | The entries of an object, in the order of the text. |
| `value.as_list(): Option[List[Json]]` | The elements of a list. |
| `value.as_string(): Option[String]` | The text of a string. |
| `value.as_int(): Option[Int]` | A number that is written with digits only, with an optional `-` in front, and that fits an `Int`. `80.0`, `8e3`, and a number that does not fit give `None` (D-60). |
| `value.as_bool(): Option[Bool]` | `true` or `false`. |

- Nothing else looks into a `Json`. It has no literal and no variants. It
  is not compared with `==`, not interpolated, not taken apart by `match`,
  not gone over by `for`, not read with brackets, and not a key of a map.
  Each of these is a compile error whose fix names the operations (D-56).
- No operation converts: `as_string()` gives `None` for a number, and
  `as_int()` gives `None` for a string (D-60).
- What `as_object()` and `as_list()` give are an ordinary `Map` and `List`.
  A `Json` is passed, returned, and kept in lists, maps, and records, as
  other values are.
- With these operations a program cannot tell `null` from a number that is
  not whole. An operation for that is added when a task needs it (D-56).

## Open Questions

These are settled in batches from the proposed defaults in
[DEFAULTS.md](./DEFAULTS.md) (D-28). Record each accepted answer in
DECISIONS.md. The task suite in PLAN.md decides which ones are needed for v1.

The questions below are still open.

- No task needs them. The ten tasks are written, and every question that a
  task raised is settled.
- O-27 and O-38 touch a settled decision. Reopening those needs explicit
  maintainer approval.
- The column **Proposed for** says when each would be decided. It is a
  proposal of 2026-12-12 for the last item of step 6 of PLAN.md, and the
  maintainer has not accepted it. The reasons are in
  [tasks/after-v1.md](./tasks/after-v1.md).
  - **after v1**: no reference solution uses what the question is about,
    and neither `muga test`, `muga fmt`, nor the evaluation needs it. O-21,
    O-36, and O-39 had this mark before.
  - **step 7**: decided when `muga test` or `muga fmt` is built.
  - **the maintainer**: no program answers it. The mark names the latest
    time for the decision.

| ID | Question | Proposed for |
|---|---|---|
| O-1 | The standard library API beyond what the ten tasks use (D-39, D-46, D-51, D-56). Task 10 added no operation. | after v1 |
| O-5 | The syntax of function types, such as `fn(Int): Bool`. | after v1 |
| O-7 | The syntax for intentionally discarding a non-`Unit` value, such as `let _ = expr`. | after v1 |
| O-10 | Where `self` functions may be declared (only for the program's own types?) and how dot calls resolve across modules. The second part waits for modules (D-61). | after v1 |
| O-12 | Formatter rules (indentation, line width, trailing commas). | step 7 |
| O-14 | Whether an explicit `panic` or `unwrap` exists. | after v1 |
| O-18 | Which expressions top-level constants may use. | after v1 |
| O-19 | The version number of the first redesign release. This is the maintainer's call under RELEASING.md. | the maintainer, at the release |
| O-20 | The API of test fakes, such as `ReadFiles.memory(...)` and capturing `Stdout`. | step 7 |
| O-21 | Whether modules can live in subdirectories. It waits for modules (D-61). | after v1 |
| O-22 | Which operations are allowed on type parameters, such as `==`. | after v1 |
| O-26 | What D-27 left of the evaluation protocol: which model runs the suite, how three trials count as "solved", whether some tasks are held out from tuning the language and the guide, and whether promise 2 has a test of its own. | the maintainer, before the first trial of step 8 |
| O-27 | Whether a record field may hold a capability. D-25 allows it. If every function takes one record that bundles all capabilities, signatures stop showing which authority each function uses (promise 2). Related: a parameter of function type can carry any capability its creator captured, so the wording of promise 2 may need a caveat. | the maintainer, before the release |
| O-36 | Time and randomness: capabilities, always available, or absent from v1. Without them, a program's result depends only on its granted inputs. | after v1 |
| O-37 | Calls on a type name. `ReadFiles.memory(...)` in section 11 is neither of the two call styles in D-09. Decide whether functions can be called through a type name, or give test fakes another spelling (with O-20). | step 7 |
| O-38 | The record update form. `u.with(age: u.age + 1)`, shown in D-07, is the only place where named arguments appear. Decide whether `with` is a special form, and its exact syntax. | after v1 |
| O-39 | The pattern syntax for binding a field under another name, which the no-shadowing rule makes necessary. D-52 settles the rest of the question: `match` works on enums only. It waits with the variants that have fields (D-57). | after v1 |

### Parts That No Task Uses

The sections above describe the parts below, and no reference solution of
the ten tasks uses them. None is implemented: `muga` reports each as a
compile error.

**Proposed on 2026-12-12, and not accepted:** each comes after v1, and the
decision that it rests on stays the design for that time, as D-21 does in
D-57. The sections change when the maintainer accepts this. The reasons are
in [tasks/after-v1.md](./tasks/after-v1.md).

| Part | Section | The design stays in |
|---|---|---|
| `Float`: the type, numbers such as `1.5`, `to_float()`, and the rules for dividing and printing one | 2, 3, 8 | D-13, D-37 |
| A function with a type parameter | 5.3 | D-06 |
| A type argument at a call, as in `json.decode[Config](text)` | 5.3 | D-06, D-33 |
| A function type, and an anonymous function in a variable or as an argument of a program's own function | 3, 5.4 | D-19 |
| A type on a parameter of an anonymous function | 5.4 | Provisional |
| A `self` function that a program declares | 5.2 | D-09 |
| The record update form `u.with(age: 31)` | 6 | D-07 |
| A top-level constant | 1 | D-25 |
| `commands.only("git")` | 10.1 | D-47 |
| `map`, `filter`, `join`, `to_float`, and `json.decode`, which appear in examples only | 2, 5.3, 5.4 | none |

Three parts are not in the table:

- Variants that hold data, and modules, come after v1 already (D-57, D-61).
- `test` blocks, `assert`, `assert_eq`, `muga test`, and `muga fmt` belong
  to step 7 of PLAN.md.
- An anonymous function as an argument of `sort_by` is part of v1.

### Settled Questions

| Question | Settled by |
|---|---|
| O-2, O-23, O-44 | D-30 |
| O-3, O-6, O-11, O-16, O-32, O-33, O-42, O-43, O-45 | D-36 |
| O-4 | D-29 |
| O-8, O-13, O-17, O-35 | D-37 |
| O-15 | D-38 |
| O-25 | D-26, D-38 |
| O-28 | D-31 |
| O-29 | D-40 |
| O-30 | D-32 |
| O-31 | D-33 |
| O-34 | D-34 |
| O-40 | D-39 |
| O-41 | D-35 |
| O-46, O-48 | D-41 |
| O-47, O-51 | D-42 |
| O-49, O-50 | D-43 |
| O-52, O-53 | D-44 |
| O-9 | D-45 |
| O-55 | D-46 |
| O-54 | D-47 |
| O-56 | D-48 |
| O-57 | D-49 |
| O-24 | D-52 |
| O-58 | D-53 |
| O-59 | D-54 |
| O-60 | D-55 |
| O-61 | D-56 |
| O-62 | D-58 |
| O-63 | D-59 |
| O-64 | D-60 |
| O-65 | D-61 |

Three questions are settled in part, and stay in the table above for what
remains:

- O-1 is settled for the slice by D-39, for tasks 04, 06, and 08 by D-46,
  for tasks 07 and 09 by D-51, and for task 03 by D-56.
- O-26 is settled in its main part by D-27.
- O-39 is settled by D-52, except for a pattern with fields.
