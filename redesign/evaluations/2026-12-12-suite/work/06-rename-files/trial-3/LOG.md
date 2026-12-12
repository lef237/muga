# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs on fresh copies of
`spare/photos` and `spare/dup` (in `w/`): dry run, real run, empty `<to>`,
`<to>` with `/`, bad fourth argument, collision with an existing file,
two files with the same new path (`xy`,`yx`, x->y), from == to, no-op case.

Compile errors: none. Run-time errors: only the intended `Err` messages
(e.g. `error: c/yy: two files would get this path`, exit 1, nothing on stdout).
Each was my own message, so there was nothing to interpret; no guessing needed.
No fixes were needed (0 of 3 used).

Note: a shell hook in my environment blocked `rm`; I used `trash`. Not a Muga issue.

## Guide feedback
- Nothing missing for this task. The `files.only`/`out_files.only` and rename
  sections were enough.
- Small guesses: (1) whether `Err` from `main` prints as `error: <message>` on
  stderr (it does); (2) that `0..pieces.len() - 1` parses as `0..(len-1)`
  (it does; the guide does not state range-bound precedence);
  (3) there is no join for lists, so the directory prefix is built with a loop;
  (4) a record field named `new`/`old` is fine, not stated.
- Not stated: whether a rename of a path in the middle of a run is visible to
  `walk` (I computed all changes before renaming, so it did not matter).
