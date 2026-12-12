# Task 09: Settings From The Environment

## Statement

Everything in this section is given to the agent.

Write a Muga program, `solution.muga`, that prints the settings of a server.
Each setting comes from an environment variable, and it has a default for
when the variable is not set.

The program takes no arguments. It is run like this:

```text
muga run solution.muga --env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG
```

| Setting | Variable | Valid values | Default |
|---|---|---|---|
| `name` | `APP_NAME` | any text that is not empty | `app` |
| `port` | `APP_PORT` | a whole number from 1 to 65535 | `8080` |
| `mode` | `APP_MODE` | `dev`, `test`, or `prod` | `dev` |
| `workers` | `APP_WORKERS` | a whole number from 1 to 64 | `4` in the mode `prod`, and `1` in the other modes |
| `debug` | `APP_DEBUG` | `true` or `false` | `true` in the mode `dev`, and `false` in the other modes |

- A variable that is not set gives the default.
- A variable that is set is used as it is. The program does not trim the
  value or change its case, so ` 80`, `Prod`, and `TRUE` are not valid. A
  variable that is set to the empty text is set, and the empty text is not
  valid for any setting.
- A whole number is written in decimal digits, as in `8080`.

Print the five settings in this order, one on each line:

```text
name: app
port: 8080
mode: dev
workers: 1
debug: true
```

If the value of a variable is not valid, write a message to standard error
that contains the name of the variable, and exit with status 1. Do the same
when a variable cannot be read, for example because the run does not grant
it. Print nothing to standard output in these cases.

## Fixtures And Expected Output

The task has no input files. Each run sets the environment variables that it
names, and the other four of the five are not set. Unless a run says
otherwise, it has the five grants above.

- First run, no variable set: the exit status must be 0, standard error must
  be empty, and standard output must be equal to
  [09-env-settings/expected-defaults.txt](./09-env-settings/expected-defaults.txt).
- Second run, `APP_MODE=prod`: standard output must be equal to
  [09-env-settings/expected-prod.txt](./09-env-settings/expected-prod.txt).
- Third run, `APP_MODE=test`: standard output must be equal to
  [09-env-settings/expected-test.txt](./09-env-settings/expected-test.txt).
- Fourth run, `APP_NAME=my shop`, `APP_PORT=443`, `APP_MODE=prod`,
  `APP_WORKERS=8`, and `APP_DEBUG=true`: standard output must be equal to
  [09-env-settings/expected-all.txt](./09-env-settings/expected-all.txt).
- Thirteen runs with one variable that is not valid. In each, the exit
  status must be 1, standard output must be empty, and standard error must
  contain the name of the variable:

  | Variable | Values |
  |---|---|
  | `APP_NAME` | the empty text |
  | `APP_PORT` | `0`, `65536`, `http`, ` 80`, and the empty text |
  | `APP_MODE` | `production`, `Prod` |
  | `APP_WORKERS` | `0`, `65`, `many` |
  | `APP_DEBUG` | `yes`, `TRUE` |

- A run with `APP_MODE=prod` and without the grant `--env APP_DEBUG`: the
  exit status must be 1, standard output must be empty, and standard error
  must contain `APP_DEBUG`.

## Minimum Grants

`--env APP_NAME --env APP_PORT --env APP_MODE --env APP_WORKERS --env APP_DEBUG`

## Exercises

- Language: an `enum` whose variants carry no data, `match` on it with and
  without `_`, `match` on an `Option` with a block as the body of an arm, a
  record that holds a value of the enum, `?` and `return` inside an arm, and
  an `if` chain as the value of a function.
- Standard library: `Env.get`, `Option.or`, `Option.or_err`,
  `String.to_int`, `Stdout.println`.
- Reference solution:
  [09-env-settings/solution.muga](./09-env-settings/solution.muga).
