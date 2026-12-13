# LOG

## Attempt 1 (solution.muga = attempt-1.muga)
Test inputs: input/a.txt, input/empty.txt, input/sub/b.txt (no trailing newline), input/sub/deep/c.txt (CRLF, blank line, double spaces).

Commands:
- `./bin/muga check solution.muga` -> no output, exit 0
- `./bin/muga run solution.muga --read input/ -- input` -> correct output (2 3 input/a.txt / 0 0 input/empty.txt / 2 3 input/sub/b.txt / 3 3 input/sub/deep/c.txt / 7 9 total), exit 0
- `./bin/muga run solution.muga --read input/` -> `error: usage: solution <directory>` on stderr, exit 1

Compile errors: none. Run-time errors: none (only the intended usage error above; the message told me exactly what happened).
No fixes needed.

## Guide feedback
Nothing missing or misleading for this task. The first program, the `walk` entry (sorted, paths start with dir), `lines`/`words` definitions and the "return Err from main" rule covered everything. No guessing was needed. Minor: it was implied, not stated, that walk's sort order equals the required path order (it says "sorted in the order of `<`", which matches).
