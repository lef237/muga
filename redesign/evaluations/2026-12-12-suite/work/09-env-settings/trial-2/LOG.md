# Log

## Attempt 1 (no fixes needed)
Commands: `./bin/muga check solution.muga` (no output, rc 0); then runs with the five `--env` flags and various
variables (defaults, APP_PORT=0, APP_DEBUG=TRUE, APP_NAME=, APP_PORT=" 80", APP_MODE=Prod, APP_WORKERS=65, prod, max values).
All gave the expected output and exit status.

Compile errors: none.

Run-time error from my own test harness mistake (zsh did not split `$F` into words, so one string was passed):
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
Told me what was wrong (my quoting); fixed by using a shell array. Not a program change.

Deliberate ungranted run (`--env APP_NAME` only) printed:
```
error: cannot read APP_PORT
  caused by: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
rc=1, as the task wants. Clear.

## Guide feedback
- Nothing missing for this task. The `env.get(name)?.or(default)` pattern and "build lines before printing" advice were enough.
- Small guesses: whether `to_int` accepts leading zeros like "007" (guide does not say; I accept it), and
  whether `if` can be used as an argument expression (it worked).
- Minor: the guide does not say that `.context(...)` on env.get failure is needed to name the variable; the runtime message already names it.
