# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands:
- `./bin/muga check solution.muga` -> no output (compiled first time).
- `./bin/muga run solution.muga --read input/ --write output/ -- input/people.csv output/people.json` -> exit 0, correct JSON (quotes, commas, `""`, empty fields).
- bad.csv (row with 1 field, line 3) -> exit 1, stderr `error: line 3: expected 2 fields but found 1`, no output file.
- header-only CSV -> `[]`, exit 0.
- one argument -> exit 1, usage message.

Errors printed by muga on my program: none.
(My own shell mistake: I passed the flags in a single zsh variable; muga printed
```
muga: `run` has no option `--read input/ --write output/`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
exit 2. The message was clear; it was my quoting, not the guide. No change to the program.)

No fixes were needed; 1 attempt.

## Guide feedback
- Nothing blocking. The guide was enough to write this program first time.
- Minor guesses: (1) whether `json.encode` of a `List[Map[String,String]]` is accepted (the table lists List and Map, so I assumed yes; it worked). (2) Whether `let mut obj = {}` infers Map[String,String] from `.set` (worked). (3) Whether the JSON output should end with a newline: the task does not say; I added "\n".
- Not covered: CRLF line endings and `lines()` handling of `\r`; I did not handle them since the task says nothing.
- Unclear: an empty CSV file (0 lines) - I chose to fail with an error.
