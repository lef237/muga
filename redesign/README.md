# Muga Redesign

Status: released. The redesign started on 2026-10-22, and its first release
is version 0.7.0, under the tag `v0.7.0` (D-74).

Muga was redesigned from scratch. This directory is the single source of
truth for the new language and for handing work over between machines, people,
and coding agents.

The legacy implementation (the `v0.6.x` line) is on the `legacy` branch and
under the `v0.6.0` tag. It was removed from `main` in the replacement step of
[PLAN.md](./PLAN.md). The new implementation in `src/` runs all ten tasks:
the three-task slice (D-28), and the three batches of the other seven. It
also has `muga test`, which runs the `test` blocks of a file. An agent that
was given only the guide solved all ten tasks in each of two runs, which is
the definition of done for v1 (D-24, D-27).

## Start Here

Read these documents in order:

1. [VISION.md](./VISION.md): why the redesign exists, the three promises, what
   v1 leaves out, and when v1 is done.
2. [DECISIONS.md](./DECISIONS.md): every settled design decision, with the
   alternatives considered and the reasons.
3. [SPEC.md](./SPEC.md): the language and tool specification draft assembled
   from those decisions, including the open questions.
4. [PLAN.md](./PLAN.md): the work order and the resume cursor that names the
   next task.
5. [DEFAULTS.md](./DEFAULTS.md): a proposed default for every question that
   is still open, and a list of the defaults that became decisions.
6. [tasks/README.md](./tasks/README.md): the v1 task suite, the standard
   library operations it uses, and what writing the reference solutions
   showed.
7. [GUIDE.md](./GUIDE.md): what an agent gets to write Muga. It covers what
   the implementation runs today.
8. [evaluations/README.md](./evaluations/README.md): how an agent is tried
   on the tasks with the guide alone, and what each run showed.

## Rules For Continuing The Work

- Start each session by reading the resume cursor in PLAN.md. End each session
  by updating it, so the next person or agent can continue without context
  from earlier conversations.
- Treat DECISIONS.md as settled. Do not reopen a decision without explicit
  maintainer approval. Record an approved change as a new entry that
  supersedes the old one instead of rewriting the old entry.
- When the specification needs a choice that DECISIONS.md does not cover, add
  it to the open questions in SPEC.md, and propose a default for it in
  DEFAULTS.md. The maintainer reviews the defaults in batches (D-28). A
  default is not settled until the maintainer accepts it. For a question
  with a real trade-off:
  - Offer two to four concrete options with short examples.
  - Recommend one option and give the reason.
  - For keyword and syntax choices, show how people coming from other
    languages could misread each option. Prefer options where a misreading
    fails as a compile error with a suggested fix over options where it
    silently changes meaning (see D-17).
- Do not continue work from the ROADMAP.md, LANGUAGE.md, or `spec/` directory
  of the `legacy` branch. They describe the legacy implementation.
- Keep these documents in English, like the rest of the repository.
- Do not name other languages as rivals or as cautionary examples, for
  example "faster than X" or "X had this vulnerability". State goals and
  lessons in general terms. Neutral design comparisons, such as "as in early
  Go" or the keyword table in D-17, are fine.
- Commit messages use short imperative English subject lines, matching the
  existing history. Do not add `Co-Authored-By` trailers.
- Pull request descriptions must not include generated-by or tool attribution
  footers.
- `AGENTS.md` is intentionally gitignored for local agent instructions. Local
  agent configuration should point to this directory rather than duplicate
  these rules.
