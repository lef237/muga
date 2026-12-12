# Log

## Attempt 1 (attempt-1.muga)
Commands: `./bin/muga check solution.muga` (no output), then runs via run.sh on fresh copies of spare/
(photos dry-run, photos real, same-path collision, existing-file collision, empty `<to>`).
Compile errors: none. Run-time errors: none from muga itself.
Test result: my own slip, not a muga error: I had left `to == "" && false` in the empty check, so an empty `<to>` was accepted.
(No message involved; nothing to guess about.)

## Attempt 2 (attempt-2.muga) - fix 1
Changed the check to `from == "" || to == ""`. Re-ran all cases: check silent; empty to/from, `/` in to, bad arg count,
bad 4th argument, existing target, and two files to one new path all print `error: ...` to stderr, exit 1, rename nothing.
Normal and --dry-run runs print sorted lines; equal from/to prints nothing.
Error messages seen (all are my own error() texts, e.g.):
```
error: dup/trip_a exists already
error: two files would become dup2/s/a2b2
```
No muga-generated errors occurred at all.

## Guide feedback
- Nothing was missing; the guide was sufficient. Grants, `files.only`, `walk` order, `split("/")` for names, and
  "return Err from main for exit 1" were all clearly covered.
- Small points: "(`let mut` must be reassigned)" fit my use fine; `for i in 0..pieces.len() - 1` parsed as expected
  (precedence of `..` versus `-` is not stated explicitly; I guessed it).
- Guessed: that a `record` field may be named `new`/`old` (it worked); that `walk` with `files.only(dir)` accepts a dir with trailing slash is untested.
