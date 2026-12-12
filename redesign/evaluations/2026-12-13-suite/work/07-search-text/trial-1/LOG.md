# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); runs with
`--read notes/ -- TODO notes/a.txt notes/missing.txt notes/data.bin notes/b.txt`,
stdin runs with `< notes/a.txt` and `< notes/data.bin`, and a run with no argument.

Compile errors: none. Run-time errors printed (all expected behaviour):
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
error: usage: solution <text> [file...]
```
No errors needed a fix; the messages were what the guide predicted. No fixes made.
Output, CRLF handling, exit statuses 0/1 all verified.

## Guide feedback
- Nothing blocking. The first example and the "Going On After A Failure" example map almost directly onto this task.
- Slight guess: the task says the message starts with `path: `; the guide says the message starts with what failed, so I wrote `"${path}: ${e.message()}"` (guide covers this explicitly). Output has the path twice, which is as the guide describes.
- Small guess: whether a `match` arm calling a function returning Unit (`print_matches(...)`) is fine as an expression arm; it was.
- Guide says nothing on whether `all.len() - 1` inside `${}` works; it did.
