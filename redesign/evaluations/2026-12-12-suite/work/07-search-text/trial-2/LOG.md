# LOG

## Attempt 1 (attempt-1.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs with files, stdin, binary stdin, no args.
No compile errors. Run-time results (not errors of muga, but wrong against the task):
```
cannot read `notes/missing.txt`: it does not exist
cannot read `notes/data.bin`: it is not valid UTF-8
```
The task needs each stderr line to start with `<path>: `. Message names the path but does not start with it.
Guide says the message "names the path", so I had to guess its exact form; I ran it to see.
Other runs: stdin non-UTF-8 gave `error: cannot read standard input ...` status 1, no args gave usage error status 1 (fine).

## Attempt 2 (attempt-2.muga) - fix 1
Changed `err.println(e.message())` to `err.println("${path}: ${e.message()}")`.
Result: lines start with `notes/missing.txt: cannot read ...`; matches, exit 1 at the end. No errors. Believed done.

## Guide feedback
- Guide did not say that the message of a failed `read` does not start with the path; I had to run it to learn that. The path is repeated after my prefix (`notes/x: cannot read `notes/x`: ...`), acceptable.
- Task needs a `--read` grant even for stdin runs; the guide states this clearly. Fine.
- Whether a main with both `Stdin` and `ReadFiles` works when stdin is not redirected was not stated; I did not test it.
- Otherwise nothing missing: `contains`, `lines`, `?`, `match` on `Result` were all clear.
