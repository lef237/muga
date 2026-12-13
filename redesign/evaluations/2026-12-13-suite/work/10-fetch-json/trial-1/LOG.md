# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then `./bin/muga run solution.muga --exec curl -- file://.../api/<name>.json`
for issues.json (ok), empty.json (`0 open, 0 closed`), bad.json (`error: issues[0].labels[1] is not a string`, exit 1),
nj.json (not JSON, exit 1, message has address), missing.json (curl failed, message has address, exit 1), and no argument (usage error, exit 1).

No compile errors and no unexpected run-time errors. The only errors printed were the intended failure cases above; each one was
exactly what the task asks for, so nothing needed to change. No fixes made (1 attempt).
Error messages: none needed guessing.

## Guide feedback
- Nothing blocking. The guide was sufficient.
- Minor: it was not stated whether a `Json` can be a function parameter/return type by name (`Json` appears only in `Map[String, Json]`); it worked.
- Minor: chained `.or_err(..)?.as_int()` on one line works but the guide never shows chaining of `?` through a Json method; I guessed it works.
- Collect-then-print to keep stdout empty on failure is natural, but the guide does not mention it; fine.
