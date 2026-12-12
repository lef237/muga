# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga`, then several `./bin/muga run solution.muga --read D/ --write D/ -- D ...` runs on fresh copies (photos with 3 depths, dry-run and real; error cases: wrong arg count, bad 4th arg, empty from/to, `/` in to, collision with existing file, two files to same new path, from==to).

Compile errors: none (check printed nothing).
Run-time errors printed (all intended, exit 1, stdout empty):
```
error: base2/d/aYb exists already
error: <from> and <to> must not be empty
error: <to> must not contain /
error: usage: solution <dir> <from> <to> [--dry-run]
error: the fourth argument must be --dry-run
error: two files would get the path base8/d/YYa
```
These are my own messages; nothing to guess. No fixes needed; all behaviours matched the task.

(Note: my first shell command was blocked by an environment hook that forbids `rm`; nothing ran, I re-ran it without `rm`. Not a muga issue.)

## Guide feedback
- Nothing was missing for this task. The guide was clear and the first program compiled and worked.
- Minor: no way to get the last piece of a path or the directory part except split("/") and rebuilding; fine but worth a short example.
- Minor: it was unclear whether an `Err` message from `main` is prefixed with `error: ` on stderr (it is); the table says only "writes its message".
- Guessed: that `--dry-run` after `--` reaches `args.list()` untouched (it did).
