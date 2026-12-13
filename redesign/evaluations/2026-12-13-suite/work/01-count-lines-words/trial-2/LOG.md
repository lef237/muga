# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output
- `./bin/muga run solution.muga --read input/ -- input` -> exit 0:
```
2 3 input/Z.txt
2 2 input/a.txt
0 0 input/e.txt
3 4 input/sub/b.txt
7 9 total
```
- `./bin/muga run solution.muga --read input/` (no argument) -> exit 1:
```
error: usage: solution <directory>
```
Compile errors: none. Run-time errors: none besides the intended usage error.
Inputs cover: no trailing newline, trailing newline, empty file, empty subdirectory, CRLF, non-ASCII, uppercase sort order, nested dir.
No fixes needed.

## Guide feedback
- Nothing missing for this task. `files.walk` already sorted and prefixed with the argument as given, and the "return Err from main for stderr + exit 1" rule was explicit.
- Small guess: whether `walk("input/")` (trailing slash) would give `input//x` or `input/x`; I did not test it.
- The "Not In This Version"/"What is not listed does not exist" notes were helpful.
