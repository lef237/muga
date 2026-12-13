# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output, exit 0
- `./bin/muga run solution.muga --read input/ -- input` -> exit 0, output:
  ```
  2 2 input/a.txt
  2 2 input/b.txt
  0 0 input/e.txt
  2 3 input/sub/Z.txt
  3 5 input/sub/b.txt
  9 12 total
  ```
- `./bin/muga run solution.muga --read input/` -> `error: usage: solution <directory>`, exit 1

Test inputs: no trailing newline, trailing newline, empty file, empty dir, nested dir, uppercase name (sorts before lowercase), CRLF, multibyte, blank lines, tabs.

Compile errors: none. Run-time errors: none (the missing-argument error was the intended one).
No errors occurred, so no fixes were made (0 of 3 used).

## Guide feedback
Nothing missing or misleading for this task. The guide covered everything:
`files.walk` (sorted, paths start with the dir as given), `lines()`, `words()`, and how to exit 1 via `Err` from `main`.
Small guesses:
- `walk` on a directory with an empty subdirectory: I assumed empty directories are simply skipped (output agreed). The guide says "every regular file", so it is consistent.
- Whether `for path in files.walk(dir)? {` allows `?` in the loop header: the guide's example did it, so no guess.
- The guide is silent on what `words()` counts as whitespace (Unicode or ASCII only); I did not test non-ASCII whitespace.
