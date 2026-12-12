# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then `./bin/muga run solution.muga --exec curl -- file://<abs>/api/{issues,bad,nofile}.json`, and a run without argument.

No compile error. Run results: valid list printed the 2 issue lines and `1 open, 1 closed` (exit 0); `bad.json` (number 1.5) gave
```
error: issues[0].number is not a whole number
```
(exit 1); missing file gave
```
error: cannot fetch file:///private/.../api/nofile.json
  caused by: `curl` exited with status 37: curl: (37) Couldn't open file ...
```
(exit 1); missing argument gave `error: usage: issues <address>` (exit 1).
No errors needed a fix, so no changes. Messages were clear; nothing to guess.
Not tested: non-JSON body, empty list (by reading, they follow the same paths).

## Guide feedback
- The guide was sufficient. The "JSON From A Command" example, with lines built before printing and `"--"` before the address, matched this task nearly exactly.
- Small guess: whether `names = if ... { } else { }` on a `let mut` is allowed (it was). Whether `field(...)?.as_int()` chaining after `?` works was also a guess (it did).
- Unclear: a `let mut` variable like `names` must be reassigned somewhere; fine here, but the rule is easy to trip on.
