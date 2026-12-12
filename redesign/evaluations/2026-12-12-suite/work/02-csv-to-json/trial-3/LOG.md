# Log

## Attempt 1
Commands: wrote solution.muga, copied to attempt-1.muga, then
`./bin/muga check solution.muga` (no output), and `muga run` on
input/a.csv (quotes, comma in field, doubled quotes, empty field),
input/bad.csv (short row), input/hdr.csv (header only), and a run with one argument.

Compile errors: none. Run-time errors printed by muga (all intended):
```
error: line 3: expected 2 fields but found 1
```
```
error: usage: solution <input.csv> <output.json>
```
Results: exit 1 for both, no output file written for bad.csv or wrong arg count; valid files gave correct JSON.
Both messages were my own Err messages, so nothing to guess. No fixes needed (0 fixes).

## Guide feedback
- Nothing blocking. The guide was sufficient.
- Minor: it does not say whether a `\r` before the line break is stripped by `lines()`; I assumed CRLF is out of scope.
- Minor: the output is `json.encode` of a list of maps, which wasn't shown in an example (the example encodes a list of strings); I inferred it works from the library table.
- Minor: whether `fn main` may use `let mut row = {}` with the type inferred from `.set(String, String)` was not explicit; it worked.
- The "every let mut must be reassigned" rule and ordering of `else if` chains with `quoted` were clear.
