# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output (no compile error).
- `./bin/muga run solution.muga --read config/ -- config/<file>.json` for good, good2, bad, bad2, empty, list (`[1]`), text (not JSON), missing file; and a run with no argument.

Compile errors: none. Run-time errors: none unexpected. Expected failures (not bugs) printed by the runtime for the unreadable/not-JSON/usage cases, e.g.:
```
error: `config/text.json` is not JSON
  caused by: line 1, column 1: expected a value, found `not`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```
```
error: cannot read `config/missing.json`: it does not exist
  kind: NotFound
```
```
error: usage: solution <config-file>
```
All outputs and exit statuses matched the task (ok/0, problem lines/1, stderr message/1 with empty stdout). No fixes needed; 1 attempt total.
Error-message clarity: no errors from muga needed fixing, so nothing to rate.

Note: when problems exist, main prints them and then returns Err, so stderr also gets "error: N problems in <path>" (the guide says a program cannot choose its exit status, so this is the only way to exit 1).

## Guide feedback
- Nothing was missing for this task. The JSON section and the match-inside-match hint were directly usable.
- Small guesses: (1) whether `if ... { [] } else { ... }` as a match arm infers the empty list type from the return type - it did. (2) Whether `let mut r = a` (copying a parameter) is fine - it was. (3) The guide has no list concatenation; I wrote an `append` helper. A one-line mention would help.
- Exit status 1 with stdout output requires printing then returning Err, which also writes to stderr; the guide implies this but could say it explicitly for "print results and exit 1" tasks.
