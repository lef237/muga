# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs with `--read input/` and args
"input 3", "input 100", "input 0", "input x", "input", "input 1 2", "input -2", "nodir 2", "input/ 2".
Input: files at depth 1-3, empty file, non-UTF-8 `data.bin`, an empty directory, equal sizes.

Compile errors: none. Run-time errors (all intended, exit 1):
```
error: usage: solution <directory> <count>
error: the count must be 1 or more
error: the count is not a whole number: x
error: cannot list `nodir`: no `--read` grant covers it; `--read nodir` would allow it
  kind: PermissionDenied
```
Messages were clear; no guessing needed. (My first test loop failed only because zsh does not word-split `$a`; not a Muga issue.)
Output correct: size descending, ties by path ascending, fewer than N prints all, nothing on stdout on errors.
No fixes needed.

## Guide feedback
- Nothing missing for this task. `files.size` working on non-UTF-8 files and `walk` sorted/prefix behaviour were stated clearly.
- Small guesses: that `sort_by` with a closure over record fields works (the guide example shows it); that `given[0]` is fine after a length check (it is).
- Unspecified: whether an invalid directory argument (not a directory / not granted) should exit 1; it does via `?`.
