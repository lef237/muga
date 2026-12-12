# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga run solution.muga --read config/ -- config/<f>.json` for
good, empty_users, bad, types, missing, arr, broken, nonexist, and with no argument.
I made config/ with those files. I did not run `muga check` separately; `run` compiled it.

Compile errors: none. Run-time errors: none unexpected. All outputs matched the task
(order, `ok`, exit 0/1, nothing on stdout for unreadable/non-JSON/usage).
Error messages printed on purpose (stderr, exit 1):
```
error: config/broken.json is not JSON
  caused by: line 2, column 1: expected a value, and the text ends here
  kind: InvalidData
```
```
error: cannot read `config/nonexist.json`: it does not exist
  kind: NotFound
```
```
error: usage: solution <file>
```
These are intended results, not mistakes. No fixes were needed (0 fixes).

## Guide feedback
- Nothing missing for this task. The JSON section plus the "Going On"/exit status sections were enough.
- Small guesses: (1) whether `[]` as an `if` arm inside a `match` arm takes its type from the return type; it worked. (2) A problem exit needs `Err` from main, so stderr gets an extra "error: ..." line; the task allows it, but the guide could say stdout lines stay when printed before the Err (they do). (3) Whether `Some(_) => []` and `None => if ... {} else {}` as match arm values were fine; they were.
- No `contains` for lists was handled by a loop as the guide says.
