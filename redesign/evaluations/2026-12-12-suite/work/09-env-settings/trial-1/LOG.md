# Log

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); runs with all five `--env` flags
for defaults, prod/65535/false, `Prod`, `APP_NAME=`, workers 65, port ` 80`, `TRUE`, test/64; and a run
with only `--env APP_NAME`.

Errors printed by muga:
1. My own mistake: I passed the flags through an unquoted zsh variable, so they arrived as one argument:
```
muga: `run` has no option `--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`; the grants are `--read <path>`, `--write <path>`, `--exec <program>`, and `--env <NAME>`
```
   Clear; a shell problem on my side, not a program change. (Told me what to do.)
2. Missing grant (intended test), exit 1:
```
error: cannot read the environment variable `APP_PORT`: no `--env` grant names it; `--env APP_PORT` would allow it
  kind: PermissionDenied
```
   Told me what to do; behaviour is what the task wants.

All other runs gave the expected output / messages on stderr with exit 1 and empty stdout. No fixes needed.

## Guide feedback
- Nothing was missing. The notes on `env.get` (Result of Option, `Some("")` for empty) and on enums not being comparable with `==` (so I kept mode as a String) were exactly what I needed.
- Minor guess: whether `to_int` accepts leading zeros such as `0080` or `-0`; the guide does not say (I assumed digits-only is fine).
- Minor: it is not stated that an Err message printed by the runtime is prefixed with `error: `; harmless.
