# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output, passed first time), then several `./bin/muga run solution.muga --env ...` runs with different variables.

Errors printed by muga: none from the program itself. My first test runs used a zsh variable holding all flags, which was passed as one argument; muga printed this (my mistake, not a language problem):
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
Message was clear (told me what the flags are). Reran with flags written out.

Run-time errors seen as expected during testing (exit 1):
```
error: APP_WORKERS: `65` is not from 1 to 64
error: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
Both were my intended behaviour; the second message was clear.

Tested: defaults, prod defaults, empty APP_NAME, bad port 0, `Prod`, `TRUE`, workers 64 in test mode, missing grant. All correct. No fixes needed.

## Guide feedback
- Nothing blocking. The guide covered env.get, `?`, Option.or, match, and if-as-argument.
- Slightly unclear: whether `APP_PORT=007` should print `7` (to_int accepts leading zeros) or be rejected; task says "decimal digits" so I accepted it and print the number.
- Not stated explicitly: `match` on an Option inside a function returning Result as the last expression with nested block arms works; I assumed it from the text and it worked.
