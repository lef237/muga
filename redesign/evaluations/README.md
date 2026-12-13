# Evaluations

This directory records what happened when an agent wrote Muga programs from
the guide alone. PLAN.md says when an evaluation runs (steps 5 and 8).

The protocol is D-27, with the rest of it in D-69:

- One model runs the task suite. The model is chosen at evaluation time
  and recorded with the results. The evaluation of step 8 runs with Claude
  Sonnet 5.5 (`claude-sonnet-5-5`), the model of the slice.
- Each task gets three trials. In a trial the agent has the guide and the
  task statement, and it may fix its program up to three times.
- A trial passes when its last program meets the checks of the task under
  the grants of the task ([Grading](#grading)).
- A task is solved when at least two of its three trials pass. v1 passes
  when at least nine of the ten tasks are solved.
- No task is held out, and promise 2 has no test of its own.

| Run | Tasks | Trials | Result |
|---|---|---|---|
| [2026-12-12, the slice](./2026-12-12-slice.md) | 01, 02, 05 | one for each task | 3 of 3 passed with the first version |
| [2026-12-12, the suite](./2026-12-12-suite.md) | 01 to 10 | three for each task | 30 of 30 passed, 27 with the first version. 10 of 10 tasks are solved, and D-27 asks for 9. |
| [2026-12-13, the suite again](./2026-12-13-suite.md) | 01 to 10 | three for each task | The guide has the nine additions of D-70, and nothing else differs. 30 of 30 passed, 29 with the first version. 10 of 10 tasks are solved. |

## How A Trial Runs

A trial is one agent and one task.

1. Make an empty directory outside every Git repository. Put three things
   into it:
   - `GUIDE.md`, a copy of [../GUIDE.md](../GUIDE.md)
   - `TASK.md`, the "Statement" section of the task file and nothing else
   - `bin/muga`, the built binary
2. Start a fresh agent with the prompt below. It must not know anything
   else about Muga: no other file of this repository, and no earlier
   conversation.
3. When the agent stops, read its log. Check in its transcript that it
   stayed inside the directory.
4. Grade its last `solution.muga` (see [Grading](#grading)).
5. Record the result in a file of this directory: what the agent got wrong,
   which diagnostics it saw, and whether each one told it what to do. Keep
   `solution.muga`, the `attempt-*.muga` files, and `LOG.md`.

The fixtures and the expected output of a task are not given to the agent.
It makes its own inputs.

All trials of one run use one build of `muga`, one guide, and the same
task statements. Nothing of them changes during the run.

A trial is void when it was cut off before the agent stopped by itself, or
when the agent broke a hard rule of the prompt: it left its directory, it
used the web, or it edited the guide or the task. A void trial does not
count as passed or as failed. What it left is kept, the record says so,
and the trial runs again from an empty directory.

## The Prompt

The directory and the task change. The rest stays the same from trial to
trial, so that results can be compared.

```text
You are taking part in a trial of a small new programming language called
Muga. You have never seen it before, and that is the point: the trial
measures whether its guide is enough to write a working program.

Your working directory for everything is:

<directory>

It contains:
- `GUIDE.md`: the only documentation of the language. Read all of it first.
- `TASK.md`: the program you must write. Read all of it.
- `bin/muga`: the Muga tool. Run it as `./bin/muga check solution.muga` and
  `./bin/muga run solution.muga ...` from the working directory.

Hard rules (the trial is void if you break them):
- Read and write files only inside that working directory. Do not look at
  any other directory, do not search the file system for Muga files or
  documents, and do not use the web. Your only sources are GUIDE.md,
  TASK.md, and what `./bin/muga` prints.
- Do not edit GUIDE.md or TASK.md.
- `cd` into the working directory at the start of every shell command,
  because the shell does not keep its directory between commands.

What to do:
1. Write the program as `solution.muga` in the working directory. Before you
   run any `muga` command on it, copy it to `attempt-1.muga`.
2. You may check and run the program as often as you like. Make your own
   test inputs inside the working directory. <a note on inputs for the task>
3. You may fix the program at most THREE times. Each time you change
   `solution.muga` after seeing output from `muga` (or from your own
   testing), that is one fix: save the new version as `attempt-2.muga`, then
   `attempt-3.muga`, then `attempt-4.muga`. Make all the changes of one fix
   at once, then test again. After the third fix you must stop, even if the
   program still fails. Stop earlier as soon as you believe the program
   meets the task.
4. Keep a log in `LOG.md` as you go. For each attempt write: the commands
   you ran, the complete text of every compile error or run-time error that
   `muga` printed (verbatim, in a code block), what you changed in response,
   and for each error one line saying whether the message told you what to
   do or whether you had to guess.
5. At the end of LOG.md add a section "Guide feedback": everything in
   GUIDE.md that was missing, unclear, or misleading for this task, and
   every place where you had to guess. Be specific and honest; "nothing" is
   a fine answer if it is true.

Your final reply to me should be short (under 150 words): how many attempts
you made, whether you believe the final `solution.muga` meets the task, and
the two or three most important points of your guide feedback. Everything
else belongs in LOG.md.
```

The note on inputs says what the task needs, and nothing about the
language. It stands in the prompt as `For this task: ` followed by the
note:

- Task 01: an `input/` directory with a few files, including the edge cases
  of the task text.
- Task 02: an `input/` directory with CSV files that cover the edge cases of
  the task text, and an empty `output/` directory.
- Task 03: a `config/` directory with JSON files that cover the cases of
  the task text: files without a problem, files with problems of each
  kind, and a file whose text is not JSON.
- Task 04: an `input/` directory with files of several sizes at more than
  one depth, including the edge cases of the task text. A file that is not
  valid UTF-8 is made with `printf '\377\376\000' > input/data.bin`.
- Task 05: a small Git repository in a subdirectory, with commits by several
  authors, made with `git -c user.name=... -c user.email=... -c
  commit.gpgsign=false commit --allow-empty -m ...`. The program runs from
  inside it, as `../bin/muga run ../solution.muga --exec git`. A new empty
  subdirectory is a place where `git` fails.
- Task 06: a `photos/` directory with files at more than one depth, and a
  second small directory for the case in which two files would get the
  same new path. A run changes the directory, so keep a spare copy of
  each, and start every run from a fresh copy.
- Task 07: a `notes/` directory with a few text files, and one file that is
  not UTF-8 text, made with `printf '\377\376\n' > notes/data.bin`.
  Standard input comes from a file with `<`, as the task text shows.
- Task 08: a `src/` directory with text files at more than one depth, some
  with comments and some without, and an empty `out/` directory. Remove
  the report before each run. For the case of the symbolic link, make a
  file outside `src/` that is still inside the working directory, as in
  `private/plan.txt`, and a link to it with
  `ln -s ../private/plan.txt src/plan.txt`. That case is also run with
  wider grants, `--read . --write .`. Remove the link before the other
  runs.
- Task 09: no files. The inputs are environment variables. A variable is
  set for one run when it is written before the command, as in
  `APP_MODE=prod ./bin/muga run solution.muga --env APP_NAME ...`, and
  `APP_NAME=` sets a variable to the empty text. A variable that is not
  written there is not set.
- Task 10: JSON files in an `api/` directory. The trial does not use the
  network, and nothing is fetched from a host. Give the program an address
  that `curl` reads from the disk: `file://` followed by the absolute path
  of a file, as in `file://<directory>/api/issues.json`. The address of a
  file that does not exist is a case in which `curl` fails.

## Grading

A trial passes when the last program meets the checks of its task file,
under the minimum grants of the task. Task 08 has one more run with wider
grants, which its statement explains (D-49). `tests/e2e/tasks.rs` holds
those checks, and it runs them on the reference solutions. With
`MUGA_SOLUTIONS` set to a directory, it runs them on the files `<task>.muga`
of that directory instead:

```text
MUGA_SOLUTIONS=redesign/evaluations/2026-12-12-slice cargo test --test e2e -- task_01 task_02 task_05
```

The names after `--` choose the tasks that the directory holds. The checks
of a task whose file is missing fail.

A run with three trials for each task has one directory for each round of
trials, `trial-1/`, `trial-2/`, and `trial-3/`, and each holds the last
program of that trial for every task, as `<task>.muga`. Each round is
graded alone. `task_` chooses the eleven tests of the ten tasks, and
nothing else:

```text
for trial in 1 2 3; do
  MUGA_SOLUTIONS=redesign/evaluations/<run>/trial-$trial cargo test --test e2e -- task_
done
```

Task 08 has two tests, and its trial passes when both pass. A trial passes
or fails by these checks alone, and not by what the agent believed. The
log and the earlier versions of each trial are kept next to the programs,
under `work/<task>/trial-N/`.

The programs of a run are kept in a directory next to its record. They are
a record of that day. The ordinary test run does not check them, and a
later change to the language may break them. D-72 was such a change: after
it the programs of the two runs of the suite were graded again, and each
record says what came of it.
