# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); in `repo/` (8 empty commits by Alice x3, Bob x2, Carol x2, Zed x1):
`../bin/muga run ../solution.muga --exec git`; in `empty/` (not a repo): same command.

Output in repo: `3 Alice`, `2 Bob`, `2 Carol`, `1 Zed` (exit 0). Correct order.
Output in empty/ (stderr, exit 1):
```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
No compile errors, no fixes needed. Errors: none to judge (the runtime error was expected and clear).
Note: my first shell command was blocked by a local hook (rm), unrelated to Muga; I reran without rm.

## Guide feedback
Nothing missing for this task. The "Commands And Files To Write" and sort_by/Maps examples covered everything. Small guesses: I assumed `for entry in map` on an untyped `{}` and a record built from it type-checks (it did); and that `git log --format=%an` on an empty repo is an Err (not tested).
