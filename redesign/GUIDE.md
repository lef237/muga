# Muga Guide

Status: eighth draft (2026-12-13). It covers what `muga` runs today, which
is all ten tasks, and the tests of `muga test`.

This guide is all that an agent gets besides its task. It lists the whole
language and the whole standard library of this version. **What is not
listed here does not exist.** Do not guess an operation from another
language.

Every `muga` block below is a complete program, and `tests/e2e/guide.rs`
checks each one, and runs the tests of those that have tests.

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

- A program is one `.muga` file. Its top level holds only `fn`, `record`,
  and `enum` declarations, and `test` blocks ([Tests](#tests)).
- The program starts at `main`. `main` always returns `Result[Unit]`, and its
  last expression is `Ok(unit)`.
- A program reaches the outside world only through capability values.
  `main` takes the capabilities it needs as parameters, and passes them to
  other functions as ordinary arguments.

## Commands, Grants, And Exit Statuses

```text
muga check tool.muga
muga run tool.muga --read data/ --write out/ --exec git --env HOME -- arg1 arg2
muga test tool.muga
```

`muga check` reports every compile error without running the program. Each
error shows the line, and most have a `fix:` line that shows the Muga form.
When it finds no error, it prints nothing.

In what `muga` itself reports, a control character is shown as `�`: an
escape character in a line of the source, or in the message of an `Err`.
What a program prints with `out.println` is not changed.

`muga test` runs the `test` blocks of the file. See [Tests](#tests).

| Parameter type of `main` | Grant flag | Operations |
|---|---|---|
| `Args` | none | `args.list()` |
| `Stdout` | none | `out.println(text)` |
| `Stderr` | none | `err.println(text)` |
| `Stdin` | none | `input.read()` |
| `ReadFiles` | `--read <path>` | `files.read(path)`, `files.walk(dir)`, `files.size(path)`, `files.only(path)` |
| `WriteFiles` | `--write <path>` | `out_files.write(path, text)`, `out_files.rename(from, to)`, `out_files.only(path)` |
| `Command` | `--exec <program>` | `commands.run(program, args)` |
| `Env` | `--env <NAME>` | `env.get(name)` |

- Every parameter of `main` has one of these types. The names and the order
  are free, and each type appears at most once.
- A grant for a directory covers the directory and every path under it.
  `--read data` and `--read data/` mean the same. A flag can be given
  several times.
- `--env <NAME>` grants one environment variable, by its exact name. It
  does not set the variable: `--env MODE=fast` is refused.
- When a grant that `main` needs is missing, the program does not start. An
  access outside the grants is an `Err`. So a program whose `main` takes
  `ReadFiles` needs a `--read` flag in every run, also in a run that reads
  no file.
- A run need not use every capability that `main` takes. A program whose
  `main` takes `Stdin` and `ReadFiles` may read standard input in one run,
  and files in another.
- The arguments after `--` reach the program through `args.list()`. Every
  one of them does, also one that starts with `-`: after `--`, the
  arguments `--dry-run` and `-3` are two elements of the list.

| Exit status | Meaning |
|---|---|
| 0 | `main` returned `Ok(unit)`. |
| 1 | `main` returned an `Err`. The runtime writes its message to standard error. |
| 2 | The program did not start: a compile error, a missing grant, or a bad flag. |
| 3 | The program stopped on a bug: `xs[i]` out of range, `Int` overflow, division by zero, or an empty string given to `split` or `replace` as the text to look for. |

A program cannot choose its exit status. To report a problem and exit with
status 1, return `Err(error("message"))` from `main`, or let `?` pass a
failure up to it. A program that goes on after a problem writes its own
line with `err.println(text)`, and returns an `Err` from `main` at the end
when the run must count as failed.

For an `Err` from `main`, the runtime writes `error: ` and the message to
standard error. The first program of this guide, run with a file that does
not exist, writes this and exits with status 1:

```text
error: cannot check notes/missing.txt
  caused by: cannot read `notes/missing.txt`: it does not exist
  kind: NotFound
```

- The first line holds the message, or what `context` added last. Each
  `caused by:` line holds the message that the line above it was added to.
  An `Err(error("usage: long_lines <file>..."))` with no `context` is one
  line: `error: usage: long_lines <file>...`.
- A `kind:` line follows when the failure comes from the standard library
  and has a kind: `NotFound`, `PermissionDenied`, or `InvalidData`. A
  program cannot read the kind.
- So a program that must "write a message to standard error and exit with
  status 1" returns an `Err` from `main`, and does nothing more. Its `main`
  takes no `Stderr` for that. `Stderr` is for a program that goes on after
  a problem.

### Narrowing A Capability

`files.only(path)` gives a `ReadFiles` that reaches `path` and what is under
it, and nothing else. `out_files.only(path)` does the same for a
`WriteFiles`.

- Narrowing never fails, and it never adds anything. The narrowed capability
  reaches what the grants and `path` both cover.
- An access outside `path` is an `Err`. This includes a symbolic link under
  `path` that leads outside it.
- Paths keep their meaning: after `let inside = files.only("data")`, the
  file is still `inside.read("data/a.txt")`.
- Narrowing again adds another limit. Nothing removes a limit.
- Narrow where the work is handed over, as in `report(files.only(dir), dir)`.
  Then `report` cannot reach outside `dir`, whatever grants the program was
  started with.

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
  and types and variants in `PascalCase`.

Variables:

- `let x = 1` cannot be reassigned. `let mut x = 1` can: `x = x + 1`. There
  is no `+=` and no `++`.
- A local variable has no type annotation: `let x: Int = 1` is an error.
- A name cannot be declared again while it is visible. This also holds for
  the name of a function, and for `json` and `fake`: `let json = ...` is
  an error.
- Every `let` variable and every parameter of a named function must be used.
  A `let mut` variable must be reassigned somewhere.
- A value that is not `Unit` must be used: `xs.push(1)` alone on a line is an
  error. Nothing throws a value away: there is no `let _ = ...`. What
  `commands.run` gives is used as well: bind it with `let output = ...`,
  and print `output` when it is not `""`.

Functions:

- Parameter types and the return type are always written, also `: Unit`.
- The value of a block is its last expression. `return value` leaves the
  function early. In a function that returns `Unit`, it is `return unit`.
  `return` may stand in any block of the function: in a loop, in an `if`,
  and in the block of an arm.
- Your own functions are called as `f(x)`. The operations of the standard
  library are called with a dot: `xs.len()`. You cannot declare a function
  that is called with a dot, and no parameter is named `self`:
  `fn is_adult(user: User): Bool` is called as `is_adult(user)`.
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
- `if` and `match` give a value wherever a value stands: after `let x =`,
  on the right of an assignment as in `label = if n == 1 { "a" } else { "b" }`,
  as an argument of a call as in `show(if n == 1 { "a" } else { "b" })`,
  and as the value of an arm.
- The loops are `for x in list`, `for i in 0..n` (which leaves out `n`),
  `for entry in map`, and `while cond`.
- `break` ends the innermost loop, and `continue` goes on with its next
  round. Each is written alone: there are no labels, and `break` takes no
  value. Inside an anonymous function they cannot act on a loop around it.
- `match` runs the arm that fits a value of an enum, an `Option`, or a
  `Result`. See [Enums And `match`](#enums-and-match).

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
| an enum | Declared as `enum Mode { Dev, Prod }`. Its values are written `Dev` and `Prod`. |
| `Json` | It is never written. `json.parse(text)?` gives one. See [Reading JSON](#reading-json). |

- There is no `Float`, no null, and no tuple. A record groups several
  values, for example to return them from a function.
- A value never changes. `push` and `set` return a new list or map, so the
  result is assigned back: `xs = xs.push(x)`. A field cannot be assigned.
  Build a new record instead.
- `[]` and `{}` take their type from how the function uses the variable.
  The use may come later: `let mut rows = []` gets its type from
  `rows = rows.push(row)`, and `let mut seen = {}` from
  `seen = seen.set(path, true)`. An empty literal that is returned or
  passed to a function takes the type that stands there: the return type,
  or the type of the parameter.
- `"${expr}"` puts the value of any expression into a string. The value is
  an `Int`, a `Bool`, or a `String`. This is how strings are joined, as in
  `"${a}${b}"`, and how an `Int` becomes text. `a + b` is an error for
  strings.
- `text.to_int()` turns a `String` into an `Option[Int]`.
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

## Enums And `match`

```muga
// Says what to do at a traffic light.
// Run: muga run light.muga -- red

enum Light {
  Red,
  Yellow,
  Green,
}

fn parse(text: String): Option[Light] {
  if text == "red" {
    Some(Red)
  } else if text == "yellow" {
    Some(Yellow)
  } else if text == "green" {
    Some(Green)
  } else {
    None
  }
}

fn action(light: Light): String {
  match light {
    Red => "stop",
    Green => "go",
    _ => "wait",
  }
}

fn main(args: Args, out: Stdout): Result[Unit] {
  let text = args.list().get(0).or_err("usage: light <color>")?
  match parse(text) {
    Some(light) => out.println(action(light)),
    None => {
      out.println("`${text}` is not a color of a traffic light")
      out.println("the colors are red, yellow, and green")
    },
  }
  Ok(unit)
}
```

- An `enum` declares a type whose values are its variants. A variant is
  written alone, as `Red`, and never as `Light.Red`. A variant holds no data
  in this version. The name of a variant is used once in a file.
- `match value { pattern => result, ... }` runs the first arm whose pattern
  fits the value. The value is of an enum, an `Option`, or a `Result`. To
  tell an `Int`, a `String`, or a `Bool` apart, use `if`.
- A pattern is a variant: `Red`, `None`, `Some(name)`, `Ok(name)`, or
  `Err(name)`. The name stands for the value inside, and it exists only in
  its arm. It must be used: write `Some(_)` when the arm does not need the
  value. A pattern holds no number, no text, and no other pattern.
- `_` alone fits every other value. Its arm is the last one.
- The arms name every variant once, or end with an arm for `_`. A variant
  without an arm is a compile error, and so is an arm that can never run.
- A comma ends every arm, also an arm that is a block.
- After `=>` comes one expression, or a block `{ ... }` whose value is its
  last expression. An assignment needs a block:
  `None => { count = count + 1 },`. An arm that does nothing is an empty
  block: `None => {},`.
- `match` is an expression, as in `let label = match light { ... }`. Every
  arm then gives a value of the same type. An arm that ends with `return`,
  `break`, or `continue` gives none and fits.
- There is no `if let`, no condition on an arm, and no `Red | Green`.
- A value of an enum cannot be compared with `==`, put into `"${...}"`, or
  given to `json.encode`. Write a function with a `match`, as `action`
  above.

## Errors And Missing Values

- `error("message")` makes an `Error`, and `Err(error("message"))` is a
  failure.
- `expr?` takes the value out of a `Result`. When the `Result` is an `Err`,
  the function returns that `Err` at once. `?` is only allowed in a function
  that returns a `Result`.
- `result.context("message")` adds a line to a failure. It goes before the
  `?`.
- A function that cannot go on passes a failure up with `?`. A function that
  can go on takes the `Result` apart with `match`: `Ok(value) => ...` and
  `Err(e) => ...`.
- `e.message()` is the message of the `Error` as a `String`. Nothing else
  can be read from an `Error`. A function whose caller must tell kinds of
  failure apart returns an enum of its own.
- A failure of `read`, `walk`, `size`, `write`, `rename`, or `run` already
  says what went wrong. Its message names the path or the program, and for a program that
  failed, the exit status and what the program wrote to standard error.
  The message starts with what failed, and not with the path. For
  `files.read("notes/missing.txt")` it is
  ``cannot read `notes/missing.txt`: it does not exist``, and for a file
  that is not text it is
  ``cannot read `notes/data.bin`: it is not valid UTF-8``. A line that must
  start with the path is written as `"${path}: ${e.message()}"`.
- A value comes out of an `Option` in three ways: `option.or(default)`,
  `option.or_err("message")?`, and `match`. `?` does not work on an `Option`
  itself, and an `Option` cannot be compared with `None`.
- `env.get(name)` is a `Result` of an `Option`. It fails when the run does
  not grant the variable, and it is `None` when the variable is not set. So
  a variable with a default is read as `env.get("HOME")?.or("/")`.

## Standard Library

This is the whole list.

| Operation | Meaning |
|---|---|
| `args.list(): List[String]` | The arguments after `--`. |
| `out.println(text): Unit` | Writes the `String` and a line break to standard output. |
| `err.println(text): Unit` | Writes the `String` and a line break to standard error. |
| `input.read(): Result[String]` | All of standard input as text. Every call gives the same text. Fails when the input is not UTF-8. |
| `env.get(name): Result[Option[String]]` | The value of the environment variable `name`, or `None` when it is not set. A variable that is set to the empty text gives `Some("")`. Fails when no `--env` flag names the variable. |
| `files.read(path): Result[String]` | The whole file as text. Fails when the file is not UTF-8. |
| `files.walk(dir): Result[List[String]]` | Every regular file under `dir`, at any depth, sorted in the order of `<`. Each path starts with `dir` as given: `walk("data")` gives `data/a.txt` and `data/sub/b.txt`. Fails when `dir` is not a directory. |
| `files.size(path): Result[Int]` | The size of the file in bytes. It works for every file, also one that is not text. Fails for a directory. |
| `files.only(path): ReadFiles` | The same capability, limited to `path` and what is under it. See [Narrowing A Capability](#narrowing-a-capability). |
| `out_files.write(path, text): Result[Unit]` | Creates or replaces the whole file. The directory must exist. |
| `out_files.rename(from, to): Result[Unit]` | Gives the file `from` the path `to`. The content is not read. Fails when something exists at `to` already, when `from` is a directory, and when the directory of `to` does not exist. Both paths need a `--write` grant. |
| `out_files.only(path): WriteFiles` | The same capability, limited to `path` and what is under it. |
| `commands.run(program, args): Result[String]` | Runs the program with a `List[String]` of arguments, and returns its standard output. Fails when the program cannot start or exits with a status other than 0. |
| `text.lines(): List[String]` | The pieces between line breaks. A line break at the very end starts no further piece: `"a\nb\n"` has 2 lines, and `""` has 0. A `\r` before a line break is dropped, so a file whose lines end with `\r\n` gives the same lines. |
| `text.words(): List[String]` | The runs of characters that are not whitespace. |
| `text.chars(): List[String]` | One string for each character. |
| `text.split(separator): List[String]` | The pieces between the separators. Empty pieces are kept: `"a,,b".split(",")` has 3 pieces, `"a,".split(",")` has 2, and `"".split(",")` has 1, which is `""`. A text without the separator is 1 piece. An empty separator stops the program. |
| `text.trim(): String` | The text without the whitespace at its start and at its end. |
| `text.contains(part): Bool` | Whether `part` occurs in the text. |
| `text.replace(from, to): String` | The text with every `from` replaced by `to`. An empty `from` stops the program. |
| `text.to_int(): Option[Int]` | The number that the text writes: digits, with `-` in front for a negative number. Zeros in front are taken: `"007"` gives 7. `None` for everything else, such as `""`, `"+5"`, `" 5"`, `"1.5"`, and a number that does not fit in an `Int`. |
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
| `e.message(): String` | The message of an `Error`. What `context` added comes first, each part followed by `: `. |
| `json.encode(value): String` | JSON text with no spaces or line breaks, for a `String`, `Int`, `Bool`, `List`, `Map` with `String` keys, `Option`, or record. The entries of a map and the fields of a record keep their order. The values nest: a list of maps gives `[{"name":"Ada"},{"name":"Bo"}]`. `json` needs no import. |
| `json.parse(text): Result[Json]` | The value that a JSON text writes. Fails when the text is not JSON, and the message names the line and the column. |
| `value.as_object(): Option[Map[String, Json]]` | The entries of a JSON object, in the order of the text. `None` when the `Json` is not an object. |
| `value.as_list(): Option[List[Json]]` | The elements of a JSON list. `None` when the `Json` is not a list. |
| `value.as_string(): Option[String]` | The text of a JSON string. `None` when the `Json` is not a string. |
| `value.as_int(): Option[Int]` | A JSON number that is written with digits only, with `-` in front for a negative number. `None` for every other value, such as `80.5`, `80.0`, `8e3`, `"80"`, and a number that does not fit in an `Int`. |
| `value.as_bool(): Option[Bool]` | `true` or `false`. `None` when the `Json` is neither. |

- A string has no `len`, `join`, `starts_with`, `ends_with`, `index_of`,
  slice, or change of case. Its length is `text.chars().len()`. What the
  list does not have is built from `chars()`, as the second program below
  does.
- `split` takes a separator of any length, so it also finds a marker:
  `"a TODO: b".split("TODO:")` is `["a ", " b"]`, and a text without the
  marker is 1 piece. `"src/lib/a.txt".split("/")` gives the pieces of a
  path, and the last piece is the name of the file.
- A list has no `map`, `filter`, `join`, or `contains`. Use a `for` loop that
  builds the result in a `let mut` variable.
- A map has no `keys`, `entries`, `len`, or `sort`. To sort its entries, copy
  them into a list of records with `for entry in map`, and sort the list.
- A `Json` has only the five operations whose names start with `as_`. It
  has no `get`, no `value["key"]`, no `len`, and no `is_...`. See
  [Reading JSON](#reading-json).
- Standard input is read whole. There is no operation that reads one line.
- The environment cannot be listed or changed.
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

### Text With Separators

```muga
// Adds up the `name = amount` lines of a file. Empty lines and lines with a
// `#` are skipped, and a line `end` ends the list.
// Run: muga run total.muga --read prices.txt -- prices.txt

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err("usage: total <file>")?
  let lines = files.read(path)?.lines()
  let mut total = 0
  for i in 0..lines.len() {
    let line = lines[i].trim()
    if line == "" || line.contains("#") {
      continue
    }
    if line == "end" {
      break
    }
    let parts = line.split("=")
    if parts.len() != 2 {
      return Err(error("${path}:${i + 1}: expected `name = amount`"))
    }
    let amount = parts[1].trim().to_int().or_err("${path}:${i + 1}: the amount is not a whole number")?
    out.println("${parts[0].trim().replace("_", " ")}: ${amount}")
    total = total + amount
  }
  out.println("total: ${total}")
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

### Narrowed Capabilities, Sizes, And Renames

```muga
// Marks the empty files under a directory: `a.txt` becomes `a.txt.empty`.
// Run: muga run mark_empty.muga --read notes/ --write notes/ -- notes

// `files` and `out_files` reach nothing outside `dir`: `main` narrowed them.
fn mark(files: ReadFiles, out_files: WriteFiles, dir: String, out: Stdout): Result[Int] {
  let mut marked = 0
  for path in files.walk(dir)? {
    if files.size(path)? > 0 || path.contains(".empty") {
      continue
    }
    out_files.rename(path, "${path}.empty")?
    out.println("${path} -> ${path}.empty")
    marked = marked + 1
  }
  Ok(marked)
}

fn main(files: ReadFiles, out_files: WriteFiles, args: Args, out: Stdout): Result[Unit] {
  let dir = args.list().get(0).or_err("usage: mark_empty <directory>")?
  let marked = mark(files.only(dir), out_files.only(dir), dir, out)?
  out.println("${marked} files marked")
  Ok(unit)
}
```

### Standard Input, Standard Error, And The Environment

```muga
// Numbers the lines of standard input. The variable NUMBER_FROM gives the
// first number. A line of more than 80 characters is reported on standard
// error, and then the run counts as failed.
// Run: muga run number.muga --env NUMBER_FROM < notes.txt

fn first_number(env: Env): Result[Int] {
  match env.get("NUMBER_FROM")? {
    None => Ok(1),
    Some(text) => text.to_int().or_err("NUMBER_FROM is not a whole number: `${text}`"),
  }
}

fn main(input: Stdin, env: Env, out: Stdout, err: Stderr): Result[Unit] {
  let first = first_number(env)?
  let lines = input.read()?.lines()
  let mut too_long = 0
  for i in 0..lines.len() {
    out.println("${first + i} ${lines[i]}")
    if lines[i].chars().len() > 80 {
      err.println("line ${first + i} has more than 80 characters")
      too_long = too_long + 1
    }
  }
  if too_long > 0 {
    return Err(error("${too_long} of ${lines.len()} lines are too long"))
  }
  Ok(unit)
}
```

### Going On After A Failure

```muga
// Prints the number of lines of each file. A file that cannot be read is
// reported, and the other files are still counted.
// Run: muga run count.muga --read notes/ -- notes/a.txt notes/b.txt

fn main(files: ReadFiles, args: Args, out: Stdout, err: Stderr): Result[Unit] {
  let paths = args.list()
  let mut failed = 0
  for path in paths {
    match files.read(path) {
      Ok(text) => out.println("${text.lines().len()} ${path}"),
      Err(e) => {
        err.println(e.message())
        failed = failed + 1
      },
    }
  }
  if failed > 0 {
    return Err(error("${failed} of ${paths.len()} files could not be read"))
  }
  Ok(unit)
}
```

Run with `notes/a.txt` and with `notes/missing.txt`, which does not exist,
this program writes two lines to standard error. The first is the line of
`err.println`, and the second is what the runtime writes for the `Err`:

```text
cannot read `notes/missing.txt`: it does not exist
error: 1 of 2 files could not be read
```

### Reading JSON

```muga
// Prints the name of a project and the tools that it needs, from a JSON
// file such as
//   {"name": "site", "private": true, "tools": [{"name": "node", "major": 20}]}
// Run: muga run project.muga --read project.json -- project.json

fn text_of(fields: Map[String, Json], key: String): Result[String] {
  let value = fields.get(key).or_err("`${key}` is missing")?
  value.as_string().or_err("`${key}` is not a string")
}

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let path = args.list().get(0).or_err("usage: project <file>")?
  let root = json.parse(files.read(path)?).context("`${path}` is not JSON")?
  let fields = root.as_object().or_err("`${path}` does not hold an object")?
  out.println("name: ${text_of(fields, "name")?}")

  // A key that may be missing: `get` gives `None` for a missing key, and
  // `as_bool` gives `None` for a value that is not `true` or `false`.
  let private = match fields.get("private") {
    Some(value) => value.as_bool().or_err("`private` is not true or false")?,
    None => false,
  }
  out.println("private: ${private}")

  let tools = match fields.get("tools") {
    Some(value) => value.as_list().or_err("`tools` is not a list")?,
    None => [],
  }
  for i in 0..tools.len() {
    let tool = tools[i].as_object().or_err("`tools[${i}]` is not an object")?
    let major = match tool.get("major") {
      Some(value) => value.as_int().or_err("`major` of tool ${i} is not a whole number")?,
      None => 0,
    }
    out.println("tool: ${text_of(tool, "name")?} ${major}")
  }
  Ok(unit)
}
```

- `json.parse` takes the text, and not a path. Read the file first.
- A `Json` is looked into in two steps. First ask for the kind that you
  expect: `as_object()`, `as_list()`, `as_string()`, `as_int()`, or
  `as_bool()`. Each gives an `Option`, and `None` means that the value is of
  another kind. Then take the value out of the `Option`, with `or`,
  `or_err`, or `match`.
- `as_object()` gives an ordinary `Map[String, Json]`. Read a key with
  `get`, which gives `None` for a key that is missing, and go over the
  entries with `for entry in`. `as_list()` gives an ordinary `List[Json]`.
- To tell a missing key from a value of the wrong kind, use `match` on
  `fields.get(key)`, and a second `match` inside the arm for `Some`:
  `Some(value) => match value.as_string() { ... },`.
- No operation converts. `as_string()` is `None` for `7`, `as_int()` is
  `None` for `"7"`, and `as_bool()` is `None` for `0`.
- `as_int()` is `None` for a number with a fraction or an exponent, also
  when its value is whole: `80.0` and `8e3` are not an `Int`.
- `null` gives `None` from each of the five operations. No operation tells
  `null` from a value of another kind.
- A `Json` cannot be compared with `==`, put into `"${...}"`, given to
  `match` or `for`, or given to `json.encode`. Take a `String`, an `Int`,
  or a `Bool` out of it first.
- The text must be plain JSON. A comment, a `,` before `]` or `}`, and a
  string between `'` are failures. So are an object that has the same key
  twice, and a text that nests deeper than 100 lists and objects.

### JSON From A Command

```muga
// Prints the name and the version of each package of a project, from the
// JSON that `cargo metadata` prints.
// Run: muga run packages.muga --exec cargo

fn text_of(fields: Map[String, Json], key: String, at: String): Result[String] {
  let value = fields.get(key).or_err("${at}.${key} is missing")?
  value.as_string().or_err("${at}.${key} is not a string")
}

fn main(commands: Command, out: Stdout): Result[Unit] {
  let text = commands
    .run("cargo", ["metadata", "--format-version", "1", "--no-deps"])
    .context("cannot ask `cargo` for the packages")?
  let root = json.parse(text).context("`cargo metadata` did not print JSON")?
  let fields = root.as_object().or_err("the output is not an object")?
  let found = fields.get("packages").or_err("packages is missing")?
  let packages = found.as_list().or_err("packages is not a list")?

  // Every line is built before the first one is printed. So a problem in
  // a later package leaves standard output empty.
  let mut lines = []
  for i in 0..packages.len() {
    let at = "packages[${i}]"
    let package = packages[i].as_object().or_err("${at} is not an object")?
    lines = lines.push("${text_of(package, "name", at)?} ${text_of(package, "version", at)?}")
  }
  for line in lines {
    out.println(line)
  }
  Ok(unit)
}
```

- `commands.run` gives what the program printed as a `String`, and
  `json.parse` reads it. A command that fails and a text that is not JSON
  are both an `Err`.
- The arguments are a list with one `String` for each argument. No shell
  reads them: a space, a `*`, or a quote inside an argument reaches the
  program as it is.
- Many programs take `--` as the end of their options. When an argument
  comes from outside, such as a path or an address from `args.list()`, put
  `"--"` before it, as in `["--fail", "--", address]`. Without it, an
  argument that starts with `-` is read as an option.
- `out.println` writes at once. A program that must print nothing when a
  later value is wrong builds its lines first, as this one does.
- The program that `--exec` names is trusted in full. It reads files and
  reaches hosts that the Muga program has no grant for.

## Tests

```muga
// Prints the number of lines of each file under a directory.
// Run:  muga run count.muga --read notes/ -- notes
// Test: muga test count.muga

fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let dir = args.list().get(0).or_err("usage: count <dir>")?
  for path in files.walk(dir)? {
    out.println("${files.read(path)?.lines().len()} ${path}")
  }
  Ok(unit)
}

test "prints one line for each file" {
  let files = fake.read_files({
    "notes/a.txt": "one\ntwo\n",
    "notes/sub/b.txt": "three\n",
  })
  let out = fake.stdout()
  main(files, fake.args(["notes"]), out)?
  assert_eq(fake.printed(out), "2 notes/a.txt\n1 notes/sub/b.txt\n")
}

test "fails without an argument, and prints nothing" {
  let out = fake.stdout()
  match main(fake.read_files({}), fake.args([]), out) {
    Ok(_) => assert(false),
    Err(e) => assert_eq(e.message(), "usage: count <dir>"),
  }
  assert_eq(fake.printed(out), "")
}
```

- A test is `test "name" { ... }` at the top level, in the same file as the
  code that it checks. The name is one line of plain text, and a file has
  each name once. A test takes nothing.
- The body is statements. It gives no value: it does not end with
  `Ok(unit)`. `?` works in it, and a failure that `?` passes on fails the
  test. `return` is an error in it.
- `assert(condition)` fails the test when the `Bool` is `false`.
- `assert_eq(actual, expected)` fails the test when the two values differ,
  and the report shows both. The values are two `Int`, two `Bool`, or two
  `String` values. Always compare with it: `assert(a == b)` is an error.
- For another type, compare its parts: `assert_eq(items.len(), 2)` and
  `assert_eq(items[0], "a")` for a list, `assert_eq(found.or(""), "a")`
  for an `Option`, and `assert_eq(point.x, 1)` for a record. For an enum,
  write a `match` whose other arms are `assert(false)`.
- A failure that is expected is checked with `match`, as the second test
  above does. `assert(false)` marks a place that the test must not reach.
- Neither assertion takes a message. There is no `assert_ne`: write
  `assert(a != b)`.
- `assert`, `assert_eq`, and `fake` exist only inside a `test` block. A
  function cannot use them, also not one that only a test calls.

A test calls the functions of the file with fakes, which it gets from the
module `fake`. A fake has the type of a capability, and it never touches a
real file, program, variable, or stream. This is the whole list:

| Function | Gives |
|---|---|
| `fake.args(list): Args` | An `Args` whose `list()` is the `List[String]`. |
| `fake.stdin(text): Stdin` | A `Stdin` whose `read()` gives the text. |
| `fake.stdout(): Stdout` | A `Stdout` that keeps what is printed to it. |
| `fake.stderr(): Stderr` | A `Stderr` that keeps what is printed to it. |
| `fake.printed(out): String` | Everything that was printed so far to a fake `Stdout` or `Stderr`, with the line break of each `println`. |
| `fake.read_files(files): ReadFiles` | Files in memory, from a `Map[String, String]`: each key is a path, and its value is the text of the file. |
| `fake.write_files(files): WriteFiles` | A `WriteFiles` that writes into the files of a fake `ReadFiles`. What the code wrote is read back from that `ReadFiles`. |
| `fake.command(answers): Command` | A `Command` that runs nothing, from a `Map[String, String]`: each key is a program and its arguments joined by single spaces, and its value is the output. `run` of any other command line is an `Err`. So is `run("git status", [])`, as in a run: the program is `"git"`, and `"status"` goes into the list. |
| `fake.env(variables): Env` | An `Env` from a `Map[String, String]` of names and values. A name that is not in the map is not set: `get` gives `Ok(None)`. |

- A fake with nothing in it takes an empty map or list: `fake.read_files({})`,
  `fake.command({})`, `fake.env({})`, `fake.args([])`.
- The files of a fake are named from one place: `a.txt`, `./a.txt`, and
  `/a.txt` are the same file. A directory exists while a file is under it,
  so `write` needs no directory, and `walk` of a directory without files is
  an `Err`.
- `only` limits a fake as it limits a capability of a run.
- Each test starts with nothing: a fake of one test is not seen by another.

```muga
// Writes the current branch of a repository and the name of the user to a
// file.
// Run:  muga run branch.muga --exec git --env USER --write out/ -- out/branch.txt
// Test: muga test branch.muga

fn main(commands: Command, env: Env, out_files: WriteFiles, args: Args): Result[Unit] {
  let path = args.list().get(0).or_err("usage: branch <file>")?
  let branch = commands.run("git", ["branch", "--show-current"])?.trim()
  let user = env.get("USER")?.or("unknown")
  out_files.write(path, "${branch} (${user})\n")?
  Ok(unit)
}

test "writes the branch and the user" {
  let files = fake.read_files({})
  let commands = fake.command({"git branch --show-current": "main\n"})
  let env = fake.env({"USER": "ada"})
  main(commands, env, fake.write_files(files), fake.args(["out/branch.txt"]))?
  assert_eq(files.read("out/branch.txt")?, "main (ada)\n")
}

test "writes nothing when git fails" {
  let files = fake.read_files({"out/branch.txt": "old\n"})
  let result = main(
    fake.command({}),
    fake.env({}),
    fake.write_files(files),
    fake.args(["out/branch.txt"]),
  )
  match result {
    Ok(_) => assert(false),
    Err(e) => assert(e.message().contains("cannot run `git branch --show-current`")),
  }
  assert_eq(files.read("out/branch.txt")?, "old\n")
}
```

```text
muga test tool.muga
muga test tools/
muga test
```

`muga test` runs the tests of one file, or of every `.muga` file under a
directory. Without a path, the directory is the working directory. It
takes no grant flag and no arguments after `--`: a test gets everything
from its fakes. `muga run` never runs a test, and `muga check` checks the
tests with the rest of the file.

The tests of a file run in the order of the file, and each prints one line.
A test that fails shows the reason:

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

| Exit status of `muga test` | Meaning |
|---|---|
| 0 | Every test passed, or there is no test. |
| 1 | A test failed, or a file has a compile error. No test of a file with a compile error runs. |
| 2 | A file could not be read, a directory has no `.muga` file, or the command line is wrong. |

A test fails when an assertion fails, when `?` passes a failure on, and
when the code stops on a bug, such as `xs[i]` out of range. The tests after
it still run.

## Not In This Version

`import`, `Float`, constants at the top level, functions with type
parameters, a parameter named `self`, a variant that holds a value, and a
function stored in a variable or passed to your own function. A program is
one file: what it needs is declared in that file. A value that several
places need comes from a function, as in `fn limit(): Int { 80 }`.
