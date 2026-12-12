# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga`; `./bin/muga run solution.muga --read src/ --write out/ -- src out/TODO.md`;
with symlink: `./bin/muga run solution.muga --read . --write . -- src out/TODO.md`; with one argument: `... -- src`.

Compile errors: none (check printed nothing).
Run-time errors (verbatim):
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
(expected, symlink case; exit 1, no report written)
```
error: usage: solution <source directory> <report file>
```
(expected, wrong arg count; exit 1)
Normal run produced the correct report. No fixes needed. The messages were clear; nothing to guess.

## Guide feedback
Nothing missing. Minor: it was not stated whether `walk` lists symlinks (it does; the read then fails), I inferred it from the narrowing section.
My first command was blocked by an environment hook (rm), unrelated to Muga.
