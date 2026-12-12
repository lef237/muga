# Two Sketches Of Task 03: The Type Of A JSON Value

Status: written on 2026-12-12 for the maintainer, who chose form C on the
same day (D-56). This file is kept as the record of that decision, and the
text below reads as it did before the choice. Form C is implemented now,
and `solution.muga` is sketch C under another comment.

Tasks 03 and 10 read JSON. `json.parse(text)` must return something, and
[PLAN.md](../../PLAN.md) names three forms for it. The maintainer asked for
the reference solution of [task 03](../03-validate-config.md) in two of
them, so that the choice rests on a real program:

- **A.** `Json` is a built-in enum, and `match` takes it apart.
- **C.** `Json` is a value that nothing looks into. Operations give its
  parts.

Form B, `json.decode[Config](text)` into a record of the program, is not
sketched. It stops at the first problem, and task 03 reports every problem.

## The Two Sketches

- [sketch-a.muga](./sketch-a.muga)
- [sketch-c.muga](./sketch-c.muga)

Both follow the rules that are settled today: patterns do not nest (D-52), a
comma ends every arm (D-54), and a name in a pattern is used or written `_`
(D-55).

How far they are checked:

- Neither runs, because `Json` and `json.parse` do not exist.
- The parser of today accepts both files. The only diagnostics are the ones
  for what is missing: the type `Json`, the function `json.parse`, and in
  sketch A the variants.
- The steps of the sketches, copied function by function into Python, give
  the seven expected outputs of the task. An independent Python program,
  written from the statement, wrote those expected outputs.

The two files are the same program. They differ in the eight places where a
value is taken apart, and nowhere else. One of the eight:

```muga
// A
    Some(value) => match value {
      JsonInt(number) => if number < 1 || number > 65535 {
        problems.push("${at}${key}: must be from 1 to 65535")
      } else {
        problems
      },
      _ => problems.push("${at}${key}: expected a whole number"),
    },
```

```muga
// C
    Some(value) => match value.as_int() {
      Some(number) => if number < 1 || number > 65535 {
        problems.push("${at}${key}: must be from 1 to 65535")
      } else {
        problems
      },
      None => problems.push("${at}${key}: expected a whole number"),
    },
```

## Size And Nesting

| | A | C |
|---|---|---|
| Lines, without comments and empty lines | 127 | 127 |
| Functions | 10 | 10 |
| `match` expressions | 14 | 14 |
| Deepest nesting of braces | 5 | 5 |
| Longest line | 113 characters | 113 characters |

- The deepest place is the same in both: a `for` loop, in a block, in an
  arm, in a `match`, in a function.
- Six of the functions hold a `match` in an arm of a `match`. The outer one
  asks whether the key is there, and the inner one asks for the kind. D-52
  is the reason: `Some(JsonString(text))` is not a pattern. Form C has the
  same two levels, because `as_string()` gives an `Option`.
- The longest line is a function signature with four parameters.

**For task 03 the two forms cost the same.** The difference is in what each
one adds to Muga, and in task 10.

## What Each Form Adds

Only what the sketches use is listed.

### A

The standard library:

- `json.parse(text): Result[Json]`.

The language:

- **A built-in type `Json` with variants that hold a value.** The sketch
  names five: `JsonObject(Map[String, Json])`, `JsonList(List[Json])`,
  `JsonString(String)`, `JsonInt(Int)`, and `JsonBool(Bool)`.
- **Two more variants that the sketch never names**, because `json.parse`
  must have a value for every JSON text: one for `null`, and one for a
  number that is not whole. They fall under `_`.
- **`match` on a third built-in family**, with seven variants. Today the
  checker knows `Option`, `Result`, and the enums of the program, whose
  variants hold nothing.
- **A type that contains itself.** A `Json` holds a `List[Json]`. Because
  `Json` is built in, the program declares no such type, and the sketch
  needs no rule for records or enums that contain themselves.
- **Eight names that every program loses**: `Json` and the seven variants.
  Types and variants share one namespace, and a variant is never qualified
  (D-29, D-32). That is also why the variants cannot be `String` or `List`.

What the sketch does not need, and form A still has to answer:

- **What the variant for other numbers holds.** The sketch never looks. The
  smallest answer is the text of the number as it is written, which needs
  no `Float`. Any answer with a `Float` brings in a type that no task uses.
- **Whether a program can build a `Json`.** D-29 says that a variant is
  written the same way where it is built and where it is matched. So
  `JsonList([JsonInt(1)])` would be a value, and then `json.encode` has to
  take a `Json`. Variants that can only be matched would be a new kind of
  thing.
- **How deep a value can nest.** Today a value never nests deeper than its
  type, so freeing a value cannot use up the stack (PLAN.md, step 4). A
  limit in `json.parse` keeps that for a parsed value. A program that
  builds a `Json` in a loop has no such limit.

