# Task 01: Count Lines And Words

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that counts the lines and words of
every file under a directory.

The program receives one argument: the path of a directory. It is run like
this:

```text
muga run solution.muga --read input/ -- input
```

For every regular file under the directory, at any depth, print one line:

```text
<lines> <words> <path>
```

- `<path>` starts with the directory argument as it was given, for example
  `input/sub/b.txt`.
- Print the files in ascending order of `<path>`.
- A line is a piece of the text between line breaks. A line break at the very
  end of the file does not start another line. An empty file has 0 lines. The
  texts `a\nb` and `a\nb\n` both have 2 lines.
- A word is a run of characters that are not whitespace.
- Every file is UTF-8 text.

After the files, print one more line with the sums:

```text
<total lines> <total words> total
```

If the argument is missing, write a message to standard error and exit with
status 1.

## Fixtures And Expected Output

- Input: [01-count-lines-words/input/](./01-count-lines-words/input/). The
  file `sub/b.txt` does not end with a line break, and `empty.txt` is empty.
- Expected standard output:
  [01-count-lines-words/expected.txt](./01-count-lines-words/expected.txt).
  The output must match exactly.
- Second run, with no argument (`muga run solution.muga --read input/`): the
  exit status must be 1, standard output must be empty, and standard error
  must not be empty.

## Minimum Grants

`--read input/`

## Exercises

- Language: `let` and `let mut`, `for` over a list, interpolation, `?`, and a
  `main` that takes three capabilities.
- Standard library: `Args.list`, `List.get`, `Option.or_err`,
  `ReadFiles.walk`, `ReadFiles.read`, `String.lines`, `String.words`,
  `List.len`, `Stdout.println`.
- Reference solution:
  [01-count-lines-words/solution.muga](./01-count-lines-words/solution.muga).
