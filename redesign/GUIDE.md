# Muga Guide

Status: first draft (2026-12-12). It covers what `muga` runs today, which is
the slice of three tasks. Each later task extends it.

This guide is all that an agent gets besides its task. It lists the whole
language and the whole standard library of this version. **What is not
listed here does not exist.** Do not guess an operation from another
language.

Every `muga` block below is a complete program, and `tests/e2e/guide.rs`
checks each one.

## A Program

```muga
// Prints every line that is longer than 80 characters.
// Run: muga run long_lines.muga --read notes/ -- notes/a.txt notes/b.txt

fn width(line: String): Int {
  line.chars().len()
}

fn check_file(files: ReadFiles, out: Stdout, path: String): Result[Int] {
  let lines = files.read(path).context("cannot check ${path}")?.lines()
  let mut found = 0
  for i in 0..lines.len() {
    if width(lines[i]) > 80 {
      out.println("${path}:${i + 1}: ${width(lines[i])} characters")
      found = found + 1
    }
  }
  Ok(found)
}

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let paths = args.list()
  if paths.len() == 0 {
    return Err(error("usage: long_lines <file>..."))
  }
  let mut total = 0
  for path in paths {
    total = total + check_file(files, out, path)?
  }
  out.println("${total} long lines")
  Ok(unit)
}
```

- A program is one `.muga` file. Its top level holds only `fn` and `record`
  declarations.
- The program starts at `main`. `main` always returns `Result[Unit]`, and its
  last expression is `Ok(unit)`.
- A program reaches the outside world only through capability values.
  `main` takes the capabilities it needs as parameters, and passes them to
  other functions as ordinary arguments.

## Commands, Grants, And Exit Statuses

```text
muga check tool.muga
muga run tool.muga --read data/ --write out/ --exec git -- arg1 arg2
```

`muga check` reports every compile error without running the program. Each
error shows the line, and most have a `fix:` line that shows the Muga form.
When it finds no error, it prints nothing.

| Parameter type of `main` | Grant flag | Operations |
|---|---|---|
| `Args` | none | `args.list()` |
| `Stdout` | none | `out.println(text)` |
| `ReadFiles` | `--read <path>` | `files.read(path)`, `files.walk(dir)` |
| `WriteFiles` | `--write <path>` | `out_files.write(path, text)` |
| `Command` | `--exec <program>` | `commands.run(program, args)` |

- Every parameter of `main` has one of these types. The names and the order
  are free, and each type appears at most once.
- A grant for a directory covers the directory and every path under it.
  `--read data` and `--read data/` mean the same. A flag can be given
  several times.
- When a grant that `main` needs is missing, the program does not start. An
  access outside the grants is an `Err`.
- The arguments after `--` reach the program through `args.list()`.

| Exit status | Meaning |
|---|---|
| 0 | `main` returned `Ok(unit)`. |
| 1 | `main` returned an `Err`. The runtime writes its message to standard error. |
| 2 | The program did not start: a compile error, a missing grant, or a bad flag. |
| 3 | The program stopped on a bug: `xs[i]` out of range, `Int` overflow, or division by zero. |

A program cannot write to standard error itself, and it cannot choose its
exit status. To report a problem and exit with status 1, return
`Err(error("message"))` from `main`, or let `?` pass a failure up to it.

## Rules

Most of these differ from some other language. Breaking one is a compile
error.

Layout and names:

- A statement ends at the line break. There are no semicolons.
- A statement continues on the next line when a bracket is still open, when
  the line ends with an operator, `=`, or a comma, or when the next line
  starts with `.`.
- Comments run from `//` to the end of the line.
- Functions, variables, parameters, and fields are written in `snake_case`,
  and types in `PascalCase`.

Variables:

- `let x = 1` cannot be reassigned. `let mut x = 1` can: `x = x + 1`. There
  is no `+=` and no `++`.
- A local variable has no type annotation: `let x: Int = 1` is an error.
- A name cannot be declared again while it is visible. This also holds for
  the name of a function and for `json`: `let json = ...` is an error.
- Every `let` variable and every parameter of a named function must be used.
  A `let mut` variable must be reassigned somewhere.
- A value that is not `Unit` must be used: `xs.push(1)` alone on a line is an
  error.

Functions:

- Parameter types and the return type are always written, also `: Unit`.
- The value of a block is its last expression. `return value` leaves the
  function early. In a function that returns `Unit`, it is `return unit`.
- Your own functions are called as `f(x)`. The operations of the standard
  library are called with a dot: `xs.len()`.
- An anonymous function is `fn(a, b) { ... }`. It can only be written
  directly as an argument of `sort_by`. `?` and `return` are errors inside
  it.
