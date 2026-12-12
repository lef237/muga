# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output (no compile error)
- in `repo/` (8 empty commits by Zoe, adam, Bob, Cy): `../bin/muga run ../solution.muga --exec git`
  -> `3 Bob`, `2 Zoe`, `2 adam`, `1 Cy`, exit 0 (correct order, uppercase before lowercase).
- in `empty/` (not a repo): same command, exit 1, stderr:
```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
No compile errors and no unexpected run-time errors; no fixes needed. (The git failure is the intended behaviour; its message was clear.)

## Guide feedback
Nothing missing or misleading for this task. The guide's examples (Maps, sort_by with record, commands.run) covered every piece. Small guesses: whether `for t in sorted` with a short name and a record built from `entry.key`/`entry.value` was fine (it was); whether git's trailing newline gives an empty last line (the `lines()` rule covered it).
