# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga`, then `./bin/muga run solution.muga --read config/ -- config/<f>.json`
for good, empty_users, bad, missing, list, notjson, nofile, and a run without argument.
Test inputs in `config/`: good.json, empty_users.json, bad.json (many problems), missing.json, list.json, notjson.json.

Compile errors: none (check printed nothing).
Run-time errors printed (all expected, by design, on stderr, exit 1):
```
error: config/bad.json has 13 problems
error: `config/notjson.json` is not JSON
  caused by: line 1, column 14: a `,` is followed by another key, and not by `}`
  kind: InvalidData
error: cannot read `config/nofile.json`: it does not exist
  kind: NotFound
error: usage: solution <config.json>
```
These were my own errors/expected messages; no guessing needed. Output order and lines matched the task.
No fixes were needed. Total attempts: 1.

## Guide feedback
- Nothing blocking. The Reading JSON section and the match-in-match pattern covered the task.
- Small unclear points: a `match` arm whose value is an `if/else` expression without braces around the arm
  (`Some(t) => if c { .. } else { .. },`) is not shown in the guide; I guessed it works (it did).
- Lists have no concatenation, so threading a `problems` list through functions was my own design; a note would help.
- I assumed `role: ""` gives "must be admin, editor, or viewer" (task says "must not be empty" only for names); guessed from the task table.
- The extra `caused by` / `kind:` lines in error output are not described in the guide (harmless).
