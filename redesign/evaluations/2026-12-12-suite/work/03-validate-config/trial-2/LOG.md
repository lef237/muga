# Log

## Attempt 1 (attempt-1.muga = solution.muga)

Commands: `./bin/muga check solution.muga`, then `./bin/muga run solution.muga --read config/ -- config/<f>.json`
for good, good2, empty, arr, bad1, bad2, bad3, notjson, nofile, and with no argument.

Compile errors: none (check printed nothing).
Run-time errors: none unexpected. The intended failures (exit 1) printed, verbatim for the non-JSON case:

```
error: config/notjson.json is not JSON
  caused by: line 1, column 1: expected a value, found `not`; the words of JSON are `true`, `false`, and `null`
  kind: InvalidData
```

Message told me what to do: n/a (intended output; it contains the path, as required).
All outputs matched the task (order, wording, exit statuses, empty stdout for read/parse errors). No fixes needed.

## Guide feedback

- Nothing was missing or misleading for this task. The "Reading JSON" section and the match-on-`fields.get` advice were enough.
- Small guesses: (1) whether `if/else` can be a match arm expression without braces (it worked); (2) whether returning `Err` after printing the problem lines is acceptable for exit 1 (the guide says so in "Exit Statuses", but the extra stderr line "error: ... has N problems" is unavoidable); (3) `let mut result = lines` as a copy works since values never change, not stated explicitly.
- The guide does not say whether `match` arms can assign to a `let mut` from an expression like `result = match ... {}`; it worked.
