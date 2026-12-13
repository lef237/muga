# Log

## Attempt 1
Commands: `./bin/muga check solution.muga`, then `./bin/muga run solution.muga --read input/ --write output/ -- <csv> <json>` on input/a.csv (quotes, commas, `""`, empty fields), input/bad.csv (short row), input/hdr.csv (header only), and a run with one argument.

Compile errors: none. Run-time errors (all intended):
```
error: line 3: expected 2 fields but found 1
```
```
error: usage: solution <input.csv> <output.json>
```
These are my own `Err` messages, not muga errors; nothing to fix. The output was correct, including no output file written for the failing runs. No fixes were needed (1 attempt).

## Guide feedback
- Nothing blocking. The guide was sufficient.
- Small points: a `let mut row = {}` that is set inside a nested loop and pushed to a list inferred its type fine, but the guide only hints at this. `"${cur}\""` (escaped quote right after an interpolation) works but is not shown in the guide. Duplicate header names collapse in the Map (my choice, task does not say). Wasn't sure whether `1..lines.len()` is empty when len is 0 or 1 (it worked: header-only gave `[]`).
