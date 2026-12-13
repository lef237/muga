# LOG

## Attempt 1 (no fixes needed)
Commands: `./bin/muga check solution.muga` (no output); runs with
`--read src/ --write out/ -- src out/TODO.md` (exit 0, report correct);
with symlink src/plan.txt -> ../private/plan.txt, with `--read . --write .`
and with `--read src/ --write out/` (both exit 1, no report written);
one argument (exit 1, usage message); trailing-slash `src/` (exit 0).

Compile errors: none. Run-time errors printed (verbatim):
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
(expected, this is the required failure; message was clear.)
```
error: usage: solution <source directory> <report file>
```
(my own message.)

No fixes were made. The program builds the whole report in memory via
`files.only(dir)` and writes only at the end, so failures leave no report.

## Guide feedback
- Nothing missing. The `only` section and symlink behaviour were clear and matched.
- Small guess: a comment with an empty note yields `- line N: ` with a
  trailing space; the task text implies that, the guide says nothing.
- Mildly unclear: whether `for i in 1..n` with n < 1 is an empty loop (it worked).
