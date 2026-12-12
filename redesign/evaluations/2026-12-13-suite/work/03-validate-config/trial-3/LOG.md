# Log

## Attempt 1 (final)
Commands: `cp solution.muga attempt-1.muga`; `./bin/muga check solution.muga`;
`./bin/muga run solution.muga --read config/ -- config/<file>.json` for good.json, good2.json,
bad.json, bad2.json, bad3.json, empty.json, arr.json, notjson.json, a missing file, and no argument.

Compile errors: none (check printed nothing).
Run-time errors: none unexpected. Expected failures printed, e.g. for notjson.json:
```
error: `config/notjson.json` is not JSON
  caused by: line 2, column 1: expected a key, which is a string, and the text ends here
  kind: InvalidData
```
(no error needed fixing; the message names the path, as the task wants.)
Problem files print the lines on stdout, exit 1; the runtime additionally writes
`error: config/bad.json: 13 problems` to stderr (I return Err to get exit status 1).
All outputs matched the task by my reading. No fixes were needed (0 fixes).

## Guide feedback
- Nothing was missing for this task. The Reading JSON section and the "program cannot choose its
  exit status" section told me exactly how to do it (print, then return Err).
- Small guesses: whether `match` arms may be nested `if/else` expressions and whether a `match`
  as a statement with block arms that assign is allowed (it was). Whether `for entry in map` works
  on a map returned by `as_object()` (the guide says yes; it did).
- Minor: the guide does not say outright that a list `[]` passed as `List[String]` argument infers
  its type; it worked.
- Not stated: whether a `Json` parameter in a user function is allowed (it was).
