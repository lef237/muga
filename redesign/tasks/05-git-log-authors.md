# Task 05: Summarize The Git Log By Author

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that prints how many commits each
author has made in a Git repository.

The program takes no arguments. It is run with the repository's root as the
working directory, like this:

```text
muga run solution.muga --exec git
```

Count the commits reachable from `HEAD` by author name. Print one line for
each author:

```text
<commits> <author name>
```

- Print the author with the most commits first.
- When two authors have the same number of commits, print them in ascending
  order of author name.

If `git` fails, write a message to standard error and exit with status 1.

## Fixtures And Expected Output

- [05-git-log-authors/setup.sh](./05-git-log-authors/setup.sh) creates the
  fixture repository in the directory given as its argument. The repository
  has seven commits by three authors.
- Expected standard output:
  [05-git-log-authors/expected.txt](./05-git-log-authors/expected.txt). The
  output must match exactly.
- Second run, in an empty directory that is not a Git repository: the exit
  status must be 1, and standard error must not be empty. The directory must
  lie outside every repository, because `git` also searches the parent
  directories.

## Minimum Grants

`--exec git`

## Exercises

- Language: a record, an empty map and an empty list filled in loops, `for`
  over a map, an anonymous function with two parameters, `||` and `&&`,
  string comparison, a list literal, and `?` after `.context(...)`.
- Standard library: `Command.run`, `Result.context`, `String.lines`,
  `Map.get`, `Map.set`, `Option.or`, `List.push`, `List.sort_by`,
  `Stdout.println`.
- Reference solution:
  [05-git-log-authors/solution.muga](./05-git-log-authors/solution.muga).
