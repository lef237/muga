# Task 07: Search For A Text

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that prints the lines that contain a
text.

The first argument is the text to look for, and it is not empty. The other
arguments are the paths of the files to search. Without a path, the program
searches its standard input. It is run in these two ways:

```text
muga run solution.muga --read notes/ -- TODO notes/a.txt notes/b.txt
muga run solution.muga --read notes/ -- TODO < notes/a.txt
```

A line matches when it contains the text exactly as it was given. Upper and
lower case are different, and no character of the text has a special
meaning.

- With paths, search the files in the order of the arguments, and print one
  line for each line that matches:

  ```text
  <path>:<N>:<line>
  ```

- Without a path, print one line for each line of standard input that
  matches:

  ```text
  <N>:<line>
  ```

- `<N>` is the number of the line in its file or in standard input, counting
  from 1. `<line>` is the whole line, without its line break. `<path>` is
  the argument as it was given.
- A line is printed once, also when it contains the text more than once.
- When no line matches, the program prints nothing, and the exit status is
  still 0.

A file may be impossible to read: it does not exist, or it is not UTF-8
text. For such a file, write one line to standard error that starts with the
path and `: `, as in `notes/missing.txt: ` followed by what went wrong, and
go on with the next file. The lines that match in the other files are
printed as usual. After the last file, exit with status 1.

If there is no argument, or standard input cannot be read as text, write a
message to standard error and exit with status 1. Print nothing to standard
output in these cases.

## Fixtures And Expected Output

- Input directory: [07-search-text/notes/](./07-search-text/notes/), with
  three text files and `data.bin`, which is not valid UTF-8.
- First run, `TODO notes/a.txt notes/b.txt`: the exit status must be 0,
  standard error must be empty, and standard output must be equal to
  [07-search-text/expected.txt](./07-search-text/expected.txt).
- Second run, `TODO` alone, with `notes/a.txt` as standard input: the exit
  status must be 0, and standard output must be equal to
  [07-search-text/expected-stdin.txt](./07-search-text/expected-stdin.txt).
- Third run, `a.c notes/b.txt`: standard output must be equal to
  [07-search-text/expected-dot.txt](./07-search-text/expected-dot.txt). The
  line with `abc` does not match.
- Fourth run, `zebra notes/a.txt notes/sub/c.txt`, and fifth run, `TODO`
  alone with an empty standard input: the exit status must be 0, and
  standard output and standard error must be empty.
- Sixth run, `TODO notes/a.txt notes/missing.txt notes/data.bin notes/b.txt`:
  the exit status must be 1. Standard output must be equal to
  `expected.txt` again. Standard error must have a line that starts with
  `notes/missing.txt: ` and a line that starts with `notes/data.bin: `.
- Seventh run, without an argument, and eighth run, `TODO` alone with
  `notes/data.bin` as standard input: the exit status must be 1, standard
  output must be empty, and standard error must not be empty.

## Minimum Grants

`--read notes/`

Every run has this grant, also the runs that read standard input: a program
whose `main` takes a `ReadFiles` does not start without a `--read` grant
(D-35). Standard input and standard error need no grant.

## Exercises

- Language: `match` on a `Result` with a block as the body of an arm, a
  function that returns `Unit`, a `for` loop over a range that starts at 1,
  and a `return` in the middle of `main`.
- Standard library: `Stdin.read`, `Stderr.println`, `Error.message`,
  `ReadFiles.read`, `String.lines`, `String.contains`, `List.len`,
  `Stdout.println`.
- Reference solution:
  [07-search-text/solution.muga](./07-search-text/solution.muga).
