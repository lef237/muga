# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, no error), then `./bin/muga run solution.muga --read config/ -- config/<file>` for good.json, good2.json, bad.json, bad2.json, arr.json, empty.json, notjson.txt, nofile.json, and with no argument.
Compile errors: none. Run-time errors: none unexpected. The intended failures printed (verbatim, for the not-JSON case):

```
error: `config/notjson.txt` is not JSON
  caused by: line 1, column 1: expected a value, found `not`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```
(One line: the message contains the path and goes to stderr, exit 1. It told me what happened; no guess needed.)
All outputs and exit statuses matched the task; no fixes were needed.

## Guide feedback
- Nothing was missing for this task. The Reading JSON example and the list of what strings/lists lack were enough.
- Minor: the guide does not say how to concatenate lists (no operation), so I wrote an `append` helper. The "no join/concat" list does not mention it explicitly for lists.
- Minor guesses: that `[]` in a match arm / if branch takes its type from the function return type (it worked); that `where` is not a reserved word (it worked); that a nested `match` as an arm body without braces is fine (the guide shows it).
- Unspecified: the extra `error: N problems` line on stderr when problems are found; I assumed it is allowed.
