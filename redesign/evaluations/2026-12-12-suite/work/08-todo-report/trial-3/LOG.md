# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs:
- `./bin/muga run solution.muga --read src/ --write out/ -- src out/TODO.md` -> exit 0, correct report
  (src/a.txt, src/lib/util.py sections; b.txt omitted; multiple TODO: on a line kept in note).
- with symlink `src/plan.txt -> ../private/plan.txt`, `--read . --write . -- src out/TODO.md` -> exit 1, no report.
- one argument only -> exit 1, usage message on stderr, no report.

Errors printed by muga (run-time, from the symlink test; intended behaviour):
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
One line: the message was clear; no guessing needed (it was the expected failure).
No compile errors. No fixes needed.

## Guide feedback
- Nothing missing for this task. `files.only` plus the symlink rule made the confinement requirement easy.
- Minor: the guide does not say whether `while` conditions can use `i + n <= len` style expressions or whether `-1` as a trailing expression is OK (it was); I assumed so and it worked.
- Minor: no substring search exists, so finding "TODO:" requires a manual char loop; the guide's "Text, One Character At A Time" example made this straightforward.
- I did not have to guess anywhere significant.