- A function can call itself.

Control flow:

- `if cond { ... } else if cond { ... } else { ... }`. A condition is a
  `Bool`, with no parentheses needed. `else` may be left out when the
  blocks give no value, as in a block that only assigns or prints.
- `if` is also an expression:
  `let label = if n == 1 { "line" } else { "lines" }`.
- The loops are `for x in list`, `for i in 0..n` (which leaves out `n`),
  `for entry in map`, and `while cond`.
- There is no `break` and no `continue`. Put the condition into `while`, or
  move the loop into a function and `return` from it.
- There is no `match`. An `Option` or a `Result` is used through the
  operations under [Errors And Missing Values](#errors-and-missing-values).

## Values

| Type | Written as |
|---|---|
| `Int` | `42`. 64 bits. |
| `Bool` | `true`, `false` |
| `String` | `"text"`. The escapes are `\"`, `\\`, `\n`, `\t`, and `\$`. |
| `Unit` | `unit` |
| `List[T]` | `[1, 2, 3]`, and `[]` for an empty list |
| `Map[K, V]` | `{"a": 1, "b": 2}`, and `{}` for an empty map. A key is a `String` or an `Int`. |
| `Option[T]` | `Some(x)`, `None` |
| `Result[T]` | `Ok(x)`, `Err(error("message"))` |
| a record | Declared as `record User { name: String, age: Int }`, built as `User { name: "a", age: 30 }` with every field, and read as `u.name`. |

- There is no `Float`, no null, no tuple, and no enum. A record groups
  several values, for example to return them from a function.
- A value never changes. `push` and `set` return a new list or map, so the
  result is assigned back: `xs = xs.push(x)`. A field cannot be assigned.
  Build a new record instead.
- `[]` and `{}` take their type from how the function uses the variable.
- `"${expr}"` puts the value of any expression into a string. The value is
  an `Int`, a `Bool`, or a `String`. This is how strings are joined, as in
  `"${a}${b}"`, and how an `Int` becomes text. `a + b` is an error for
  strings.
- Nothing turns a `String` into an `Int` in this version.
- `+ - * / %` work on `Int`. `/` drops the fraction: `-7 / 2` is `-3`.
- `==` and `!=` compare `Int`, `Bool`, and `String`. `<`, `<=`, `>`, and `>=`
  compare `Int` and `String`. No other type can be compared.
- `<` orders strings by Unicode scalar value, so uppercase names come before
  lowercase names: `"Zoe" < "adam"` is `true`.
- `&&`, `||`, and `!` work on `Bool`. `&&` and `||` evaluate their right
  side only when it decides the result, so `i < xs.len() && xs[i] == x`
  never reads past the end of the list.
- Operators bind in this order, loosest first: `||`, `&&`, the comparisons,
  `+ -`, `* / %`, then `!` and `-` in front of a value.

## Errors And Missing Values

- `error("message")` makes an `Error`, and `Err(error("message"))` is a
  failure.
- `expr?` takes the value out of a `Result`. When the `Result` is an `Err`,
  the function returns that `Err` at once. `?` is only allowed in a function
  that returns a `Result`.
- `result.context("message")` adds a line to a failure. It goes before the
  `?`.
- A failure cannot be caught or inspected. It can only be passed up.
- A failure of `read`, `walk`, `write`, or `run` already says what went
  wrong. Its message names the path or the program, and for a program that
  failed, the exit status and what the program wrote to standard error.
- A value comes out of an `Option` in two ways: `option.or(default)`, and
  `option.or_err("message")?`. `?` does not work on an `Option` itself, and
  an `Option` cannot be compared with `None`.

## Standard Library

This is the whole list.

| Operation | Meaning |
|---|---|
| `args.list(): List[String]` | The arguments after `--`. |
| `out.println(text): Unit` | Writes the `String` and a line break to standard output. |
| `files.read(path): Result[String]` | The whole file as text. Fails when the file is not UTF-8. |
| `files.walk(dir): Result[List[String]]` | Every regular file under `dir`, at any depth, sorted in the order of `<`. Each path starts with `dir` as given: `walk("data")` gives `data/a.txt` and `data/sub/b.txt`. Fails when `dir` is not a directory. |
| `out_files.write(path, text): Result[Unit]` | Creates or replaces the whole file. The directory must exist. |
| `commands.run(program, args): Result[String]` | Runs the program with a `List[String]` of arguments, and returns its standard output. Fails when the program cannot start or exits with a status other than 0. |
| `text.lines(): List[String]` | The pieces between line breaks. A line break at the very end starts no further piece: `"a\nb\n"` has 2 lines, and `""` has 0. |
| `text.words(): List[String]` | The runs of characters that are not whitespace. |
| `text.chars(): List[String]` | One string for each character. |
| `list.len(): Int` | The number of elements. |
| `list[i]` | The element at `i`, counted from 0. Out of range stops the program. |
| `list.get(i): Option[T]` | The element at `i`, or `None`. |
| `list.push(x): List[T]` | A list with `x` added at the end. |
| `list.sort_by(before): List[T]` | A sorted list. `before(a, b)` returns `true` when `a` must come before `b`. Elements that neither puts first keep their order. |
| `map.get(key): Option[V]` | The value for `key`, or `None`. There is no `map[key]`. |
| `map.set(key, value): Map[K, V]` | A map with `key` set to `value`. A key that is already in the map gets the new value and keeps its place. |
| `for entry in map` | The entries in the order in which their keys were first set, as `entry.key` and `entry.value`. |
| `option.or(default): T` | The value, or `default` for `None`. |
| `option.or_err(message): Result[T]` | The value, or a failure with the message. |
| `result.context(message): Result[T]` | Adds a line to a failure. |
| `error(message): Error` | A new error. |
| `json.encode(value): String` | JSON text with no spaces or line breaks, for a `String`, `Int`, `Bool`, `List`, `Map` with `String` keys, `Option`, or record. The entries of a map and the fields of a record keep their order. `json` needs no import. |

- A string has only `lines`, `words`, `chars`, the comparisons, and `${...}`.
  It has no `len`, `split`, `trim`, `contains`, or `join`. Its length is
  `text.chars().len()`. Anything else is built from `chars()`, as the second
  program below does.
- A map has no `keys`, `entries`, `len`, or `sort`. To sort its entries, copy
  them into a list of records with `for entry in map`, and sort the list.
- A child process gets the environment and the working directory of the
  program, and an empty standard input.

### Lists, Records, And Sorting

```muga
// Prints the words of a file, the longest first.
// Run: muga run longest.muga --read notes.txt -- notes.txt

record Word { text: String, length: Int }

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err("usage: longest <file>")?
  let mut words = []
  for text in files.read(path)?.words() {
    words = words.push(Word { text: text, length: text.chars().len() })
  }
  // Longer words come first. Words of the same length are in ascending order.
  let sorted = words.sort_by(fn(a, b) {
    a.length > b.length || (a.length == b.length && a.text < b.text)
  })
  for word in sorted {
    out.println("${word.length} ${word.text}")
  }
  Ok(unit)
}
```

### Text, One Character At A Time

```muga
// Prints the list items of a Markdown file: the lines that start with "- ".
// Run: muga run items.muga --read notes.md -- notes.md

fn starts_with(chars: List[String], prefix: List[String]): Bool {
  if prefix.len() > chars.len() {
    return false
  }
  let mut i = 0
  while i < prefix.len() && chars[i] == prefix[i] {
    i = i + 1
  }
  i == prefix.len()
}

// The characters from `start` to the end, as one string.
fn rest(chars: List[String], start: Int): String {
  let mut text = ""
  for i in start..chars.len() {
    text = "${text}${chars[i]}"
  }
  text
}

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err("usage: items <file>")?
  let prefix = "- ".chars()
  for line in files.read(path)?.lines() {
    let chars = line.chars()
    if starts_with(chars, prefix) {
      out.println(rest(chars, prefix.len()))
    }
  }
  Ok(unit)
}
```

### Maps

```muga
// Counts how often each character occurs in the arguments.
// Run: muga run letters.muga -- hello world

fn main(args: Args, out: Stdout): Result[Unit] {
  let mut counts = {}
  for arg in args.list() {
    for ch in arg.chars() {
      counts = counts.set(ch, counts.get(ch).or(0) + 1)
    }
  }
  for entry in counts {
    out.println("${entry.key} ${entry.value}")
  }
  Ok(unit)
}
```

### Commands And Files To Write

```muga
// Saves the names of the branches of a Git repository as a JSON array.
// Run: muga run branches.muga --exec git --write out/ -- out/branches.json

fn main(commands: Command, out_files: WriteFiles, args: Args): Result[Unit] {
  let path = args.list().get(0).or_err("usage: branches <output.json>")?
  let listing = commands
    .run("git", ["branch", "--format=%(refname:short)"])
    .context("cannot list the branches")?
  out_files.write(path, json.encode(listing.lines()))?
  Ok(unit)
}
```

## Not In This Version

`match`, `enum`, `import`, `test`, `break`, `continue`, `Float`, constants
at the top level, functions with type parameters, and a function stored in a
variable or passed to your own function. Nothing reads standard input or the
environment, and nothing writes to standard error.
