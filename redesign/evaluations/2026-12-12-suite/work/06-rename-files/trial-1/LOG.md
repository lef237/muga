# LOG

## Attempt 1 (attempt-1.muga)
Commands: `./bin/muga check solution.muga` (no output); runs on photos/ (dry-run and real), dup/ (existing-target conflict), with `--read X/ --write X/`.
No compile or run-time error was printed by muga in this attempt.
Observed from my own testing: when `<to>` was `""` the program renamed (IMG_a -> a). The task says empty `<to>` must fail. My own mistake (I wrote only `from == ""`), not a guide problem.

## Fix 1 (attempt-2.muga)
Changed the argument check to `from == "" || to == "" || to.contains("/")`.
Errors printed by muga: none. (Program's own messages, exit 1, as designed:)
```
error: <from> and <to> must not be empty, and <to> must not contain /
error: dup2/cc: two files would get this path
error: dup/IMG_a -> dup/trip_a: the new path exists already
error: usage: rename <dir> <from> <to> [--dry-run]
```
Tested: empty to, two-files-same-target (dup2: abab, cab with ab->c), 5 args, from==to (silent, exit 0), `to` with `/`, dry-run. All fine.
Messages: no muga error, so n/a.

## Guide feedback
- Nothing blocking. Everything needed was in the guide; no guessing about syntax.
- Minor: it was not stated whether `files.walk` order for `<` sorting puts `a/b` before `a.txt` ("/" < "."? no, "." is 0x2E, "/" 0x2F); I relied on the sorted claim and the task's "ascending order of the old path", which match.
- Minor: no way to get the "last `/`" except char loops; a record used to return two strings worked, but a hint that a record can serve as a pair for helpers would help (it is mentioned only generally).
- `let mut dry = false` then assigned inside nested `if` is fine; the rule "let mut must be reassigned" was clear.
- Unclear: whether a Map can hold Bool values (`{}` typed by use); it worked.
- Unclear: shell test scaffolding (`rm` etc.) is outside the guide; not a language matter.
