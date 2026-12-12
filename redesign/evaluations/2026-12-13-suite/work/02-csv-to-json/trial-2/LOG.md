# LOG

## Attempt 1
Commands: copied solution.muga to attempt-1.muga; `./bin/muga check solution.muga` (no output);
ran `./bin/muga run solution.muga --read input/ --write output/ -- <csv> <json>` on input/people.csv
(quoted commas, doubled quotes, empty fields), input/bad.csv (short row), input/hdr.csv (header only),
and with one argument.

Errors from muga: none (no compile error, no run-time error besides the intended exit-1 messages:
`error: line 3: expected 2 fields but found 1` and `error: usage: solution <input.csv> <output.json>`).
Outputs were correct; no output file written in the failing cases. No fixes needed (1 attempt).

## Guide feedback
- Nothing blocking. The guide's statement that "write a message to stderr and exit 1" means returning Err from main was
  exactly what I needed.
- Small guesses: that "\"" works inside a string and inside "${...}" concatenation (it did; the escape list says so);
  that `let mut obj = {}` gets Map[String,String] from the later `.set` (guide says so); that json.encode of a
  List of Maps escapes quotes properly (it did).
- Unspecified by the task, my choice: a completely empty CSV file writes `[]`; a header-only file writes `[]`.
