# LOG

## Attempt 1
Wrote solution.muga (copied to attempt-1.muga first). Test inputs in input/: a.txt ("a b\nc\n"), empty.txt (empty), sub/b.txt ("x\ny", no final newline), sub/deep/c.txt (whitespace-only line, empty line, non-ASCII word).

Commands:
- `./bin/muga check solution.muga` -> no output, exit 0
- `./bin/muga run solution.muga --read input/ -- input` -> correct output (7 7 total), exit 0
- `./bin/muga run solution.muga --read input/` -> stderr `error: usage: solution <directory>`, exit 1

Compile errors: none. Run-time errors: none (other than the intended usage error above).
Fixes made: 0. The program met the task at the first attempt.

## Guide feedback
Nothing missing or misleading for this task. `files.walk` (sorted, paths start with dir as given), `lines()` and `words()` matched the task text exactly. Small unknowns I did not test: a trailing slash in the argument (`input/`), and the exact stderr format on a missing argument (the guide says the runtime writes the message; it prefixes `error: `).
