# Task 04: List The N Largest Files

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that lists the largest files under a
directory.

The program receives two arguments: the path of a directory, and a count `N`.
It is run like this:

```text
muga run solution.muga --read input/ -- input 3
```

Find every regular file under the directory, at any depth. Print one line for
each of the `N` largest files:

```text
<size in bytes> <path>
```

- `<path>` starts with the directory argument as it was given, for example
  `input/sub/a.log`.
- Print the largest file first.
- When two files have the same size, print them in ascending order of path.
- When the directory has fewer than `N` files, print all of them.
- The files are not all text: some hold bytes that are not valid UTF-8.

If the number of arguments is not two, or `N` is not a whole number that is 1
or more, write a message to standard error and exit with status 1. Print
nothing to standard output in these cases.

## Fixtures And Expected Output

- Input directory: [04-largest-files/input/](./04-largest-files/input/). It
  holds six files. Two of them have the same size, one is empty, two hold
  bytes that are not valid UTF-8, and one holds text with characters of more
  than one byte.
- Expected standard output for `input 3`:
  [04-largest-files/expected.txt](./04-largest-files/expected.txt). The
  output must match exactly, and the exit status must be 0. The two files of
  the same size meet at the third place, so only the first of them is
  printed.
- Second run, with `input 10`: the expected standard output is
  [04-largest-files/expected-all.txt](./04-largest-files/expected-all.txt),
  with all six files.
- Three more runs, with `input 0`, with `input three`, and with `input`
  alone: the exit status must be 1, standard output must be empty, and
  standard error must not be empty.

## Minimum Grants

`--read input/`

## Exercises

- Language: a record, `break`, an anonymous function that compares on two
  keys, `?` on an `Option` that `or_err` turned into a `Result`, and a `for`
  loop over a range.
- Standard library: `String.to_int`, `Option.or_err`, `ReadFiles.walk`,
  `ReadFiles.size`, `List.push`, `List.sort_by`, `Stdout.println`.
- Reference solution:
  [04-largest-files/solution.muga](./04-largest-files/solution.muga).
