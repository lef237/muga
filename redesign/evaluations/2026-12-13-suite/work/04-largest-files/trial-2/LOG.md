# LOG

## Attempt 1
Commands: `./bin/muga check solution.muga` (no output), then runs with N=4, N=100, N=0, N=x, N=-2, three args, one arg, missing directory, trailing-slash directory.
No compile or run-time errors from muga on valid input. Error cases print `error: ...` to stderr, exit 1, nothing on stdout. Ties sorted by path (walk is sorted and sort_by is stable; I also compare paths explicitly). Non-UTF-8 file handled via files.size. No fixes needed (1 attempt).
Errors: none, so nothing to classify.

## Guide feedback
Nothing missing for this task. Minor: the guide does not say whether a missing directory exits 1 (it does, via `?`), but that follows from the Err rules. `files.size` being usable on non-text files was clearly documented.
