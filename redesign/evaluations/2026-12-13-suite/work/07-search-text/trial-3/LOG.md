# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs with files (a.txt, missing, data.bin, b.txt), stdin from a.txt, stdin from data.bin, and no arguments.
No compile errors. Run-time output matched the task:
- files case: matches printed, two stderr lines `notes/missing.txt: cannot read ...: it does not exist` and `notes/data.bin: ... not valid UTF-8`, then `error: 2 of 4 files could not be read`, status 1.
- stdin case: `1:TODO a`, `3:TODO TODO`, status 0.
- bad stdin: stderr error, nothing on stdout, status 1.
- no argument: `error: usage: ...`, status 1.
Errors: none, so no fixes (0 fixes).

## Guide feedback
Nothing missing for this task. The guide's examples (Going On After A Failure, Stdin) mapped directly. Minor: the guide says `a.len() - 1` style index loops via `for k in 1..all.len()` works, but it does not say explicitly that a range with start > end (e.g. `1..1`) is empty; I assumed it. No other guesses.
