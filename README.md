# Muga

"Muga（無我）" is a Japanese term meaning "selflessness" or "transcendence of self," referring to a state of being beyond personal limitations or free from self-centered thinking.

Muga is a small language that AI agents write, people review, and the machine
keeps safe. It is meant for command-line and automation tools.

## Project Status

Muga is being rebuilt from a new design. **Nothing runs yet.** The `muga`
command on this branch only answers `--help` and `--version`.

- The design lives in [redesign/](./redesign/README.md). Start there.
- [redesign/PLAN.md](./redesign/PLAN.md) names the current step.
- The earlier implementation, the `v0.6.x` line, is on the
  [`legacy` branch](https://github.com/lef237/muga/tree/legacy) and under the
  `v0.6.0` tag. `cargo install muga` still installs that version.

## The Three Promises

1. **One way to write it.** Each operation has one spelling. Other spellings
   are rejected with a diagnostic that shows the Muga spelling.
2. **The signature tells you what it does.** Parameters, return type, failure,
   and authority (files, commands, environment) all appear in a function's
   signature.
3. **Only the authority you grant.** A program can touch files, run commands,
   or read the environment only through capability values that `main`
   receives, and `main` receives only what the person running it grants on
   the command line.

[redesign/VISION.md](./redesign/VISION.md) explains them, and what version 1
leaves out.

## What A Program Will Look Like

This is a reference solution from the task suite. It counts the lines and
words of every file under a directory.

```muga
fn main(files: ReadFiles, args: Args, out: Stdout): Result[Unit] {
  let dir = args.list().get(0).or_err("usage: solution <directory>")?
  let mut total_lines = 0
  let mut total_words = 0
  for path in files.walk(dir)? {
    let text = files.read(path)?
    let lines = text.lines().len()
    let words = text.words().len()
    out.println("${lines} ${words} ${path}")
    total_lines = total_lines + lines
    total_words = total_words + words
  }
  out.println("${total_lines} ${total_words} total")
  Ok(unit)
}
```

It will be run with only the authority it needs:

```text
muga run solution.muga --read input/ -- input
```

## Repository Map

- [redesign/](./redesign/README.md): the vision, the decisions, the
  specification draft, the plan, and the task suite that defines when version
  1 is done.
- `src/` and `tests/`: the new implementation. It is a skeleton for now.
- [scripts/](./scripts/README.md): helper scripts, including the release gate
  that CI runs.
- [RELEASING.md](./RELEASING.md): the versioning policy and the release
  process.

## Development

Run the tests:

```bash
cargo test --locked
```

Run the local quality gate, which is also what CI runs:

```bash
scripts/release-gate.sh
```
