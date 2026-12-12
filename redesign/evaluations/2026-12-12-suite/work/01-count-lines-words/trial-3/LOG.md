# LOG

## Attempt 1
Commands: `./bin/muga check solution.muga` (no output),
`./bin/muga run solution.muga --read input/ -- input` (exit 0),
`./bin/muga run solution.muga --read input/` (exit 1).
Compile errors: none. Run-time errors: only the intended one for a missing argument:
```
error: usage: solution <directory>
```
(The message told me what the usage is; it is my own text.) No changes needed.
Test inputs: input/a.txt, input/sub/b.txt (no trailing newline), input/empty.txt (empty),
input/deep/er/c.txt (UTF-8, blank line, tabs). Output matched the task: lines, words, sorted paths, total line.

## Guide feedback
Nothing missing. Small notes: the guide does not say whether a missing-argument message goes to stderr
with exactly this format (it does: `error: ...`), and the task says "write to stderr" which `Err` from main covers;
this was clear from the exit-status table. `files.walk` being already sorted saved a sort; stated clearly.
