# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output), then `muga run` with the five --env flags and various APP_* values (defaults, prod, " 80", empty name, Prod, 65 workers, TRUE, port 0, ungranted variable, boundary values).

Errors printed by muga: none from the program itself. One run of mine hit this because of my own zsh quoting (I put the flags in an unsplit variable); not a language error:
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
Message was clear (told me what was wrong). Ungranted variable run gave (as expected, exit 1):
```
error: cannot read APP_PORT
  caused by: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
Clear. All outputs matched the task; exit codes 0/1 as required, stdout empty on errors (lines are printed only at the end). Fixes used: 0.

## Guide feedback
- Nothing blocking. The env section ("a variable with a default is read as `env.get("HOME")?.or("/")`") and the `match` / `return` in arms were enough.
- Small guesses: whether `to_int` accepts leading zeros like "080" (I accept it); whether `return` is allowed inside a match arm block in a let-expression (it worked; the guide says only that arms ending in return fit).
- Unclear: that `if` expressions can be passed directly as a function argument (it worked).
