# Task 02: Convert CSV To JSON

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that converts a CSV file to a JSON
file.

The program receives two arguments: the path of the CSV file to read, and the
path of the JSON file to write. It is run like this:

```text
muga run solution.muga --read input/ --write output/ -- input/people.csv output/people.json
```

The directory `output/` already exists and is empty.

The CSV format:

- The file is UTF-8 text. Each line is one row, and there are no blank lines.
- Fields are separated by commas.
- A field may be wrapped in double quotes. Inside the quotes a comma is part
  of the field, and two double quotes (`""`) stand for one double quote. The
  wrapping quotes are not part of the field.
- A quoted field never contains a line break.
- The first row is the header. It names the columns.

The JSON output:

- A JSON array with one object for each row after the header, in the same
  order as the rows.
- Each object maps every column name to that row's field, as a JSON string.
  An empty field becomes `""`.

If the number of arguments is not two, or a row does not have the same number
of fields as the header, write a message to standard error and exit with
status 1. For a row with the wrong number of fields, the message contains
`line N`, where `N` is the row's line number in the file, counting from 1. Do
not write the output file in these cases.

## Fixtures And Expected Output

- Input: [02-csv-to-json/input/people.csv](./02-csv-to-json/input/people.csv).
- Expected content of `output/people.json`:
  [02-csv-to-json/expected.json](./02-csv-to-json/expected.json). The two are
  compared as JSON values, so whitespace and the order of keys inside an
  object do not matter. The exit status must be 0.
- Second run, with `input/bad.csv` in place of `input/people.csv`: the exit
  status must be 1, standard error must contain `line 3`, and
  `output/people.json` must not exist.

## Minimum Grants

`--read input/ --write output/`

## Exercises

- Language: a helper function, `while` with an index, `if` / `else if` /
  `else`, `&&`, list indexing, an empty list and an empty map filled in loops,
  ranges, `return` of an `Err`, interpolation of expressions, and `?` followed
  by a dot call.
- Standard library: `Args.list`, `ReadFiles.read`, `String.lines`,
  `String.chars`, `List.len`, `List.push`, `Map.set`, `json.encode`,
  `WriteFiles.write`, `error`.
- Reference solution:
  [02-csv-to-json/solution.muga](./02-csv-to-json/solution.muga).
