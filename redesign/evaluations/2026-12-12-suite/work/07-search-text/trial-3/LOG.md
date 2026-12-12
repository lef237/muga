# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands:
- `./bin/muga check solution.muga` (no output)
- `./bin/muga run solution.muga --read notes/ -- TODO notes/a.txt notes/missing.txt notes/data.bin notes/b.txt`
- same with `-- TODO < notes/a.txt`, `-- TODO < notes/data.bin`, and with no argument.

Compile errors: none.

Run-time errors printed (all expected, by design of the task):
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
error: usage: search <text> [file]...
```
Matches printed correctly; exit statuses 1, 0, 1, 1 as required. No fix needed.
These were my own messages, so no guessing was needed.

## Guide feedback
- Nothing was missing or misleading for this task. Points I checked: a `--read` grant is needed even for the stdin run (guide says so); `lines()` of empty input gives 0 lines.
- Small guess: that `main` may take both `Stdin` and `ReadFiles` and not read stdin when paths are given. It worked.
- Unclear: whether `lines()` strips a trailing `\r` (not tested, not stated).
- The "failure of read already says what went wrong" statement made the stderr line easy.
