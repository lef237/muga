# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output, exit 0.
- In `repo/` (6 empty commits by Bob, Ann, Bob, Zed, Ann, Cy): `../bin/muga run ../solution.muga --exec git`
  -> `2 Ann`, `2 Bob`, `1 Cy`, `1 Zed`, exit 0 (correct).
- In `empty/` (not a repo): same command -> exit 1, stderr:
```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
Compile errors: none. Run-time errors: only the expected git failure (exit 1, as the task asks). No fixes needed.
No error message needed guessing.

## Guide feedback
Nothing missing for this task. The guide was sufficient. Small notes:
- Unsure whether an anonymous function may use `||`/`&&` with parens; the sort_by example showed it, so fine.
- Whether `commands.run` fails on non-zero exit was clear; the output format of that error was clear too.
- Slight guess: `for entry in counts` where `counts = {}` type inferred from later `set` - guide covers this.
