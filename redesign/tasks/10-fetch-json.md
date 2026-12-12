# Task 10: Fetch JSON With `curl`

Status: the statement, the fixtures, and the expected outputs are written.
The reference solution is a sketch,
[10-fetch-json/sketch.muga](./10-fetch-json/sketch.muga). It runs, and it
gives the expected outputs. It is not `solution.muga` yet, and no test runs
the task: the maintainer first decides whether the task gets a module
(O-65). The two ways are compared in
[10-fetch-json/modules.md](./10-fetch-json/modules.md).

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that fetches a list of issues with
`curl` and prints one line for each issue.

The program takes the address of the list as its one argument. It is run
like this:

```text
muga run solution.muga --exec curl -- https://example.test/issues.json
```

Fetch the address by running `curl` with these arguments, in this order:

```text
curl --silent --show-error --fail -- <address>
```

- `curl` writes what it fetched to its standard output.
- `curl` exits with a status other than 0 when it cannot fetch the address.
- The `--` keeps `curl` from reading the address as one of its options.

What `curl` fetches is a JSON text. Its value is an object, and the key
`issues` of that object holds a list. Each element of the list is an object
with these keys:

| Key | Value |
|---|---|
| `number` | a whole number |
| `title` | a string |
| `state` | the string `open` or the string `closed` |
| `author` | an object whose key `login` holds a string |
| `labels` | a list of strings, which may be empty |

- A whole number is a number that is written with digits only, with an
  optional `-` in front.
- Every object may have more keys than these. Ignore them.

Print one line for each issue, in the order of the list:

```text
#<number> <state> <login>: <title>
```

When the issue has labels, add them at the end of the line. They stand
between `[` and `]`, in the order of the list, with a comma and a space
between two labels:

```text
#12 open ann: Crash on empty input [bug, cli]
#15 closed bo: Add a quiet flag
```

After the issues, print one line with the number of open issues and the
number of closed issues:

```text
1 open, 1 closed
```

Then exit with status 0. A list without issues prints `0 open, 0 closed`.

The program fails in these cases:

- `curl` fails.
- What `curl` fetched is not JSON.
- A value is not as the table says: it is missing, or it is of another
  kind, or a `state` is neither `open` nor `closed`.
- The argument is missing.

When it fails, write a message to standard error, and exit with status 1.
Print nothing to standard output: a list in which one issue is wrong prints
no line at all.

- When a value is not as the table says, the message names its place. The
  issues are counted from 0, and so are the labels: `issues[1].number`,
  `issues[0].author.login`, `issues[0].labels[1]`.
- When `curl` fails, the message contains the address.

## Fixtures And Expected Output

The fixtures are the files under
[10-fetch-json/api/](./10-fetch-json/api/). No run uses the network: the
address of each run is `file://` followed by the absolute path of a
fixture, and `curl` reads the file. Each run has the grant `--exec curl` and
one argument.

| Run | Fixture | Exit status | Standard output | Standard error |
|---|---|---|---|---|
| 1 | `issues.json` | 0 | [expected.txt](./10-fetch-json/expected.txt) | empty |
| 2 | `empty.json` | 0 | [expected-empty.txt](./10-fetch-json/expected-empty.txt) | empty |
| 3 | `wrong-number.json` | 1 | empty | contains `issues[1].number` |
| 4 | `wrong-label.json` | 1 | empty | contains `issues[0].labels[1]` |
| 5 | `no-author.json` | 1 | empty | contains `issues[2].author` |
| 6 | `no-title.json` | 1 | empty | contains `issues[0].title` |
| 7 | `wrong-state.json` | 1 | empty | contains `issues[1].state` |
| 8 | `list.json` | 1 | empty | not empty |
| 9 | `page.html` | 1 | empty | not empty |
| 10 | `none.json`, which does not exist | 1 | empty | contains the address |
| 11 | no argument | 1 | empty | not empty |

- `issues.json` has four issues. Its objects have keys that the statement
  does not name, with `null`, a number with a fraction, and a nested object
  among their values. One title has escapes in its string, and one has a
  comma and brackets.
- In runs 3, 5, and 7 the first issue is as the table says. So a program
  that prints each line as soon as it has read the issue fails the run.
- In `no-author.json` the author is `null`. In `list.json` the value of the
  text is a list. `page.html` is a page of a server that is down.
- The expected outputs come from a Python program that was written from the
  statement. It reads the fixtures itself and does not run `curl`.

Two points are for whoever writes the checks:

- The checks copy `api/` into a scratch directory and build the address
  from its path. The path goes into the address as it is, so it must not
  hold a space or another character that a URL writes with `%`.
- The checks cannot see the arguments that the program gave `curl`. A
  program that leaves out `--` passes them. A person who reviews the
  program sees it in one line.

## Minimum Grants

`--exec curl`

The program holds no `ReadFiles`, and it still reads the fixtures: `curl`
reads them for it. This is what D-26 says about `--exec`. The program that
the grant names is trusted in full, and it reaches every file and every
host that `curl` reaches.

## Exercises

This list is final when the reference solution is. The sketch uses these:

- Language: a record that the program fills from JSON, `?` after `or_err`
  in the middle of an expression, a function that returns a `Result` of a
  list of records, a `return` with an `Err`, `&&` and `!=` on strings, and
  a list literal as an argument.
- Standard library: `Command.run`, `json.parse`, `Json.as_object`,
  `Json.as_list`, `Json.as_string`, `Json.as_int`, `Map.get`,
  `Option.or_err`, `Result.context`, `List.push`, `List.len`,
  `Stdout.println`, and `error`.
- It adds no operation to the standard library.
