# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); `./bin/muga run solution.muga --read notes/ -- TODO notes/a.txt notes/missing.txt notes/data.bin notes/b.txt` (exit 1); stdin run with `< notes/a.txt` (exit 0); stdin run with `< notes/data.bin` (exit 1, nothing on stdout); run with no arguments (exit 1).

Compile errors: none. Run-time errors printed (all expected behaviour, as the task requires):
```
notes/missing.txt: cannot read `notes/missing.txt`: it does not exist
notes/data.bin: cannot read `notes/data.bin`: it is not valid UTF-8
error: 2 of 4 files could not be read
```
```
error: cannot read standard input
  caused by: cannot read standard input: it is not valid UTF-8
  kind: InvalidData
```
```
error: usage: solution <text> [file]...
```
No fixes needed. No message needed a guess.

## Guide feedback
- Nothing missing for this task. The "Going On After A Failure" example and the note on `"${path}: ${e.message()}"` matched the task almost exactly.
- Minor guesses: that `1..all.len()` is an empty range when len is 1 (it worked); that `main` may take `Stdin` and `ReadFiles` together and need `--read` even for stdin runs (stated in the guide, confirmed).
- The final `Err` after the last file prints an extra `error: ...` line on stderr; the task allows this, and the guide shows it.