Data in the variants of an enum that the program declares is **not** needed
by the sketch. See [The Other Two Points](#the-other-two-points).

### C

The standard library, six operations:

| Operation | Meaning |
|---|---|
| `json.parse(text): Result[Json]` | The value that the text writes. |
| `value.as_object(): Option[Map[String, Json]]` | The entries, in the order of the text, or `None` when the value is not an object. |
| `value.as_list(): Option[List[Json]]` | The elements, or `None`. |
| `value.as_string(): Option[String]` | The string, or `None`. |
| `value.as_int(): Option[Int]` | The number when it is whole and fits an `Int`, or `None`. |
| `value.as_bool(): Option[Bool]` | `true` or `false`, or `None`. |

The language: nothing. `Json` is one more built-in type, like `Error`: it
has no literal, it is not compared, and it is not interpolated.

What the sketch does not need, and form C can leave until a task does
(D-24):

- An operation for `null`, and one for a number that is not whole. With the
  five operations a program cannot tell these two apart. Task 03 does not
  have to.
- A way to build a `Json`. `json.encode` already writes records, maps, and
  lists.

### Common To Both

- The parser of JSON, with a limit on nesting that gives an `Err`.
- Details that the fixtures avoid and the implementation must settle: an
  object with the same key twice, a whole number that does not fit an
  `Int`, and what `Err` a broken text gives.
- The entries of an object keep the order of the text. Task 03 prints
  unknown keys in that order, and a `Map` keeps it (D-30).

## Estimated Size Of The Implementation

Rough numbers, from what batch 2 cost: `enum`, `match`, and three
capabilities were about 1,200 lines that are not tests.

| Part | A | C |
|---|---|---|
| The JSON parser, the type `Json`, its value | 300 to 350 | 300 to 350 |
| The seven variants: building, patterns, coverage, their diagnostics | 300 to 400 | none |
| `json.encode` of a `Json`, and a limit for values that a program builds | 50 to 100 | none |
| The five operations, and the `fix:` lines for other spellings | none | 100 to 150 |
| **Total, without tests** | **650 to 850** | **400 to 500** |
| The guide | a table of seven variants, and the rules for them | five rows in the table of the standard library |

If form A also brings data into the variants of the program's own enums, add
500 to 700 lines: the declarations, building, patterns with fields and the
rest of O-39, and a rule for a type that contains itself.

## For The Reader

A reviewer reads this in A:

```muga
      JsonString(text) => ...,
      _ => problems.push("${at}${key}: expected a string"),
```

and this in C:

```muga
      Some(text) => ...,
      None => problems.push("${at}${key}: expected a string"),
```

- In A the kind stands in the arm. In C it stands one line up, in
  `match value.as_string()`. Both say it once.
- In A `_` means "the six other kinds". The reader must know that there
  are six. In C `None` means "not a string", and the reader needs only
  `Option`, which every Muga program already uses.
- A reviewer of A must know seven variant names, and one of them is not
  what the name suggests: a number is `JsonInt` or the other variant. A
  reviewer of C must know five operations, each with its kind in its name.
- Neither form hides a failure. A missing arm is a compile error in both.

For task 03 the two read equally well.

## Where An Agent May Trip

In step 8 an agent writes the solution from the guide alone.

A:

- **A nested pattern.** `Some(JsonString(text)) => ...` is what the habit of
  other languages gives. It is a compile error (D-52) whose fix shows the
  two levels. Each of the six checks has this shape, so the first attempt is
  likely to hit it.
- **The names of the variants.** `Json.String(text)`, `String(text)`, and
  `JsonNumber(n)` with `n` as an `Int` are all guesses that need a
  diagnostic with the Muga form.
- **Task 10.** An agent has to see that it should write its own functions
  that give a kind or fail. Without them the program nests three levels for
  each field.

C:

- **The names of the operations.** `value.get("port")` and `value["port"]`
  on a `Json`, `as_str()`, `is_string()`, and `to_int()` are the guesses.
  Each is a compile error that can show the Muga form.
- **`?` on an `Option`.** `value.as_int()?` is an error that names
  `or_err` (D-25). The guide already states it.
- **`.or("")` to get on.** `value.as_string().or("")` turns a wrong kind
  into an empty string, and the program then reports "must not be empty".
  This is quiet in the program, and the checks of the task catch it.

## The Three Promises

- **One way to write it.**
  - A: `match` is the one way. For a program that picks fields, every
    program writes the same small functions again (see task 10). If the
    library later gives them, there are two ways to take a value apart.
  - C: the operation is the one way, followed by what an `Option` already
    has: `match`, `or`, and `or_err`.
- **The signature tells you what it does.** The same in both. `Json` appears
  in signatures, and the checking functions take no capability.
- **Only the authority you grant.** The same in both. `json.parse` reads
  nothing and reaches nothing. Under A, a `Json` that a program builds can
  nest without a limit, which the runtime must then handle.

How someone from another language can misread each form (D-17):

| Form | Misreading | What happens |
|---|---|---|
| A | A pattern can hold a pattern. | A compile error. Loud. |
| A | The variant for a number holds every number. | `JsonInt(n)` does not match `80.5`, which falls under `_`. The program reports a wrong kind. Loud in the output. |
| A | `value == JsonNull` compares. | A compile error that names `match` (D-41). Loud. |
| C | `as_int()` gives an `Int`. | A type error that names `Option[Int]`. Loud. |
| C | `as_int()` gives `80` for `80.0`. | `None`, which the program must handle. Loud by the type, and the reason is not shown. |
| C | `as_string()` turns any value into text. | `None` for a number. Loud by the type. |
| C | A `Json` has `get` or an index. | A compile error that names `as_object()`. Loud. |

## Task 10

Task 10 fetches JSON with `curl` and prints selected fields. It does not
validate: when a field is not there, the program fails. The middle of such a
program, in form C:

```muga
  let root = answer.as_object().or_err("the answer is not an object")?
  let items = root.get("items").or_err("the answer has no `items`")?
    .as_list().or_err("`items` is not a list")?
  for item in items {
    let issue = item.as_object().or_err("an item is not an object")?
    let id = issue.get("id").or_err("an item has no `id`")?
      .as_int().or_err("`id` is not a whole number")?
    out.println("#${id}")
  }
```

Each step is one line, and each failure has its own message.

In form A there is no `as_int()`. The program writes it:

```muga
fn int(value: Json, what: String): Result[Int] {
  match value {
    JsonInt(number) => Ok(number),
    _ => Err(error("${what} is not a whole number")),
  }
}
```

It needs one such function for each kind that it reads: an object, a list, a
whole number, and a string. That is 24 lines before the first field is
printed. A whole program that prints the id and the title of each item is 16
lines in C and 36 in A. Without the functions, each field is a `match` in a
`match` in a `match`.

So task 10 is where the forms differ: C is shorter, and A makes every
program that reads JSON start with the same four functions.

## Where A Is Stronger

The statement of task 03 does not ask what was found, only what was
expected. A validator could say `port: expected a whole number, found a
string`. The statement leaves that out, because PLAN.md asks for the place
of each problem and nothing more. The choice matters for this comparison, so
it is stated here.

With "found", form A adds one function, and the compiler checks that it
names every kind:

```muga
fn kind(value: Json): String {
  match value {
    JsonObject(_) => "an object",
    JsonList(_) => "a list",
    JsonString(_) => "a string",
    JsonInt(_) => "a whole number",
    JsonNumber(_) => "a number that is not whole",
    JsonBool(_) => "true or false",
    JsonNull => "null",
  }
}
```

Form C cannot write it with its five operations: they do not tell `null`
from a number that is not whole. It needs a seventh operation, such as
`value.kind(): String`. Then the library chooses the words, and a program
that compares the text, as in `value.kind() == "nul"`, is wrong without a
message.

The same holds for every program that must treat all kinds, such as one that
prints any JSON value. No task of the suite is such a program.

## Recommendation

**C.** The maintainer decides.

- Task 03 costs the same in both.
- Task 10 is shorter in C, and in A every program that reads JSON repeats
  the same functions.
- C adds nothing to the language. A adds a third built-in family, eight
  reserved names, and three questions that no task asks: what the other
  number holds, whether a program builds a `Json`, and how deep a built
  value may nest.
- C is about 250 to 350 lines smaller, and it does not pull data into the
  variants of the program's enums.
- What C gives up is a program that must treat every kind of value. D-24
  says to add that when a task needs it. One operation, `kind`, or the
  variants of A can come later, and C does not stand in their way.

The spelling `as_object` and its four siblings is provisional. `to_int` on a
`String` already gives an `Option[Int]`, so `to_` is the other candidate.
`as_` is proposed because `value.to_string()` reads as "the JSON text of any
value", which is not what it would do.

## The Other Two Points

PLAN.md lists two more points to decide before the third batch.

**Data in the variants of an enum that a program declares.**

- Neither sketch declares an enum.
- Under C, no task needs them. D-24 then puts them after v1, D-21 stands as
  it is, and the compiler keeps saying "not supported yet".
- Under A, the sketch does not need them either: only the built-in `Json`
  has data. A language whose one built-in enum holds data and whose own
  enums cannot is hard to explain in the guide, so A is a strong reason to
  bring them in, for 500 to 700 lines and the rest of O-39.

**`import` in v1.**

- Neither sketch needs a second file, and neither uses a `self` function.
- The choice of form touches the point in one way. Under A, tasks 03 and 10
  would share the four functions of the section on task 10, and a module
  that holds them is the natural use of `import`. Under C nothing is
  shared.
- So under C, `import` has a task only if task 10 is written to be given a
  module on purpose. If it is not, D-24 puts modules after v1. That takes
  section 1 of SPEC.md, O-10 in part, and O-21 out of v1, which is a large
  cut and the maintainer's call.
- This is best decided when task 10 is sketched. The sketch of task 10 in
  this document is short enough to stay in one file.
