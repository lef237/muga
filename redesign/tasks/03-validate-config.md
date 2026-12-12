# Task 03: Validate A Configuration File

The reference solution follows D-56. Two sketches of it were compared
before that decision:
[03-validate-config/comparison.md](./03-validate-config/comparison.md).

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that checks a configuration file and
prints every problem that it finds. The file is written in JSON.

The program takes the path of the file as its one argument. It is run like
this:

```text
muga run solution.muga --read config/ -- config/good.json
```

The value of the file must be an object with these keys:

| Key | Required | Valid values |
|---|---|---|
| `name` | yes | a string that is not empty |
| `port` | yes | a whole number from 1 to 65535 |
| `debug` | no | `true` or `false` |
| `database` | yes | an object with the keys `host` and `port` |
| `database.host` | yes | a string that is not empty |
| `database.port` | yes | a whole number from 1 to 65535 |
| `users` | yes | a list of objects, each with the keys `name` and `role`; the list may be empty |
| `name` of a user | yes | a string that is not empty |
| `role` of a user | yes | `admin`, `editor`, or `viewer` |

- A whole number is a number that is written with digits only, as in
  `8080`, with an optional `-` in front. `80.5`, `8080.0`, and `8e3` are
  numbers, and they are not whole numbers.
- `null` is a value. A key whose value is `null` is not missing: its value
  has the wrong kind.

Print one line for each problem, in the form `<where>: <what>`.

`<where>` names the place of the problem:

- A key of the file is written as it is: `port`.
- A key of the database is written `database.host`.
- The users are counted from 0. The second user is `users[1]`, and its role
  is `users[1].role`.
- The value of the whole file is written `file`.

`<what>` is one of these:

| `<what>` | When |
|---|---|
| `missing` | A required key is not there. |
| `expected a string` | The value must be a string, and it is of another kind. |
| `expected a whole number` | The value must be a whole number, and it is of another kind. |
| `expected true or false` | The value must be `true` or `false`, and it is of another kind. |
| `expected an object` | The value must be an object, and it is of another kind. |
| `expected a list` | The value must be a list, and it is of another kind. |
| `must not be empty` | The value is the empty string. |
| `must be from 1 to 65535` | The value is a whole number outside that range. |
| `must be admin, editor, or viewer` | The value is a string, and it is none of the three. |
| `unknown key` | The object has a key that the table above does not name. `<where>` names the key, as in `database.user`. |

When a value has the wrong kind, there is one line for it, and nothing is
checked inside it.

Print the lines in this order:

1. `name`, `port`, and `debug`.
2. The database: `database` itself, then `database.host`,
   `database.port`, and the unknown keys of the database.
3. The users: `users` itself, then each user in the order of the list. For
   one user, the order is the user itself, its `name`, its `role`, and its
   unknown keys.
4. The unknown keys of the file.

Unknown keys of one object are printed in the order in which they stand in
the file.

If the file has no problem, print the one line `ok`, and exit with status 0.

If the file has a problem, print the lines to standard output, and exit with
status 1.

If the file cannot be read, or its text is not JSON, write a message to
standard error that contains the path, and exit with status 1. Do the same
with a usage message when the argument is missing. Print nothing to standard
output in these cases.

## Fixtures And Expected Output

The fixtures are the files under
[03-validate-config/config/](./03-validate-config/config/). Each run has the
grant `--read config/` and one argument. No object of a fixture has the same
key twice.

| Run | Argument | Exit status | Standard output |
|---|---|---|---|
| 1 | `config/good.json` | 0 | [expected-good.txt](./03-validate-config/expected-good.txt) |
| 2 | `config/minimal.json` | 0 | [expected-minimal.txt](./03-validate-config/expected-minimal.txt) |
| 3 | `config/bad.json` | 1 | [expected-bad.txt](./03-validate-config/expected-bad.txt) |
| 4 | `config/kinds.json` | 1 | [expected-kinds.txt](./03-validate-config/expected-kinds.txt) |
| 5 | `config/edges.json` | 1 | [expected-edges.txt](./03-validate-config/expected-edges.txt) |
| 6 | `config/empty.json` | 1 | [expected-empty.txt](./03-validate-config/expected-empty.txt) |
| 7 | `config/list.json` | 1 | [expected-list.txt](./03-validate-config/expected-list.txt) |
| 8 | `config/broken.json` | 1 | empty |
| 9 | `config/none.json`, which does not exist | 1 | empty |
| 10 | no argument | 1 | empty |

- In runs 1 and 2, standard error must be empty.
- In runs 8 and 9, standard error must contain the path that was given.
- `bad.json` has 13 problems. `kinds.json` has values of the wrong kind,
  with `80.5` and `null` among them. `edges.json` has a port of `0`, a port
  of `8e3`, a role that differs only in case, and a name with escapes in
  its string.
- Two runs rest on proposed defaults that are not settled. Run 5 needs
  `as_int` to give `None` for `8e3` (O-64). Run 8 needs `json.parse` to
  fail on a text that ends too early, which every option of O-62 does.

## Minimum Grants

`--read config/`

## Exercises

- Language: `match` on an `Option` inside an arm of another `match`, an
  `if` expression as the body of an arm, a list that is passed to a
  function and returned with more elements, `for` over a map, a range, `!`
  and `||`, and a `return` before the end of `main`.
- Standard library: `json.parse`, `Json.as_object`, `Json.as_list`,
  `Json.as_string`, `Json.as_int`, `Json.as_bool`, `ReadFiles.read`,
  `Map.get`, `List.push`, `List.len`, `Option.or_err`, `Result.context`,
  `Stdout.println`, and `error`.
- Reference solution:
  [03-validate-config/solution.muga](./03-validate-config/solution.muga).
