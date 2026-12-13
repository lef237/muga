# Log

## Attempt 1
Commands: copied solution.muga to attempt-1.muga; `./bin/muga check solution.muga`; `./bin/muga run solution.muga --exec curl -- file://.../api/<f>.json` for issues, empty, bad (label 2 is a number), notjson, missing; and a run with no argument.

Compile errors: none (check printed nothing).
Run-time errors printed (all expected, as designed):
```
error: issues[0].labels[1] is not a string
```
```
error: what file:///.../api/notjson.json gave is not JSON
  caused by: line 1, column 1: expected a value, found `nope`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```
```
error: cannot fetch file:///.../api/missing.json
  caused by: `curl` exited with status 37: curl: (37) Couldn't open file ...
```
```
error: usage: solution <address>
```
Each of these is my own intended failure message; no guessing needed. Normal output and the empty list were correct. No fixes were needed (0 fixes).

## Guide feedback
Nothing missing for this task. The JSON-from-command example, the `"--"` advice and the "build lines first" advice covered the task directly. Minor: the guide does not say whether `field(...)?.as_int()` (a `?` in the middle of a method chain) is fine; it worked, but I assumed it from the `files.read(path)?.lines()` example. Also, a `let mut` declared inside a loop body (`names`) being allowed was an assumption that held.
