# Task 10 And `import`: One File, Or A Module That The Task Provides

Status: written on 2026-12-12 for the maintainer, who chose way 1 on the
same day (D-61). This file is kept as the record of that decision, and the
text below reads as it did before the choice. The sketch that it names is
now `solution.muga`.

## The Question

SPEC.md section 1 says that a program is a directory of files, and that
`import name` loads `name.muga` (D-14). The implementation has no `import`:
it answers `import config` with "this version of muga does not support
`import` yet".

The nine reference solutions that run are one file each. The longest has
127 lines of code. The sketch of task 10 is one file of 76 lines of code.
So no task needs `import`, and D-24 says that what no task needs is not
part of v1.

PLAN.md gave the third batch "a module that the task provides", so that
`import` would have a task. That would be a need that the statement
creates. Whether to create it is the maintainer's call.

## Way 1: One File, And Modules After v1

Task 10 stays as it is written:
[../10-fetch-json.md](../10-fetch-json.md) and its sketch, which is now
[solution.muga](./solution.muga). The sketch becomes `solution.muga`
unchanged.

What is left to do for task 10: the checks in `tests/e2e/tasks.rs`, a part
of the guide that shows `commands.run` together with `json.parse`, and the
documents. Nothing in `src/` changes.

What leaves SPEC.md for v1:

- Section 1: "a program is a directory of `.muga` files", the example with
  `import config`, the rule for `import name`, the rule about visibility,
  and the rule about an import cycle. Section 1 then says that a program of
  v1 is one file.
- The part of D-32 about imported modules. The rule itself stays: `json`
  still shares the namespace of the lowercase names.
- O-21, modules in subdirectories, and the part of O-10 about calls across
  modules. Both move to "after v1".

What stays:

- D-14 stays the design for the time when modules come, as D-21 stays for
  variants that hold data (D-57).
- `import json` stays an error that says a standard module needs no import
  (D-36).
- `import config` stays a compile error that says "not supported yet". Its
  fix can say that a program of this version is one file.
- `muga check <dir>` already checks each file on its own.
- `test` blocks stand in the file that they test, so `muga test` (step 7)
  needs no modules.

What v1 then cannot do: a tool cannot be split into files, and two tools
cannot share code. The alternatives of D-14 name the cost: "tools past a
few hundred lines get hard to write". No task is that long.

## Way 2: The Task Provides A Module

The task directory gets a file that the agent must not change, for example
`report.muga`:

```text
record Issue {
  number: Int,
  title: String,
  state: String,
  login: String,
  labels: List[String],
}

fn line(issue: Issue): String { ... }
```

How the statement changes:

- It no longer gives the form of a line. It says that `report.muga` stands
  beside the solution, and it lists what the module declares.
- It says: import the module with `import report`, build a `report.Issue`
  for each issue, and print `report.line(issue)`.
- The solution loses the record and the function `line`, which are 20 of
  its 76 lines. It gains `import report` and the qualified names.
- The checks put `report.muga` beside the program that they grade. The
  evaluation does the same for the program of an agent.

What must be built:

| Part | What it needs | Lines, not tests |
|---|---|---|
| Parser | `import name` before the other items. | about 40 |
| Loading | Read `name.muga` beside the entry file, also for the modules of a module. Report a file that is missing, and a cycle. | about 120 |
| Diagnostics | A place in a diagnostic names its file. Today a place is a span in the one file. | about 150 |
| Checker | A namespace for each module. Calls and types with a module in front. The rule that a local cannot take the name of a module (D-32). An import that is never used. | 300 to 500 |
| Evaluator | The functions and records of every module in one program. | about 80 |
| Guide | A part about modules, with a program of two files. `tests/e2e/guide.rs` checks one file at a time today. | — |

That is 700 to 1,000 lines that are not tests, and about 500 lines of
tests. `src/` has about 10,400 lines that are not tests. For comparison,
the second batch added about 1,200 for `enum`, `match`, and four
operations.

It also raises questions that SPEC.md does not answer. Each needs a default
and a decision:

- How a signature names a type of another module, and how a record of
  another module is built: `report.Issue`, and `report.Issue { ... }`?
- How a variant of an enum of another module is written. D-29 says that a
  variant is never qualified, and that its name is unique within a module.
- Whether an import that is never used is an error, as an unused name is
  (D-43).
- What `muga check <dir>` says about a file that is a module and has no
  `main`.
- O-21 and O-10, which have defaults.

## Comparison

| | Way 1: one file | Way 2: a provided module |
|---|---|---|
| A task needs it | No task needs `import`. | Task 10 needs it because its statement says so. |
| `src/`, not tests | no change | 700 to 1,000 lines more |
| New questions | none | four, and O-10 and O-21 |
| What a reviewer reads | one file | two files, and the names with a module in front |
| What v1 has at the end | programs of one file | programs of several files, tried by one task |
| Step 7 and step 8 | start after task 10 | start after `import` |

How someone from another language could misread each:

- Way 1: someone writes `import config`, or `from config import load`, and
  gets a compile error that says what this version has. That is loud.
- Way 2: someone expects `import report` to bring `Issue` and `line` into
  scope without the module in front, or expects a name that starts with `_`
  to be private. The first is a compile error. The second is quiet: every
  top-level item is visible (D-14).

## Recommendation

Way 1: task 10 is one file, and modules come after v1.

- No task needs `import`. D-24 was written for this case, and D-57 has just
  applied it to variants that hold data.
- `import` would be the largest piece that is left. It brings four
  questions that no program of the suite answers, so their defaults would
  rest on one small example that was made for the purpose.
- One file is what a person reviews most easily, and the tasks are small.
- The size is not the reason. `src/` would stay inside the guardrail of
  VISION.md either way.

What speaks for way 2: v1 would ship D-14 as a tried feature. A person who
starts a larger tool in v1 has no way to split it, and adding modules later
changes how programs are laid out.

If the maintainer chooses way 1, the record is one decision in the form of
D-57: a program of v1 is one file, and D-14 stays the design for later.
SPEC.md section 1 is rewritten in the same change.
