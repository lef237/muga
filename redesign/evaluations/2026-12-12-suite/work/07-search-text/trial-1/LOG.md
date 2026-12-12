# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs:
- `run solution.muga --read notes/ -- TODO notes/a.txt notes/missing.txt notes/data.bin notes/b.txt`
- `run ... -- TODO < notes/a.txt`, `run ... -- TODO < notes/data.bin`, `run ... --read notes/` (no args)

No compile error. Run-time messages printed by muga (all expected, from my own Err returns):
```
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
Stderr lines for bad files: `notes/missing.txt: cannot read `notes/missing.txt`: it does not exist` and `notes/data.bin: cannot read `notes/data.bin`: it is not valid UTF-8`.
Exit statuses 1, 0, 1, 1 as required; stdout empty in the error cases. No fix needed. (Messages: nothing to guess.)

## Guide feedback
- Missing/unclear: whether `e.message()` of a failed `read` already starts with the path. I prefixed `${path}: ` myself, so the path appears twice; the task only says the line starts with the path. Guide says "names the path" but not where.
- Unclear: that a `Stdin` parameter needs no grant flag is in the table, fine; but a short note on `\r\n` handling in `lines()` is absent.
- Guessed: `for k in 1..all.len()` when len is 1 gives an empty range (no error); not stated. Also that `Unit` functions need no final `unit` (worked).
- Otherwise the guide was sufficient.
