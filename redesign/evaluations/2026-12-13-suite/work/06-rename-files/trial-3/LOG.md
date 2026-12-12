# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); runs with --dry-run, a real run on a copy of photos/ (files at depth 1-3, a directory named IMG_dir, two nested IMG_ in a name), and error cases: new path exists already, two files with same new path (cab/abc with ab->c), `<to>` containing `/`, three-argument-too-few, bad fourth argument.
Compile errors: none. Run-time errors (all expected, from my own error cases, verbatim):
```
error: c2/IMG_a -> c2/trip_a: the new path exists already
error: c3/IMG_b -> c3/xIMG_b: the new path exists already
error: <to> must not contain /
```
(the same-new-path and argument-count cases also exited 1 with nothing on stdout.)
No fixes needed. No error message needed guessing.

## Guide feedback
- Nothing blocking. Minor: unclear whether `new` is a reserved word (I avoided it); unclear whether `if` may be used as a value inside a `for` body in `let` (it worked).
- I assumed `files.walk` order (sorted by `<`) equals the required ascending order of old path; the guide states it, so no guess.
- Slight guess: a failed `rename` midway leaves earlier renames done; the task did not need atomicity.
