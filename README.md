# Muga

"Muga（無我）" is a Japanese term meaning "selflessness" or "transcendence of self," referring to a state of being beyond personal limitations or free from self-centered thinking.

Muga is a small language that AI agents write, people review, and the machine
keeps safe. It is meant for command-line and automation tools.

## Project Status

Version 0.7.0 is the first release of a new design, which replaces the
earlier implementation. It is another language than the one of `0.6.0`: a
program that was written for `0.6.0` is not a program of this version.

The release holds what a suite of ten tasks needs, and nothing more. An AI
agent that was given only the guide solved all ten, in each of two runs
([redesign/evaluations/](./redesign/evaluations/README.md)).

- `muga run` and `muga check` work for the part of the language that the
  tasks need: counting lines and words, converting CSV to JSON, checking a
  JSON configuration file, listing the largest files, summarizing a git
  log, renaming files, searching files and standard input, collecting
  `TODO` comments, reading settings from the environment, and fetching
  JSON with `curl`.
- `muga test` runs the `test` blocks of a file, with fakes in place of
  files, commands, and the environment.
- What no task uses is not in this release, and neither is `muga fmt`.
  [redesign/SPEC.md](./redesign/SPEC.md) lists these parts under
  "After v1".

The design documents call the scope of this release "v1". That is not the
version number `1.0.0`: Muga is in the `0.x` series, and the language, the
standard library, and the tools may still change
([RELEASING.md](./RELEASING.md)).

- The design lives in [redesign/](./redesign/README.md). Start there.
- [redesign/PLAN.md](./redesign/PLAN.md) names the current step.
- The earlier implementation, the `v0.6.x` line, is on the
  [`legacy` branch](https://github.com/lef237/muga/tree/legacy) and under the
  `v0.6.0` tag. `cargo install muga --version 0.6.0` installs it.

## Install

Muga is published to crates.io as `muga`. It needs Rust 1.95 or later.

```bash
cargo install muga
```

`muga --version` then prints `muga 0.7.0`.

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

## What A Program Looks Like

This is the program of a reference solution from the task suite. It counts
the lines and words of every file under a directory.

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

It is run with only the authority it needs:

```text
muga run solution.muga --read input/ -- input
```

Without `--read`, the program does not start, and `muga` lists what `main`
asks for. With `--read input/`, an attempt to read a file outside `input/`
fails.

A test stands in the same file, and gives `main` fakes in place of the
files and the output. `muga test solution.muga` runs it, and it touches no
real file:

```muga
test "counts the lines and words of each file, and the total" {
  let files = fake.read_files({
    "notes/a.txt": "one two\nthree\n",
    "notes/sub/b.txt": "four\n",
  })
  let out = fake.stdout()
  main(files, fake.args(["notes"]), out)?
  assert_eq(fake.printed(out), "2 3 notes/a.txt\n1 1 notes/sub/b.txt\n3 4 total\n")
}
```

## Repository Map

- [redesign/](./redesign/README.md): the vision, the decisions, the
  specification draft, the plan, and the task suite that defines when version
  1 is done. [redesign/GUIDE.md](./redesign/GUIDE.md) is the short guide
  that an agent writes Muga from.
- `src/` and `tests/`: the implementation. `tests/e2e/` runs the
  reference solutions of the task suite, and programs that try to go beyond
  their grants.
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
