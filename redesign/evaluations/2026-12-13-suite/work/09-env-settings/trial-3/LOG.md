# LOG

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (no output, ok); several `./bin/muga run solution.muga --env ...` runs with different variables.

First run errors (my own shell mistake: zsh did not split a string variable holding the flags):
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
Message was clear (told me the flag was seen as one option); I fixed my shell (used an array). Not a program change.

Run with only `--env APP_NAME` granted (expected failure test):
```
error: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
Exit 1, as the task wants. Message was clear.

Tested: defaults, prod (workers 4, debug false), port 0, port -5, APP_DEBUG=TRUE, APP_NAME= (empty), test mode with workers 64. All correct. No fixes needed; 1 attempt.

## Guide feedback
- Nothing blocking. `env.get(name)?.or(default)` is documented exactly.
- Minor: it is not stated whether `"007"` counts as a valid whole number for the port; to_int accepts it, I accepted it too (guess).
- `if` as a function argument is documented; it worked.
- `return Err(...)` inside a match-arm block in a function returning Result[Int] worked, as documented.
