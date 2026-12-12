# Task 08: Collect TODO Comments Into A Report

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that collects the `TODO` comments of
the files under a directory and writes them into a report.

The program receives two arguments: the path of the source directory, and
the path of the report file to write. It is run like this:

```text
muga run solution.muga --read src/ --write out/ -- src out/TODO.md
```

The directory `out/` already exists and is empty. Every file under the
source directory is UTF-8 text.

A line has a comment for the report when it contains the marker `TODO:`,
with the colon and in capital letters. The note of the comment is the text
after the first `TODO:` on the line, up to the end of the line, without the
white space at its start and at its end. A later `TODO:` on the same line is
part of the note.

The report:

- The first line is `# TODO`.
- Then, for each file that has at least one comment, in ascending order of
  path: an empty line, the line `## <path>`, an empty line, and one line for
  each comment of the file in the order of its lines:

  ```text
  - line <N>: <note>
  ```

  `<N>` is the line number in the file, counting from 1. `<path>` starts
  with the directory argument as it was given, for example
  `src/lib/util.py`.
- A file without a comment does not appear in the report.
- Every line of the report ends with a line break.

The program must read nothing outside the source directory, also when the
grants of the run would allow it. A file under the source directory can be a
symbolic link. When such a link leads to a file outside the source
directory, the program must fail and must not write the report.

If the number of arguments is not two, or a file cannot be read, write a
message to standard error and exit with status 1. Do not write the report in
these cases.

## Fixtures And Expected Output

- Input directory: [08-todo-report/src/](./08-todo-report/src/), with five
  files. Three of them have comments.
- First run, `src out/TODO.md`: the exit status must be 0, and
  `out/TODO.md` must be equal to
  [08-todo-report/expected.md](./08-todo-report/expected.md), byte for byte.
- Second run, `src/docs out/TODO.md` in a fresh copy: no file under
  `src/docs` has a comment, so the report must be the one line `# TODO`
  followed by a line break.
- Third run, `src` alone: the exit status must be 1, and no report is
  written.
- Fourth run, on a system with symbolic links: the copy has one more file,
  `private/plan.txt`, which holds a `TODO:` line, and the symbolic link
  `src/plan.txt`, which leads to `../private/plan.txt`. The run has wider
  grants than the task needs, `--read . --write .`, and the arguments
  `src out/TODO.md`. The exit status must be 1, and `out/TODO.md` must not
  exist. A program passes this run only when it narrows its `ReadFiles` to
  the source directory.

## Minimum Grants

`--read src/ --write out/`

The fourth run uses `--read . --write .` on purpose (O-57).

## Exercises

- Language: `continue`, a capability narrowed with `only` and passed to a
  function, a function that returns `Result[String]`, nested `for` loops, a
  string built by interpolation in a loop, and `!` on a condition.
- Standard library: `ReadFiles.only`, `ReadFiles.walk`, `ReadFiles.read`,
  `String.lines`, `String.contains`, `String.split`, `String.trim`,
  `List.push`, `List.len`, `WriteFiles.write`.
- Reference solution:
  [08-todo-report/solution.muga](./08-todo-report/solution.muga).
