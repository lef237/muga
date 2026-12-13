# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output); runs with
`--read src/ --write out/ -- src out/TODO.md` (correct report, checked with `cat -e`);
symlink case `--read . --write . -- src out/TODO.md` (exit 1, no report);
one argument only (exit 1, no report).

Compile errors: none. Run-time errors printed (symlink case):
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
```
error: usage: solution <source directory> <report file>
```
Both were intended. No fixes needed; the messages were clear (no guessing).

## Guide feedback
Nothing missing. The `files.only(dir)` narrowing was easy to find and fit the
"read nothing outside" rule. Small guesses: that `walk` lists a symlink (it did,
and `read` then failed as wanted); that `split("TODO:")` on a line with
`\r` is fine since `lines()` drops `\r`.
