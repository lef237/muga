# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` (no output)
- `./bin/muga run solution.muga --read input/ --write output/ -- input/a.csv output/a.json` (quoted commas, `""`, empty fields): correct JSON, exit 0
- same with `input/bad.csv` (row with 3 fields, header 2): `error: line 2: expected 2 fields but found 3`, exit 1, no file written
- same with `input/h.csv` (header only): `[]`, exit 0
- with one argument: `error: usage: solution <input.csv> <output.json>`, exit 1

Compile errors: none. Run-time errors: only the intended ones above. No fixes needed.
Whether messages told me what to do: no unexpected errors, so n/a.

## Guide feedback
- Nothing was missing for this task. Everything I needed (chars(), while, map set, json.encode of Map, `?` on write) was in the guide.
- Small guesses: whether `let mut obj = {}` infers `Map[String, String]` (it did); whether `else { if ... }` vs `else if` nesting was fine (it was).
- Not covered: behaviour with `\r\n` line endings, and whether `lines()` strips `\r` (I did not test).
