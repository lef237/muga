# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output (no compile error)
- `./bin/muga run solution.muga --read input/ --write output/ -- input/a.csv output/a.json` -> exit 0, correct JSON (quotes, commas in fields, `""`, empty fields)
- run with `input/bad.csv` (row with too few fields) -> `error: line 3: expected 2 fields but found 1`, exit 1, no output file written
- run with one argument -> `error: usage: solution <input.csv> <output.json>`, exit 1

No compile or run-time errors were printed by muga, so nothing to fix. No fixes used.

## Guide feedback
- Nothing was missing or misleading for this task. The `Err` from `main` -> stderr + exit 1 rule, `chars()`, `Map.set` + `json.encode` were all clear.
- Small guesses: whether `continue` is allowed inside a nested `if` in a `while` (it was); whether a duplicate header name is handled (map `set` overwrites; the task does not say).
- Not stated: whether `json.encode` escapes control characters/non-ASCII; I did not test this.
