# LOG

## Attempt 1
Commands: `./bin/muga check solution.muga` (no output, exit 0); runs with
`--read input/ -- input 4`, `input 0`, `input x`, `input` (no N), `input 100`.
Compile errors: none. Run-time errors (all intended, exit 1):
```
error: N must be 1 or more
error: N is not a whole number: x
error: usage: solution <dir> <N>
```
Output for N=4 was correct (size desc, ties by path, binary file included,
empty file and nested dirs handled). No fixes needed; 1 attempt.
No error message needed interpretation (all were my own).

## Guide feedback
Nothing missing. Minor: the guide does not say whether a negative N like "-3"
passes `to_int` (it does per spec: leading `-`), and that `--` args beginning
with `-` reach the program was assumed, not tested. `sort_by` stability plus
`walk` ordering made the tie-break easy; I added an explicit path tie-break anyway.
Empty directories in `walk` output: guide says only regular files, which matched.
