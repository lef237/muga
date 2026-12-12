# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `../bin/muga check ../solution.muga` (no output); run in `repo/` (7 commits, authors Zoe, adam, Bob x3, adam x2, Cy);
run in `nogit/` (not a repository).

Compile errors: none. Run-time errors: only the expected git failure:
```
error: cannot list the commits
  caused by: `git` exited with status 128: fatal: not a git repository (or any of the parent directories): .git
```
The message was as the guide described (exit status 1). No fix needed. Output in repo/:
```
3 Bob
2 adam
1 Cy
1 Zoe
```
Correct order (count desc, then name ascending by scalar value).

## Guide feedback
Nothing missing for this task. Small points: it was not stated outright that `git log --format=%an` output works with `lines()`
(it does); `for t in sorted` with a record variable and `sort_by` closures worked as the guide showed. I did not have to guess.
