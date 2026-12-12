# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then `./bin/muga run solution.muga --read input/ -- input N` for N = 3, 100, 0, -2, x, and with 1 and 3 arguments, and a directory outside the grant.
No compile error and no run-time error from the program itself. Error outputs seen (all expected, exit 1, stdout empty):
```
error: usage: largest <directory> <count>
error: the count must be 1 or more
error: the count is not a whole number: `x`
error: cannot list `nodir`: no `--read` grant covers it; `--read nodir` would allow it
  kind: PermissionDenied
```
(Last one is my own test of a missing grant; the message told me what to do.)
Output was correct: sizes descending, ties by path, non-UTF-8 file (input/data.bin) listed with size 3, empty file and depth-3 file handled.
No fixes needed. Only one attempt.

## Guide feedback
Nothing missing for this task. The guide's `files.size`, `files.walk`, `sort_by` and the "return Err from main" advice covered everything. Small notes: it is not stated whether `walk` includes symlinks to files or dotfiles (I did not test); whether `sort_by` is stable is stated. No guesses were needed.
