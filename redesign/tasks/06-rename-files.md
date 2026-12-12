# Task 06: Rename Files That Match A Pattern

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that renames the files under a
directory whose names contain a pattern.

The program receives three arguments: the path of a directory, the text
`<from>` to look for, and the text `<to>` to put in its place. A fourth
argument, `--dry-run`, is optional. The program is run like this:

```text
muga run solution.muga --read photos/ --write photos/ -- photos IMG_ trip_ --dry-run
```

Look at every regular file under the directory, at any depth. The name of a
file is the part of its path after the last `/`. For every file whose name
contains `<from>`:

- The new name is the old name with every `<from>` replaced by `<to>`. Only
  the name changes. The directories of the path keep their names, also when
  they contain `<from>`.
- Rename the file, and print one line:

  ```text
  <old path> -> <new path>
  ```

- Both paths start with the directory argument as it was given, for example
  `photos/2024/IMG_003.jpg -> photos/2024/trip_003.jpg`.
- Print the lines in ascending order of the old path.

With `--dry-run`, print the same lines and rename nothing.

A file whose new name is equal to its old name is left alone and not
printed. This happens when `<from>` and `<to>` are equal.

In each of these cases, write a message to standard error, exit with status
1, rename nothing, and print nothing to standard output:

- The number of arguments is not three or four, or the fourth argument is
  not `--dry-run`.
- `<from>` or `<to>` is empty, or `<to>` contains `/`.
- A new path is the path of a file that exists under the directory before
  the run. This also holds when that file would itself be renamed.
- Two files would get the same new path.

## Fixtures And Expected Output

- Input directories:
  [06-rename-files/photos/](./06-rename-files/photos/) with eight files, and
  [06-rename-files/clash/](./06-rename-files/clash/) with two files. Every
  run starts from a fresh copy.
- First run, `photos IMG_ trip_ --dry-run`: standard output must match
  [06-rename-files/expected.txt](./06-rename-files/expected.txt) exactly,
  the exit status must be 0, and every file must still be at its old path.
- Second run, `photos IMG_ trip_`: the same standard output. Afterwards the
  regular files under `photos/` must be the ones in
  [06-rename-files/expected-files.txt](./06-rename-files/expected-files.txt),
  and each file must hold the content that it held under its old name.
- Third run, `photos IMG_ IMG_`: standard output must be empty, the exit
  status must be 0, and no file is renamed.
- Fourth run, `photos 001 002`: `photos/IMG_001.jpg` would get the path of
  `photos/IMG_002.jpg`, which exists. The exit status must be 1, standard
  output must be empty, and no file is renamed.
- Fifth run, `clash _ -` with the grants `--read clash/ --write clash/`:
  both files would become `clash/a-b-c.txt`. The exit status must be 1,
  standard output must be empty, and no file is renamed.
- Four more runs: `photos IMG_`, `photos IMG_ trip_ --force`,
  `photos IMG_ a/b`, and `photos IMG_` followed by an empty argument. For
  each, the exit status must be 1, standard output must be empty, and no
  file is renamed.

The checks do not cover a new path that is the path of a directory.

## Minimum Grants

`--read photos/ --write photos/`

## Exercises

- Language: `continue`, a function that returns `Result[List[Rename]]`, a
  map used as a set, `||` and `&&` on conditions that read the arguments, a
  record with two fields, and a capability narrowed with `only` before the
  loop that changes files.
- Standard library: `String.split`, `String.replace`, `String.contains`,
  `ReadFiles.walk`, `WriteFiles.only`, `WriteFiles.rename`, `Map.set`,
  `Map.get`, `Option.or`, `List.push`, `Stdout.println`.
- Reference solution:
  [06-rename-files/solution.muga](./06-rename-files/solution.muga).
