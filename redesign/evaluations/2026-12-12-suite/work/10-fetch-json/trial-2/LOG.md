# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga`; `./bin/muga run solution.muga --exec curl -- file://<abs>/api/{issues,empty,bad,notjson,missing}.json`; run with no argument.

Compile errors: none (check printed nothing).
Run-time errors (all expected, from my failure test inputs):
```
error: issues[1].number is not a whole number
```
```
error: file:///private/tmp/claude-501/s/983997818204/scratchpad/trials/t10-2/api/notjson.json is not JSON
  caused by: line 1, column 1: expected a value, found `nope`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```
```
error: cannot fetch file:///private/tmp/claude-501/s/983997818204/scratchpad/trials/t10-2/api/missing.json
  caused by: `curl` exited with status 37: curl: (37) Couldn't open file /private/tmp/claude-501/s/983997818204/scratchpad/trials/t10-2/api/missing.json
```
```
error: usage: solution <address>
```
These are my own messages / expected failures; no change needed. Message guidance: n/a (no unexpected errors).
Outputs for good inputs matched the task; failures exit 1 with empty stdout. No fixes were needed.

## Guide feedback
- Nothing was missing. The "JSON From A Command" example and the `--` advice for curl were directly usable.
- Small guesses: that a function may return `Result[Json]` / take `Map[String, Json]` (the guide shows only the Map parameter; it worked). That `get_field(...)?.as_int()` chaining works (it did).
- Unclear: whether a `let mut` that is reassigned only inside `if` branches counts as reassigned (it does).
