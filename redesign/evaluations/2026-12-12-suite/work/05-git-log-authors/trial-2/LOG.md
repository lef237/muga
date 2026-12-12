# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output, exit 0
- In `repo/` (7 empty commits by Zoe, adam, Bob): `../bin/muga run ../solution.muga --exec git` ->
  `3 Bob`, `2 Zoe`, `2 adam`, exit 0 (correct order, uppercase before lowercase)
- In `empty/` (not a git repo): same command -> exit 1, stderr:

```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
No compile errors, no unexpected run-time errors. The git-failure message was the intended behavior.
No fixes needed.

## Guide feedback
Nothing missing or misleading for this task. The sort_by example, the map iteration, and the
Commands section were directly usable. Minor: the guide does not say whether `git log` on a
repo with no commits counts as a failure (it does, since git exits non-zero); that is git behavior, not Muga.
