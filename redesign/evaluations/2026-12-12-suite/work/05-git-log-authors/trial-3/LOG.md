# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0);
in `repo/` (8 commits, authors Bob, Alice, Zed, Carl, "adam b"):
`../bin/muga run ../solution.muga --exec git`; in `empty/` the same.

Compile errors: none. Run-time errors: none in repo. In `empty/` (not a git repo) the intended failure:
```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
(exit 1, as the task wants; no guess needed.)
Repo output was correct: `2 Alice`, `2 Bob`, `2 Zed`, `1 Carl`, `1 adam b` (ties by name, uppercase before lowercase).
No fixes were needed. One tooling note: a hook in my environment blocked `rm`, so my first command did not run at all; I reran it without `rm`.

## Guide feedback
- Nothing missing for this task. The sort_by example, map iteration, and the command example covered everything.
- Small guesses: that `git log --format=%an HEAD --` is fine (git detail, not Muga); that `for entry in counts` works with `counts = {}` typed by later use (it did).
- The anonymous-function `a.name < b.name` string comparison rule (Unicode order) was clearly stated and useful.
