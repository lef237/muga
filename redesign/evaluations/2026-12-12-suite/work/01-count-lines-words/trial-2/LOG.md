# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` (no output, status 0)
- `./bin/muga run solution.muga --read input/ -- input` (status 0)
- `./bin/muga run solution.muga --read input/` (status 1)

Test inputs in input/: a.txt (trailing newline), e.txt (empty), sub/b.txt (no trailing newline), sub/c.txt (non-ASCII, blank and whitespace-only lines), empty_dir/ (empty directory).

Compile errors: none. Run-time errors: none in the normal run. Missing argument printed this to stderr, exit 1:
```
error: usage: solution <directory>
```
That is the intended behavior; no fix needed.

Output was correct:
```
2 3 input/a.txt
0 0 input/e.txt
1 3 input/sub/b.txt
3 2 input/sub/c.txt
6 8 total
```
No fixes made. Total attempts: 1.

## Guide feedback
- Nothing was missing for this task. `lines()`, `words()` and `walk` behavior (sorted, regular files only) are stated precisely, which made the program straightforward.
- Minor: the guide does not say whether the `error: ` prefix is added to the stderr message of an `Err` from `main`. I saw it by running it. The task only asks for a message on stderr, so this is not a problem.
- No guessing was needed.
