# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then `muga run` with `--exec curl` on file:// addresses of api/issues.json, bad.json, empty.json, notjson.json, missing.json, and with no argument.
Compile errors: none. Run-time errors printed (all expected failures):
```
error: issues[0].labels[1] is not a string
```
```
error: file:///.../api/notjson.json is not JSON
  caused by: line 1, column 1: expected a value, found `nope`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```
```
error: cannot fetch file:///.../api/missing.json
  caused by: `curl` exited with status 37: curl: (37) Couldn't open file ...
```
```
error: usage: issues <address>
```
Changes: none needed. The messages were the intended ones; no guessing. Normal, empty and failing outputs all matched the task (exit 0 / 1, no stdout on failure).
Known nit: a missing top-level `issues` key reports `.issues is missing` (I passed an empty path prefix); the task does not specify that message.

## Guide feedback
- Nothing was missing. The "JSON From A Command" example and the `--` advice for addresses matched this task nearly exactly.
- Small unclear point: whether `if` as an expression may be assigned to a `let mut` variable inside a loop (`names = if ... {}`); the guide says yes and it worked.
- The guide does not say whether a `let mut` that is only reassigned in a loop counts as "reassigned"; it worked.
