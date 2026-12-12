# LOG

## Attempt 1 (attempt-1.muga = solution.muga, no fixes needed)
Commands: `./bin/muga check solution.muga` (no output, exit 0); several `./bin/muga run solution.muga --env ...` runs with APP_* variables set (defaults, prod, out-of-range, empty name, `TRUE`, port 0, a run with a missing grant).

Errors printed by muga:
1. My own shell mistake (zsh did not split an unquoted `$E` string), so the flags were passed as one argument:
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
Message was clear; the cause was my shell, not the program. I reran with an array.
2. Deliberate missing-grant run (only `--env APP_NAME`):
```
error: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
Message told me exactly what happens (exit 1, nothing on stdout).

Final runs all behaved as the task requires (exit 0 with correct output, exit 1 with a message naming the variable and empty stdout). No fixes made.

## Guide feedback
- Nothing missing for this task. The `env.get(...)?.or(...)` idiom, `if` as an argument, and `return Err(...)` inside a match arm block were all documented.
- Slight ambiguity: whether `007` is a valid whole number for a port. `to_int` accepts it, so my program does too; the task says "decimal digits" so I guessed this is fine.
- Not a guide problem: the test text writes `--env` flags in one line, which tripped my zsh quoting.
