# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output); `./bin/muga run solution.muga --read input/ -- input 3` and variants (N=100, 0, x, -2, missing N, three args, nonexistent dir).
Errors printed by muga: no compile errors. Run-time errors were only the intended ones (e.g. `error: the count must be 1 or more`, exit 1) and, for a nonexistent dir outside the grant:
```
error: cannot list `nodir`: no `--read` grant covers it; `--read nodir` would allow it
  kind: PermissionDenied
```
Message was clear (expected behaviour, no change needed).
My own mistake: first test loop looked wrong because zsh does not word-split `$a`; not a Muga problem.
Results: correct order (size desc, path asc on ties), non-UTF-8 file listed, empty file listed, fewer than N prints all, bad args exit 1 with empty stdout. No fixes needed.

## Guide feedback
- Nothing missing for this task. The guide's `files.size` note ("works for every file, also one that is not text") and `walk` sorted order made it direct.
- Small guess: whether a nonexistent directory inside a grant gives exit 1 (walk fails -> Err); the guide says walk fails when dir is not a directory, so I assumed it propagates with `?`. Not tested with a granted missing dir.
- Not stated whether `sort_by` is stable beyond "Elements that neither puts first keep their order"; I added an explicit path tie-break anyway.
