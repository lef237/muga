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
   which diagnostics it saw, and whether each one told it what to do.

The fixtures and the expected output of a task are not given to the agent.
It makes its own inputs.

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

The note on inputs says what the task needs, and nothing about the language:

- Task 01: an `input/` directory with a few files, including the edge cases
  of the task text.
- Task 02: an `input/` directory with CSV files that cover the edge cases of
  the task text, and an empty `output/` directory.
- Task 05: a small Git repository in a subdirectory, with commits by several
  authors, made with `git -c user.name=... -c user.email=... -c
  commit.gpgsign=false commit --allow-empty -m ...`. The program runs from
  inside it, as `../bin/muga run ../solution.muga --exec git`. A new empty
  subdirectory is a place where `git` fails.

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

The programs of a run are kept in a directory next to its record. They are
a record of that day. The ordinary test run does not check them, and a
later change to the language may break them.
