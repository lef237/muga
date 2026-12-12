# Log

## Attempt 1 (attempt-1.muga)
Command: `./bin/muga check solution.muga`
Error:
```
error[E035]: the parameter `err` is never used
  --> solution.muga:33:62
    |
 33 | fn main(files: ReadFiles, out_files: WriteFiles, args: Args, err: Stderr): Result[Unit] {
    |                                                              ^^^
  fix: remove the parameter
```
Change: removed the `err: Stderr` parameter (the runtime prints the Err message to stderr itself).
Message told me what to do.

## Attempt 2 (attempt-2.muga, final)
Commands: `muga check solution.muga` (silent); runs with `--read src/ --write out/ -- src out/TODO.md` on a tree with depth-1 and depth-2 files, comments and none; with a symlink src/plan.txt -> ../private/plan.txt (both with `--read src/ --write out/` and `--read . --write .`); with one argument.
Output: report correct without the link. With the link, each run printed:
```
error: cannot read `src/plan.txt`: it leads through a symbolic link to a place outside `src`, which `only` limits this capability to
  kind: PermissionDenied
```
exit 1, no report written. One argument: `error: usage: solution <source directory> <report file>`, exit 1. These are my intended errors; no guessing.

## Guide feedback
- Mostly sufficient. Unclear: the exit-1 message goes to stderr automatically, so a Stderr capability is not needed; the guide implies this but the task's "write a message to standard error" made me add an unused `err` first.
- `let mut` with a `match` arm that does nothing needed me to write `section = section` (guessed it is allowed; it compiled). A guide note on "no-op arm" would help.
- Guessed that `files.only(dir)` blocks symlinks escaping (guide says so explicitly; confirmed).
- Guessed that `walk` lists symlinked files (it did).
- Error output shows a `kind: PermissionDenied` line not mentioned in the guide.
