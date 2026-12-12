# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output); `muga run ... --read src/ --write out/ -- src out/TODO.md` (exit 0, report correct);
with symlink `src/plan.txt -> ../private/plan.txt` and `--read . --write . -- src out/TODO.md`; run with one argument.

Errors printed (no compile errors). Run-time errors, verbatim:
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
(exit 1, no report written) -- message was clear; no guess needed.
```
error: usage: solution <source-dir> <report-file>
```
(exit 1) -- my own message.

No fixes needed. (One shell command of mine was blocked by a local hook about `rm`; not a muga error. I used `trash` instead.)

## Guide feedback
- Nothing was missing for this task. `files.only(dir)` plus `walk` handled the symlink case.
- Minor: it is not stated that a `return` of a negative literal `-1` as the last expression is fine; it worked.
- Minor: the guide does not say if `files.walk` order for `src/a.txt` vs `src/lib/x` follows `<`; it does (stated), I relied on it.
- I guessed that a `while` condition with `&&` and `return` inside a `while` are allowed; they were.
