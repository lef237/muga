# Muga Redesign Decisions

Status: settled. The maintainer made each decision one question at a time.
Do not reopen a decision without explicit maintainer approval. Record an
approved change as a new entry that supersedes the old one.

Decision dates: D-01 to D-16 on 2026-10-22, D-17 to D-25 on 2026-10-23, D-26
to D-44 on 2026-12-11, D-45 to D-69 on 2026-12-12, D-70 to D-74 on
2026-12-13.

D-36 to D-40 record defaults that the maintainer accepted as one batch
(D-28). Each of them covers several open questions.

D-41 to D-44 record the defaults for the eight questions that the
implementation of the slice raised (O-46 to O-53). The maintainer accepted
them as a second batch, each as it was proposed.

D-45 to D-49 record the defaults for the six questions that the first batch
of PLAN.md step 6 needed: O-1 in part, O-9, and O-54 to O-57. The
implementation of tasks 04, 06, and 08 followed them, and the maintainer
accepted them as a third batch, each as it was proposed. D-50 changes one
line of D-38.

D-51 to D-55 record the defaults for the six questions that the second
batch of PLAN.md step 6 needed: O-1 in part, O-24, O-39 in part, and O-58 to
O-60. The implementation of tasks 07 and 09 followed them, and the
maintainer accepted them as a fourth batch, each as it was proposed.

D-56 and D-57 open the third batch. The maintainer chose the type of a JSON
value (O-61) from two sketches of task 03, before anything was implemented.

D-58 to D-60 record the defaults for the three questions that the
implementation of task 03 raised (O-62 to O-64). The implementation followed
them, and the maintainer accepted them as a fifth batch, each as it was
proposed. D-61 settles O-65. The maintainer chose it from a sketch of task
10 and a comparison of two ways to finish the task.

D-62 closes step 6 of PLAN.md. With the ten tasks written, the maintainer
accepted a proposal for what no task uses, as it was proposed.

D-63 to D-66 record the defaults for the five questions of `muga test`,
which is the first part of step 7 of PLAN.md: O-20 and O-37, which waited
for it (D-62), and O-66 to O-68, which came up while it was built. The
implementation followed them, and the maintainer accepted them as a sixth
batch, each as it was proposed.

D-67 closes step 7 of PLAN.md. It answers the question that D-62 left for
that step: whether v1 needs `muga fmt`.

D-68 records the default for the question that the review of `muga test`
left: what `muga check` and `muga run` print of a character that steers a
terminal (O-69). The implementation followed it, and the maintainer
accepted it as it was proposed.

D-69 opens step 8 of PLAN.md. It settles what D-27 left of the evaluation
protocol (O-26), before the first trial. The maintainer accepted the
default as it was proposed, and chose the model.

D-70 and D-71 answer the proposal that the record of the first run of the
evaluation ends with
([evaluations/2026-12-12-suite.md](./evaluations/2026-12-12-suite.md)).
The maintainer accepted its nine additions to the guide and its two
defaults for the language. For one question the maintainer chose the
other option: the suite runs again on the changed guide.

D-72 settles O-27, which D-62 left to the maintainer for the time before
the release. The maintainer decided it after the two runs of the
evaluation, and chose the option that was not the default: a record field
holds no capability. It changes one line of D-25.

D-73 records the defaults for the two questions that the implementation
of D-72 raised and followed: a capability inside the type of a field
(O-70), and a record that only a test builds (O-71). The maintainer
accepted both, each as it was proposed.

D-74 settles O-19, which D-62 left to the maintainer for the release: the
version number of the first release of the redesign. It is the last
question that waited before the release, and it changes nothing in the
language.

## D-01: Safety Is The Top Priority

- **Decision:** The promise kept above all others is that code written by AI
  can be reviewed and then run safely with narrowed authority. Speed only
  needs to match a scripting language.
- **Alternatives:**
  - Top-tier native performance: the legacy direction. It makes a native backend a v1
    prerequisite, which was the biggest reason the legacy project was hard to
    finish.
  - AI authoring accuracy above all: rejects any mechanism that adds
    ceremony, including capability parameters.
  - Learnability for beginners: puts both safety and speed second.
- **Why:** Safety gives the narrowest scope that can be finished, and it
  matches the lesson about runtime memory safety in VISION.md.
- **Consequence:** A native backend is outside v1.

## D-02: Use Case Is CLI And Automation Tools

- **Decision:** v1 targets small to medium tools that work with files, JSON,
  external commands, standard input and output, and environment variables.
- **Alternatives:**
  - An embeddable host language (minimal core, but nothing works standalone).
  - Web API servers (needs networking, concurrency, and performance from day
    one).
  - Pure data transformation like jq or CUE (too narrow).
- **Why:** The most common case where AI writes code that a person runs on
  their own machine. Capabilities matter most here, and concurrency is not
  needed.

## D-03: Authority Is Passed As Capability Values

- **Decision:** `main` receives capabilities as parameters. Any function that
  performs I/O takes a capability as a parameter. A capability can be
  narrowed before it is passed, for example `files.only("data/")`.
- **Alternatives:**
  - Effect annotations such as `fn f() uses Fs`: needs an effect type system,
    and makes it hard to narrow authority to a path.
  - Runtime flags only: signatures would not show authority, which breaks
    promise 2.
- **Why:** Capabilities are ordinary values and types, so no new type-system
  machinery is needed. Narrowing is a plain function call. Tests can pass
  fake capabilities (D-16).

```muga
fn load(files: ReadFiles, path: String): Result[Config] {
  let text = files.read(path)?
  json.decode[Config](text)
}

fn main(files: ReadFiles, out: Stdout): Result[Unit] {
  let config = load(files.only("data/"), "data/config.json")?
  out.println(config.name)
  ok(unit)
}
```

## D-04: Grants Come From Run-Time Flags

- **Decision:** The parameters of `main` are the request. The person running
  the program grants scopes with flags such as `--read data/` and
  `--exec git`. If a grant is missing, the program does not start, and the
  error lists the needed flags. Standard input, output, and error, and the
  program arguments, are always granted.
- **Alternatives:**
  - Permissions in a project configuration file: reviewable, but needs a
    configuration file specification.
  - Interactive prompts: poor fit for CI and coding agents.
  - Automatically granting whatever `main` declares: safety would rest only
    on someone reading `main`.
- **Why:** No configuration file and a small implementation.

```text
$ muga run tool.muga
error: main in tool.muga requires these capabilities:
  files: ReadFiles   --read <path>
  git:   Command     --exec git

$ muga run tool.muga --read data/ --exec git
```

## D-05: No Networking In v1

- **Decision:** No network capability or HTTP library. When HTTP is needed,
  run an external command such as `curl` through `--exec curl`.
- **Alternatives:** An HTTP client with per-host grants (needs a TLS
  dependency and more code). An HTTP client and server (needs concurrency).
- **Why:** Keeps the implementation free of external crates.

## D-06: Generic Functions Only

- **Decision:** Users can write functions with type parameters, such as
  `fn first[T](items: List[T]): Option[T]`. There are no constraints or
  traits. User-defined records and enums cannot have type parameters.
- **Alternatives:** Generic functions and generic types. Built-in generics
  only, as in early Go.
- **Why:** The type checker needs generic functions internally anyway (for
  `map`, `filter`, and similar). Exposing them adds little. Generic types
  would add more types and more kinds of type errors.

## D-07: Value Semantics With Reassignable Mutable Bindings

- **Decision:** All values are immutable. Updating a value produces a new
  value, as in `names = names.push(x)` and `user.with(age: user.age + 1)`.
  Only bindings declared mutable can be reassigned (D-17).
- **Alternatives:**
  - In-place updates on mutable bindings, as with Swift structs: needs a
    "function that mutates its receiver" concept.
  - Fully immutable, as in Elm: procedural CLI code becomes awkward.
- **Why:** Values never alias, so a value passed to a function can never
  change behind the caller's back. Ordinary loops with accumulators still
  work.

## D-08: One Way To Write It, Enforced By The Grammar

- **Decision:** The grammar accepts exactly one spelling for each construct.
  Habits from other languages, such as `let x =` followed by reassignment,
  `null`, or a prefix `try`, are rejected with diagnostics that show the Muga
  spelling.
- **Alternatives:**
  - Accept several spellings and let the formatter or `lint --fix`
    canonicalize them (the legacy approach): both the grammar and the rewrite
    rules need maintenance.
  - Restrict the grammar and also reject any layout that differs from
    formatter output: tedious for hand editing.
- **Why:** The parser and formatter stay small. An AI agent fixes the code
  after one diagnostic.

## D-09: The Declaration Decides The Call Style

- **Decision:** A function whose first parameter is named `self` can only be
  called as `x.f(...)`. Every other function can only be called as `f(...)`.
  There is no inheritance and no dynamic dispatch.
- **Alternatives:**
  - Ordinary calls only: chains become deep nesting, and same-named
    functions need module qualification.
  - Dot calls only: produces unnatural forms like `1.max(2)` and
    `"hi".println()`.
- **Why:** Capability calls read naturally (`files.read(path)`). Names are
  distinguished by the type of `self`, so `files.read` and `stdin.read` do
  not clash. The result looks like methods in most languages.

```muga
fn is_adult(self: User): Bool {
  self.age >= 18
}

let adults = users.filter(fn(u) { u.is_adult() })
let big = max(1, 2)

is_adult(u)   // error: call it as u.is_adult()
```

## D-10: Bugs Stop The Program And Cannot Be Caught

- **Decision:** Out-of-range list access, integer overflow, division by zero,
  and other bugs stop the program immediately. The program prints the
  message, the location, and the call stack. Code has no way to catch this.
  The runtime performs cleanup.
- **Alternatives:**
  - No stopping at all, with every fallible operation returning `Option` or
    `Result`: indexing and arithmetic become heavy.
  - Stopping that callers can catch (`recover`): brings back the invisible
    control flow of exceptions.
- **Why:** A clean split. Expected failures are `Result` values, and bugs
  stop the program.

## D-11: Errors Propagate With Postfix `?`

- **Decision:** `expr?` returns the error from the enclosing function when
  `expr` is a failure.
- **Alternatives:** Prefix `try`, as in legacy Muga, Swift, and Zig. It is
  more visible in review, but chaining a call on its result needs
  parentheses or a temporary.
- **Why:** Chains with dot calls (D-09), as in `files.read(p)?.trim()`. AI
  agents write `?` naturally. The legacy roadmap even planned a diagnostic for
  agents that wrote postfix `?`.

## D-12: One Built-In `Error` Type

- **Decision:** `Result[T]` always fails with the built-in `Error`, which
  carries a message, a kind, and a chain of context. `?` works everywhere
  without conversion. Code that needs to branch on failure kinds returns its
  own enum instead of a `Result`.
- **Alternatives:** Arbitrary error types (`Result[T, E]`). Without traits
  there is no automatic error conversion, so `?` breaks whenever error types
  differ.
- **Why:** Enough for CLI tools, and similar to Rust's `anyhow`.

```muga
fn load(files: ReadFiles): Result[Config] {
  let text = files.read("config.json").context("cannot read the config file")?
  json.decode[Config](text)
}

fn check_age(age: Int): Result[Int] {
  if age < 0 {
    return err("age is negative")
  }
  ok(age)
}
```

## D-13: `Int` And `Float`, Both 64-Bit

- **Decision:** Two numeric types. There are no implicit conversions, so
  conversions are explicit, as in `count.to_float()`. `Int` overflow stops
  the program (D-10).
- **Alternatives:**
  - Arbitrary-precision `Int`: with no external crates this needs a
    hand-written bignum, and it is slower.
  - Adding `Decimal`: more types and conversion rules.
- **Why:** Familiar from most languages, and small to implement.

## D-14: One File Is One Module, With No Visibility Modifiers

- **Decision:** `import config` loads `config.muga` from the same directory,
  and its items are used as `config.load(...)`. There is no `pub`; every
  top-level item is visible within the project. v1 has no external packages,
  manifests, or lockfiles.
- **Alternatives:**
  - Single-file programs only: tools past a few hundred lines get hard to
    write.
  - A `pub` modifier: little benefit while there are no external packages.
- **Why:** Packages, manifests, artifact formats, and lockfiles were a large
  part of the legacy complexity.

## D-15: Tools Are `run`, `check`, `test`, And `fmt`

- **Decision:** Only these four commands. Diagnostics are text with
  suggested fixes, which AI agents read directly.
- **Alternatives:**
  - `run` and `check` only: no test runner or formatter.
  - The four commands plus JSON diagnostics and a language server: the scope
    grows a lot.
- **Why:** The legacy tooling surface was a large share of its code. JSON
  output, a language server, documentation generation, and build artifacts
  wait until after v1.

## D-16: Tests Are `test` Blocks In The Same File

- **Decision:** `test "name" { ... }` blocks sit next to the code they test.
  Fake capabilities, such as in-memory files, can only be created inside
  tests.
- **Alternatives:** Separate `_test` files with `test_` functions, as in Go.
- **Why:** The code and its tests can be read together in review. Capability
  values (D-03) make I/O code testable without touching the real system.

## D-17: Variables Are Declared With `let` And `let mut`

- **Decision:**
  - `let` declares an immutable binding. `let mut` declares a mutable one.
  - Reassignment (`x = e`) is allowed only for `let mut` bindings.
  - Shadowing is not allowed. A name means one thing within its scope.
  - Unused variables are errors. A `let mut` binding that is never
    reassigned is an error. Discarding a non-`Unit` value is an error.
  - There is no deferred initialization. Write
    `let x = if c { a } else { b }` instead.
  - `const`, `var`, and `:=` are rejected with suggested fixes.
- **History:** Legacy Muga used `x = 1` and `mut x = 1` without a
  declaration keyword. The maintainer chose that to avoid confusion: the
  declaration keywords mean different things in different languages.

  | Keyword | JavaScript / TypeScript | Swift | Rust | Kotlin | Go |
  |---|---|---|---|---|---|
  | `let` | reassignable | not reassignable | not reassignable | none | none |
  | `const` | not reassignable | none | compile-time constant | none | compile-time constant |
  | `var` | legacy, discouraged | reassignable | none | reassignable | reassignable |
  | `mut` | none | none | `let mut` is reassignable | none | none |

- **Alternatives:**
  - `let` and `var`, as in Swift: JavaScript users see `var` as deprecated.
  - `const` and `let`, as in JavaScript: a Rust or Swift user's `let`
    silently becomes reassignable, and the longer keyword is the safe one.
  - Keep the legacy keyword-free form: a typo in a reassignment silently
    creates a new binding, and a declaration looks exactly like a
    reassignment.
  - `let` and `mut` as two separate keywords: no language uses `mut` alone
    as a declaration, so AI agents would likely write `let mut` anyway.
- **Why:** Every misreading fails as a compile error with a suggested fix.
  None of them silently changes meaning:

  | Written by habit | Result |
  |---|---|
  | `let x = 0` then `x = 1` (JavaScript) | error; fix: `let mut x = 0` |
  | `const x = 1` (JavaScript) | error: Muga has no `const`; fix: `let x = 1` |
  | `var x = 0` (JavaScript, Swift, Kotlin, Go) | error; fix: `let mut x = 0` |
  | `v.push(1)` to mutate in place (Rust) | error: the returned value is discarded; fix: `v = v.push(1)` |
  | `let text = text.trim()` (Rust shadowing) | error: `text` is already declared; choose a new name |

- **Principle established:** Misreadings must fail loudly. Use this principle
  for future syntax decisions.

```muga
let name = "muga"
let mut total = 0
for x in items {
  total = total + x
}
```

## D-18: Strings Use `${...}` Interpolation Only

- **Decision:** `"Hello, ${user.name}"` is the only way to build strings from
  values. `+` between strings is an error with a suggested fix. Lists of
  strings are joined with `join`.
- **Alternatives:**
  - `{...}` interpolation: clashes with the braces of JSON text, which CLI
    tools write often, so those braces would need escaping as `{{` and `}}`.
  - Both `${...}` and `+`: breaks D-08.
  - `+` only: numbers need `to_string()`, and long messages are hard to read.
- **Why:** No clash with JSON. Familiar from JavaScript, TypeScript, Kotlin,
  Dart, and shells.

## D-19: Anonymous Functions Are `fn(u) { ... }`

- **Decision:** Anonymous functions use the same `fn` keyword as
  declarations. Parameter types are inferred from context.
- **Alternatives:**
  - `|u| ...`, as in Rust: short, but unfamiliar to JavaScript users.
  - `u => ...`, as in JavaScript: in JavaScript, `u => { u.age }` returns
    nothing, but in Muga a block returns its last expression. The same
    shape would mean something different.
- **Why:** Every function starts with `fn`, and the form collides with no
  other language's meaning.

```muga
let names = users
  .filter(fn(u) { u.age >= 18 })
  .map(fn(u) { u.name })
```

## D-20: No Tuples; Records Only

- **Decision:** Records are the only way to group values. Multiple return
  values use a record. Iterating a map yields entries with `.key` and
  `.value`.
- **Alternatives:** Tuples with destructuring, such as `let (a, b) = f()`.
- **Why:** One way to group data. Named fields are readable at the call
  site, where `.0` and `.1` are not.

## D-21: Enum Variants Have Three Forms, And `match` Is The Only Branch

- **Decision:** A variant carries no data (`Empty`), one value
  (`Circle(Float)`), or named fields (`Rect { w: Float, h: Float }`). Several
  unnamed values, as in `Rect(Float, Float)`, are rejected with a suggestion
  to name them. The only way to branch on variants is an exhaustive `match`.
  There is no `if let`.
- **Alternatives:**
  - No data or named fields only: `Option` would become `Some { value: x }`.
  - Allow every Rust form: tuple-like variants would bring tuples back, which
    D-20 rejected.
- **Why:** Consistent with D-20, while `Option` and `Result` stay natural.

```muga
enum Shape {
  Circle(Float),
  Rect { w: Float, h: Float },
  Empty,
}

fn area(s: Shape): Float {
  match s {
    Circle(r) => 3.14 * r * r,
    Rect { w, h } => w * h,
    Empty => 0.0,
  }
}
```

## D-22: Replace The Implementation In The Same Repository

- **Decision:** Rewrite `main` from scratch. The legacy implementation stays
  available through the `v0.6.0` tag and a `legacy` branch. The `legacy`
  branch is created from the latest `main` at replacement time, because
  `main` has unreleased work after `v0.6.0`.
- **Alternatives:**
  - A new repository: the release pipeline and the crates.io name would need
    to be carried over.
  - A parallel `next/` directory: two implementations to carry until the
    switch.
- **Why:** Keeps the `muga` crate name, the release process, and CI. The
  `0.x` series allows breaking changes.

## D-23: A Tree-Walking Interpreter

- **Decision:** v1 runs programs by walking the type-checked tree. The typed
  intermediate representation is kept separate, so a bytecode VM can replace
  the evaluator later.
- **Alternatives:**
  - A bytecode VM: several times faster, but more code and harder debugging.
  - Generating Rust code: native speed, but needs a Rust toolchain at run
    time, slows the edit-run loop, and returns to the speed-first direction
    that D-01 dropped.
- **Why:** The smallest implementation. CLI tools mostly wait on I/O.

## D-24: v1 Is Done When AI Solves The Task Suite

- **Decision:** Prepare about ten representative CLI tasks. v1 is done when
  an AI agent, given only the one-page guide, solves them with the minimum
  necessary grants. Features no task needs are not part of v1.
- **Alternatives:**
  - A feature checklist: scope tends to grow during implementation.
  - Rewriting the maintainer's own tools: the tasks would be biased toward
    one person's needs.
- **Why:** The legacy project had no stopping point, because "done" meant
  "the features are complete".

## D-25: Rules Derived From The Decisions Above

These rules follow from earlier decisions. They were shown to the maintainer,
who raised no objections.

- Function parameter types and return types are required. Local variable
  types are inferred (promise 2).
- A block evaluates to its last expression. `return` exits early (D-19).
- Loops are `for x in list`, `for i in 0..n`, and `while`. There is no C-style
  `for` (D-08).
- `?` does not apply to `Option`. Convert first with `opt.or_err("message")?`
  (D-12).
- When `main` returns an `Err`, the error and its context chain are written
  to standard error, and the process exits with status 1 (D-12).
- Capabilities are ordinary values, so they can be grouped in a record to cut
  down on parameter passing (D-03).
- The top level holds only immutable constants. Only the runtime and tests
  can create capabilities (D-01).
- Comments use `//` only (D-08).

## D-26: `--exec` Grants Full Trust In The Named Program

Settles the main part of O-25.

- **Decision:**
  - The untrusted party is the Muga program: it was written by an AI agent,
    and it may be wrong or compromised. The person who runs it and chooses the
    grants is trusted. So is every program named in an `--exec` grant.
  - `--exec git` lets the Muga program run `git` with any arguments. v1 does
    not narrow a `Command` grant by arguments.
  - Promise 3 covers what the Muga program does directly. It does not cover
    what a granted program does on its behalf. `--exec curl` therefore grants
    network access and every file that `curl` can reach.
- **Alternatives:**
  - Narrowing by argument prefix, such as `--exec "git log"`: many programs
    can still be steered through later arguments, configuration files, or
    the environment. The narrowed grant would look safer than it is, and the
    matching rules need their own specification.
  - Sandboxing the child process: depends on the operating system, and is out
    of reach with the standard library alone (no external crates).
  - No `Command` capability in v1: the task suite needs it, and D-05 routes
    HTTP through it.
- **Why:** The smallest rule that is still honest. A reviewer who sees
  `Command` in a signature, or `--exec` on a command line, knows it is the
  widest grant there is.
- **Consequence:** The guide and the missing-grant message say that `--exec`
  is the widest grant. D-05 stands, with this meaning. The remaining parts of
  O-25 (the child's environment and how a program name is resolved) are
  proposed in [DEFAULTS.md](./DEFAULTS.md).

## D-27: The Evaluation Protocol Is Small

Settles the main part of O-26. Refines D-24.

- **Decision:**
  - One model runs the task suite.
  - Each task gets three trials.
  - In a trial, the agent receives only the guide and the task statement. It
    may check and run its program and fix it up to three times.
  - v1 passes when at least nine of the ten tasks are solved.
  - Promise 3 is tested separately. A few end-to-end tests run programs that
    try to exceed their grants, and every attempt must be stopped.
- **Alternatives:**
  - Several models and more trials: stronger evidence, but slower and more
    costly to repeat after every fix.
  - Tasks held out from tuning: a ten-task suite is too small to split.
  - Requiring all ten tasks: one unstable task would block the release.
- **Why:** Enough to tell whether the language and the guide work, and cheap
  enough to rerun after each change.
- **Consequence:** The details that remain (which model, and how three trials
  count as "solved") are proposed in [DEFAULTS.md](./DEFAULTS.md).

## D-28: Build A Three-Task Slice First, And Settle Open Questions In Batches

Changes the work order in PLAN.md and one rule in README.md.

- **Decision:**
  - Tasks 1, 2, and 5 are written and sketched first. The implementation runs
    these three end to end before the other seven tasks are written.
  - Open questions are settled in batches. The agent proposes a default for
    every open question in [DEFAULTS.md](./DEFAULTS.md), and the maintainer
    changes the ones they disagree with. This replaces "ask one question at a
    time" in README.md. A question marked as needing thought still comes with
    options and a recommendation.
- **Alternatives:** The original order: write all ten tasks, settle every
  open question one at a time, then implement. Under it the project did not
  move between 2026-11-21 and 2026-12-11.
- **Why:** The first 25 decisions took two days. What held the project back
  was the number of pending decisions, not the size of the implementation.
  Writing real programs answers most of the open questions.

## D-29: Variants Are Unqualified, And A Failure Is `Err(error("..."))`

Settles O-4. Supersedes the spellings `ok(...)` and `err("...")` in the
examples of D-03 and D-12. Those decisions are otherwise unchanged.

- **Decision:**
  - `Option[T]` has the variants `Some(T)` and `None`. `Result[T]` has the
    variants `Ok(T)` and `Err(Error)`.
  - A variant is written the same way where it is built and where it is
    matched. It is never qualified by its enum: `Circle(r)`, not
    `Shape.Circle(r)`. This holds for built-in and user enums alike.
  - `error("message")` creates an `Error`. A failure is written
    `Err(error("message"))`.
  - Variant names are unique within a module.
- **Alternatives:**
  - `ok(v)` and `err("message")` for building, with `Ok(v)` and `Err(e)` in
    patterns: one variant would have two spellings.
  - Qualified variants, as in `Result.Ok(v)` and `Shape.Circle(r)`: long, and
    it needs calls on a type name (O-37).
- **Why:** One spelling for each variant (D-08). Case alone tells a variant
  from a binding in a pattern, which depends on enforcing the naming
  convention (O-11).
- **Misreadings:** Each of these is a compile error with a suggested fix:
  `ok(x)`, `Ok(())`, `Err("text")`, `Shape.Circle(r)`, and
  `Shape::Circle(r)`.

```muga
fn check_age(age: Int): Result[Int] {
  if age < 0 {
    return Err(error("age is negative"))
  }
  Ok(age)
}
```

## D-30: `[]` And `{}` Are Empty Collections, And Local Types Come From The Body

Settles O-2, O-23, and O-44. Refines the rule in D-25 that local variable
types are inferred.

- **Decision:**
  - `[]` is the empty list and `{}` is the empty map. A map literal is
    `{"a": 1, "b": 2}`.
  - Map keys are `String` or `Int`. Iteration follows insertion order.
  - A local's type is inferred from the whole function body. An empty
    collection takes its element type from how the body uses it.
  - Locals carry no type annotations.
  - A type that the body never determines is an error.
- **Alternatives:**
  - Annotations on locals, as in `let mut xs: List[String] = []`: every `let`
    would have two spellings.
  - A typed constructor, as in `List[String]()`: a new form that no other
    language uses.
- **Why:** The type checker already unifies types for generic calls (D-06),
  so inference across a function body adds little code.
- **Misreadings:** Each of these is a compile error with a suggested fix:
  `Map.new()`, `HashMap::new()`, `dict()`, `[:]`, and `let x: Int = 1`.

```muga
let mut counts = {}
for name in names {
  counts = counts.set(name, counts.get(name).or(0) + 1)
}
```

## D-31: Updating An Unshared Value Happens In Place

Settles O-28.

- **Decision:**
  - Updating a value that nothing else holds happens in place. This is a
    required property of the implementation.
  - In `x = x.f(args)` on a `let mut` variable, the evaluator evaluates the
    arguments first and then moves the value out of `x`.
  - Appending with `s = "${s}..."` works the same way.
  - Values are reference counted. An update copies the value only when it is
    shared.
- **Alternatives:**
  - No guarantee: a simpler evaluator, but every loop that builds a list, a
    map, or a string would be quadratic.
  - Persistent data structures: an update never copies the whole value, but
    the implementation is much larger.
- **Why:** Reassigning an updated value is the only way to build a
  collection (D-07), and all three slice tasks do it in loops. Evaluating the
  arguments first matters, because the counting idiom reads the variable
  twice: `counts = counts.set(name, counts.get(name).or(0) + 1)`.
- **Consequence:** This is a guarantee about cost. It changes nothing a
  program can observe: values still never alias (D-07). It is built on
  `Rc::make_mut`, which is safe Rust (D-01).

## D-32: Lowercase Names Share One Namespace, And Capitalized Names Another

Settles O-30.

- **Decision:**
  - Lowercase names share one namespace in each scope: imported modules,
    standard modules, functions, constants, parameters, and locals. The
    no-shadowing rule (D-17) applies across all of them.
    `let config = config.load(files)?` is an error when `config` is a module,
    and the fix is another name.
  - Types and variants share a second namespace.
  - Fields and `self` functions belong to their type. One type cannot have a
    field and a `self` function with the same name.
  - `a.f(x)` has one reading. When `a` is a module, it calls the module's
    function `f`. Otherwise it uses the field or the `self` function `f` of
    the type of `a`.
  - The only functions outside modules are `error`, `assert`, and
    `assert_eq`, so that few names are reserved.
- **Alternatives:** A separate namespace for modules.
  `let config = config.load(files)?` would compile, and from then on `config`
  would mean the value. One name would have two meanings, which D-17 rules
  out.
- **Why:** A name means one thing within its scope (D-17). The cost is one
  error and one fix when an agent writes `let json = json.encode(rows)`.

## D-33: `xs[i]` Is The Access That Stops The Program

Settles O-31.

- **Decision:**
  - `xs[i]` returns the element at `i`, and stops the program when `i` is out
    of range (D-10).
  - `xs.get(i)` returns an `Option`.
  - A map has only `m.get(key)`.
  - Brackets after a name hold type arguments when they start with a type
    name, and an index otherwise.
- **Alternatives:**
  - No index syntax: every access would handle an `Option`, which D-10
    rejected as too heavy.
  - A method for the stopping access, as in `xs.at(i)`: no bracket
    ambiguity, but agents write `xs[i]` anyway.
- **Why:** `xs[i]` is what people and agents write. The parser can tell an
  index from type arguments because types are capitalized and values are not,
  which depends on enforcing the naming convention (O-11).

## D-34: No `?` Or `return` Inside An Anonymous Function

Settles O-34.

- **Decision:**
  - `?` and `return` are compile errors inside an anonymous function. The
    suggested fix is a `for` loop that builds the result.
  - The guide says: use `map` and `filter` when a step cannot fail, and a
    `for` loop otherwise.
- **Alternatives:**
  - They leave the anonymous function:
    `paths.map(fn(p) { files.read(p)? })` would yield a list of results and
    need one more function to combine them. People used to non-local returns
    expect the opposite.
  - They leave the enclosing named function: the evaluator would need a
    non-local exit, which the implementation constraints avoid.
- **Why:** Both readings exist in other languages, so either choice would be
  misread silently by someone. Rejecting both makes every misreading a
  compile error (D-17).

```muga
let mut texts = []
for path in paths {
  texts = texts.push(files.read(path)?)
}
```

## D-35: `main` Requests Capabilities By Type

Settles O-41. Supersedes the sample error in D-04, which printed
`git: Command   --exec git`. D-04 is otherwise unchanged.

- **Decision:**
  - `main` requests capabilities by type, and each capability type appears
    at most once.
  - The missing-grant error prints each flag with a placeholder, such as
    `--exec <program>`.
  - An access outside a grant is an `Err` of kind `PermissionDenied`. Its
    message names the flag that would allow the access.
- **Alternatives:** `main` also states the path or the program it needs.
  This needs new syntax.
- **Why:** The parameters of `main` stay ordinary parameters. Which paths
  and programs a program touches often depends on its arguments, so the
  person running it supplies them with the grant flags (D-04).

```text
$ muga run tool.muga
error: main in tool.muga requires these capabilities:
  files:    ReadFiles   --read <path>
  commands: Command     --exec <program>
```

## D-36: Syntax Details That The Slice Needs

Settles O-3, O-6, O-11, O-16, O-32, O-33, O-42, O-43, and O-45.

- **Decision:**
  - The `Unit` value is written `unit` (O-3).
  - `: Unit` is never omitted from a signature. `main` always returns
    `Result[Unit]`, and each of its parameters has a capability type (O-6).
  - The compiler enforces the naming convention: values, functions, and
    modules in `snake_case`, and types and variants in `PascalCase` (O-11).
  - A statement continues on the next line in three cases: brackets are
    still open; the line ends with a binary operator, `=`, `=>`, or a comma;
    or the next line starts with `.` (O-32).
  - `return` is an expression that fits any type. `break` and `continue` do
    too, if O-9 adds them (O-33).
  - `if` may omit `else` when its block is `Unit`. `else if` chains exist
    (O-42).
  - `${...}` holds any expression, including one with a string literal
    inside, as in `"${names.join(", ")}"`. A `$` that is not followed by `{`
    is an ordinary character (O-45).
  - Interpolation accepts `Int`, `Float`, `Bool`, and `String` only. Any
    other type is an error that asks for an explicit conversion (O-16).
  - Standard modules such as `json` are available without `import`.
    `import json` is an error that says so (O-43).
- **Why:**
  - Most of these confirm a spelling that the draft's examples already used.
  - Naming: D-29 and D-33 depend on it. Without enforcement, a misspelled
    variant in a pattern becomes a binding that matches everything.
  - `return`: task 02 needs `if cond { return Err(...) }`.
  - `if` without `else`: all three slice tasks use it.

## D-37: Numbers, Exit Statuses, Diagnostics, And Output Failures

Settles O-8, O-13, O-17, and O-35.

- **Decision:**
  - Integer division truncates toward zero, and the remainder takes the sign
    of the dividend. A `Float` prints in the shortest form that reads back as
    the same value, always with a decimal point. `Float` division by zero
    follows IEEE 754 and does not stop the program (O-17).
  - The exit status is 0 for success, 1 when `main` returns an `Err`, 2 when
    the program does not start (a compile error, a missing grant, or a bad
    flag), and 3 when it stops on a bug. A program cannot choose its status.
    Task 07 may reopen this (O-8).
  - A diagnostic is text in English. It is laid out as
    `error[E012]: message`, the location, the source line, and a `fix:` line
    when a fix exists. Codes are numbered in order of creation (O-13).
  - Writes to `Stdout` and `Stderr` return `Unit`. When the reader has closed
    the pipe, the program ends quietly. Any other write failure ends the
    program with a message and status 1 (O-35).
- **Why:** The division rule matches most languages that agents know. The
  four statuses let a caller tell a failed run from a program that never
  started. Output calls without `?` keep the common case short, and
  `tool | head` ends without an error message.

## D-38: Paths And Child Processes

Settles O-15 and the rest of O-25.

- **Decision:**
  - A relative path is resolved against the working directory.
  - An access is allowed when the path lies under a granted path. The check
    runs twice: on the path as written, with `.` and `..` resolved, and on
    the path after symbolic links are resolved.
  - `--read input` and `--read input/` mean the same.
  - `WriteFiles` does not allow reading. Deleting, renaming, and creating
    directories wait for task 06.
  - `Env` has `env.get(name): Option[String]`, and `--env NAME` grants one
    variable.
  - A child process inherits the environment and the working directory. Its
    standard input is empty.
  - `--exec git` matches the program name as the code writes it. A bare name
    is looked up on `PATH`. A name that contains `/` must equal the grant
    exactly.
- **Why:** Checking the path both ways stops `..` and symbolic links from
  leaving a grant. A granted program is trusted in full (D-26), so it
  receives the same environment as the person's own shell would give it.
- **Consequence:** Another process can change the file system between the
  check and the open. That race is outside the threat model of D-26, where
  the untrusted party is the Muga program.

## D-39: The Standard Library Is What The Tasks Use

Settles O-40, and O-1 for the slice. Follows from D-24.

- **Decision:**
  - The standard library of the slice is the list in SPEC.md section 14. An
    operation is added only when the reference solution of a task uses it.
  - There are no regular expressions. "Pattern" in a task means a substring.
    `*` in file names is added if task 06 needs it.
  - A file that is not valid UTF-8 is an `Err`.
  - Files are read whole, so user code never holds a resource handle.
  - Arguments are parsed by hand from `args.list()`.
- **Why:** A regular expression engine is large without external crates.
  Reading files whole removes resource handles, and with them a whole class
  of cleanup bugs, from user code.
- **Consequence:** O-1 stays open for the operations that the other seven
  tasks need.

## D-40: One Review Gate, After The Slice Sketches

Settles O-29.

- **Decision:**
  - The maintainer reviewed the findings from the three sketches and the
    proposed defaults on 2026-12-11. That was the one gate at which evidence
    from the sketches could supersede a settled decision.
  - The gate superseded only spellings in examples (D-29 and D-35). D-01 to
    D-25 are otherwise unchanged, and the "do not reopen" rule in README.md
    applies as before.
  - There is no blind writing trial before the legacy implementation is
    replaced. Agents first write Muga programs when the slice runs (PLAN.md
    step 5).
- **Why:** The sketches needed no change to a settled decision. An agent
  trial is cheaper and more telling once programs can run.

## D-41: `==` And `<` Accept A Few Types, And Strings Are Ordered By Scalar Value

Settles O-46 and O-48.

- **Decision:**
  - `==` and `!=` accept `Int`, `Bool`, and `String`. `<`, `<=`, `>`, and
    `>=` accept `Int` and `String`. Both sides have the same type. Every
    other type is a compile error (O-48).
  - Lists, maps, records, and options are compared by hand until a task
    needs more (D-24).
  - `<`, `<=`, `>`, and `>=` order strings by Unicode scalar value. That is
    the same as comparing their UTF-8 bytes, and it is the same on every
    machine. `"Zoe" < "adam"` and `"Eve" < "Émile"` are both `true` (O-46).
- **Alternatives:** For the order of strings:
  - Ignoring case first, then by scalar value: it needs the Unicode case
    tables, and a rule for strings that differ only in case.
  - By the locale of the machine: the same program prints a different order
    on another machine.
- **Why:** A reviewer can predict the result without knowing the machine,
  and the expected output of a task stays the same everywhere. The order
  needs no tables. If a later task needs an order for people to read, that
  task adds an operation with its own name (D-24), and `<` keeps one meaning.
- **Misreading:** Someone who expects the order to ignore case gets uppercase
  names before lowercase names. Nothing fails, so the guide must state the
  order in one line (PLAN.md step 5).
- **Consequence:** `Float` is in neither list, and the slice has no `Float`.
  The lists grow when a task needs it (D-24).

## D-42: A Closed Pipe Ends With Status 0, And `muga check` Has Three Statuses

Settles O-47 and O-51. Adds to D-37, which is unchanged.

- **Decision:**
  - When the reader has closed the pipe, as in `tool | head -1`, the program
    ends quietly (D-37), and its exit status is 0 (O-47).
  - `muga check` exits with 0 when it has no diagnostic, with 1 when it has
    one or more, and with 2 when it cannot start: a path that cannot be read,
    a directory with no `.muga` file, or a bad command line (O-51).
- **Alternatives:** For the closed pipe:
  - Status 1: the same status as an `Err` from `main`, but nothing is written
    to standard error.
  - Status 141, as if a signal had ended the program: it adds a fifth status
    to the table of D-37.
- **Why:**
  - Ending quietly and reporting a failure contradict each other: a script
    that checks the status would see a failure with no message. The reader
    got everything it asked for, and the work that the program skips is only
    output that nobody reads. A shell with `pipefail` does not report a
    failure.
  - The statuses of `muga check` let a caller tell code that has errors from
    a check that never ran.
- **Consequence:**
  - A program that writes a file after its last line of output does not
    write it when the pipe is closed, and the status is still 0. If a task
    shows that this matters, the question comes back.
  - The same compile error gives status 2 from `muga run`, where the program
    did not start (D-37), and status 1 from `muga check`.

## D-43: Which Bindings Must Be Used, And `return` Always Takes A Value

Settles O-49 and O-50. D-17 says that unused variables are errors. This entry
says which bindings that rule covers. D-17 is unchanged.

- **Decision:**
  - A `let` binding must be used, and so must a parameter of a named
    function. An unused one is a compile error (O-49).
  - The variable of a `for` loop and a parameter of an anonymous function may
    stay unused (O-49).
  - `return` always takes a value. In a function that returns `Unit`, it is
    written `return unit` (O-50).
- **Why:**
  - `for i in 0..3 { ... }` only repeats, and a loop has no form without a
    variable.
  - A function passed to an operation must take every argument that the
    operation gives it, also one that it does not need.
  - `return unit` follows the rule that `: Unit` is never omitted (D-36).
- **Consequence:** How a value is dropped on purpose is still open (O-7).

## D-44: What `commands.run` Returns, And Links That Lead Out Of The Grants

Settles O-52 and O-53. Adds to D-38, which is unchanged.

- **Decision:**
  - The standard error of a child process that exits with status 0 is
    dropped (O-52).
  - Output of a child process that is not valid UTF-8 is an `Err` with the
    kind `InvalidData` (O-52).
  - `files.walk` lists a symbolic link that leads to a file outside every
    grant, under the name of the link. `files.read` on that path is refused
    with `PermissionDenied`, as D-38 says (O-53).
- **Alternatives:** For the link:
  - Skip it: the program runs, and its result silently leaves the file out.
  - Fail with `PermissionDenied`: no program can list a directory that holds
    such a link, even a program that would not read it.
- **Why:**
  - A file that is not valid UTF-8 is an `Err` too (D-39).
  - A program that reads every path fails, and the message names the link.
    The person who runs the tool learns that the directory reaches outside
    what they granted, and decides between a second grant and removing the
    link.
- **Consequence:** To decide, `walk` asks the system what the link leads to.
  So `walk` tells the program whether a link that was already in the
  directory leads to a file, for a target outside the grants. It reads
  nothing from the target. A program cannot create links in the slice.

## D-45: `break` And `continue` Act On The Innermost Loop

Settles O-9. D-36 already says that each is an expression that fits any
type.

- **Decision:**
  - `break` ends the innermost loop, and `continue` goes on with its next
    round.
  - Each is written alone. There are no labels, and `break` takes no value,
    because a loop evaluates to `Unit`.
  - Like `return`, each gives no value. So
    `let label = if done { break } else { "more" }` is allowed, and nothing
    can be built on one: `(break).x` is a compile error.
  - Outside a loop each is a compile error. The condition of a `while` and
    the collection of a `for` are outside that loop.
  - Inside an anonymous function, neither can act on a loop around the
    function, in line with D-34.
- **Why:** Task 04 stops after N lines, and tasks 06 and 08 skip the files
  and lines that do not count. Without `break` and `continue`, each of these
  wraps the rest of the loop body in an `if`.
- **Misreading:** `break outer` and `break value` exist in other languages.
  Both are compile errors that say that `break` takes no label and no value.

## D-46: Nine More Operations, And The Edges Of The String Operations

Settles O-55, and O-1 for tasks 04, 06, and 08. Follows from D-24 and D-39.

- **Decision:**
  - The standard library gets the nine operations of the first table below.
    The reference solution of a task uses each one (D-39).
  - Where languages differ on a string operation, the second table gives
    the answer.
  - An empty separator and an empty text to replace are bugs in the
    program, like an index out of range (D-33), so they stop it.
  - `to_int` accepts ASCII digits, with `-` in front for a negative number.
    Everything else is `None`.
  - There is no pattern language for file names. Task 06 takes a plain text
    to look for, so the `*` that D-39 held back for it is not added.
  - No reference solution uses `starts_with`, `ends_with`, `join`,
    `index_of`, or the length of a string, so none is added.
- **Why:**
  - Task 04 needs `size` because two of its files are not valid UTF-8, so
    `read` fails on them, and because the size of a text is not its number
    of characters.
  - `split` gives one piece more than there are separators, and one rule
    covers `"a,,b"` and `""`.
  - `to_int` covers every text that interpolation writes for an `Int`. A
    text from the outside is trimmed first, as in `text.trim().to_int()`.
- **Misreading:** Two of the edges are quiet. Someone who expects
  `"".split(",")` to be empty gets one empty piece, and someone who expects
  `replace` to change only the first occurrence gets all of them. The guide
  states both in its table of the standard library. The other edges are
  loud: a stop, or a `None` that the program must handle.
- **Consequence:** O-1 stays open for the operations that the other four
  tasks need.

| Operation | Used by | Meaning |
|---|---|---|
| `text.split(separator): List[String]` | 06, 08 | The pieces between the separators. |
| `text.trim(): String` | 08 | Without the `White_Space` characters at both ends. |
| `text.contains(part): Bool` | 06, 08 | Whether `part` occurs. The empty string occurs in every text. |
| `text.replace(from, to): String` | 06 | Every occurrence, from left to right. |
| `text.to_int(): Option[Int]` | 04 | The `Int` that the text writes, or `None`. |
| `files.size(path): Result[Int]` | 04 | The size in bytes. It follows a link, and it needs the grant that `read` needs. |
| `files.only(path): ReadFiles` | 08 | See D-47. |
| `out_files.only(path): WriteFiles` | 06 | See D-47. |
| `out_files.rename(from, to): Result[Unit]` | 06 | See D-48. |

| Case | Result | What else exists |
|---|---|---|
| `"a,,b".split(",")` | `["a", "", "b"]`: empty pieces are kept | dropping empty pieces |
| `"".split(",")` | `[""]`: one piece more than there are separators, with no exception | `[]` |
| `"abc".split("")` | stops the program, and the message names `chars()` | the characters; an `Err` |
| `"aaa".replace("aa", "b")` | `"ba"`: every occurrence, from left to right | only the first occurrence |
| `"abc".replace("", "-")` | stops the program | `"-a-b-c-"` |
| `" 5".to_int()`, `"5 ".to_int()` | `None` | `Some(5)` |
| `"+5".to_int()`, `"1_000".to_int()`, `"0x10".to_int()` | `None` | `Some(...)` |
| `"12abc".to_int()` | `None` | `Some(12)` |
| a number that does not fit in an `Int` | `None` | stopping the program |

## D-47: `only` Adds A Limit That Every Access Is Checked Against

Settles O-54. Adds to D-03, which is unchanged.

- **Decision:**
  - `files.only(path)` and `out_files.only(path)` return a capability of the
    same type that is limited to `path` and everything under it. `only`
    never fails.
  - An access through the narrowed capability must lie under the path of
    every `only` and under a grant. Each is checked in the two forms of
    D-38: on the path as written, and after symbolic links are resolved. So
    a link under `data` that leads outside `data` is refused, also when a
    grant covers where it leads.
  - `only` on a narrowed capability adds a limit. Nothing removes one, so a
    function that receives a narrowed capability cannot widen it.
  - The path of `only` is resolved when `only` runs.
  - Paths are still written from the working directory. After
    `let inside = files.only("data")`, the file is
    `inside.read("data/a.txt")`.
  - An access outside a limit is an `Err` of kind `PermissionDenied`. Its
    message names the path that was given to `only`, so the reader of the
    message knows that a wider grant would not help.
  - `commands.only("git")` stays provisional, and it is not implemented
    until a task uses it (D-24).
- **Alternatives:**
  - A check when `only` runs: `only` returns a `Result[ReadFiles]`, and an
    `Err` when its path lies outside the grants. A path can be partly
    covered, as `only(".")` is with `--read src`. Then "outside the grants"
    has no single answer at the time of `only`, and every narrowing would
    need a `?`.
  - A new root: after `files.only("data")`, the file is
    `inside.read("a.txt")`. The paths that `walk` returns and the paths in
    the arguments are written from the working directory, and they would
    stop working on the narrowed capability.
- **Why:** Task 08 calls `report(files.only(src), src)`, and task 06 calls
  `out_files.only(dir)`. The function that gets the narrowed capability uses
  the same paths as before. A limit can only refuse, so the grants of the
  command line stay the outer boundary.
- **Misreading:** Someone who expects the new root writes
  `inside.read("a.txt")`. That is an `Err` whose message says that `a.txt`
  is outside `data`. Someone who expects the check at `only` sees no failure
  there, and the first access fails with the same kind of message. Both are
  loud.
- **Consequence:** With `--read src` only, `files.only("data")` is a
  `ReadFiles` that reaches nothing: each access through it is an `Err`.

## D-48: `rename` Never Replaces What Exists

Settles O-56. Adds to D-38, which is unchanged.

- **Decision:**
  - `out_files.rename(from, to)` fails when something exists at `to`. Both
    files are then unchanged.
  - Both paths need a write grant. No read grant is needed, because the
    content is not read.
  - A directory is not renamed: that would move every file under it in one
    step. A symbolic link is renamed itself, and what it leads to is not
    touched.
  - If a task ever needs to replace a file, a second operation does that,
    and `rename` stays as it is (D-24).
- **Alternatives:** `rename` replaces what is at `to`, as the operating
  system does. Then a file is lost without a message.
- **Why:** The program decides what happens when the new path is taken, and
  no file disappears because of a name that the program did not expect.
- **Misreading:** Someone who expects the replacement gets an `Err` that
  says that the new path exists already. That is loud. Under the other rule,
  someone who expects the failure would lose a file quietly.
- **Consequence:**
  - The check that `to` is free and the rename are two steps. Another
    process can create `to` in between, and then it is replaced. That race
    is outside the threat model, like the one in D-38.
  - A program with a write grant and no read grant learns from the `Err`
    whether a path under that grant exists. `write` already shows this for
    a directory.
  - D-38 left deleting, renaming, and creating directories for task 06. The
    task needs only this operation, so nothing deletes a file or creates a
    directory (D-24).

## D-49: A Task May Check A Run With Wider Grants Than Its Minimum

Settles O-57. Adds to D-24, which is unchanged.

- **Decision:**
  - A task may check a run under wider grants than its minimum grants, when
    its statement names the boundary that the run tests.
  - Task 08 has one such run. A symbolic link under the source directory
    leads to a file outside it, and the run gets `--read . --write .`. The
    statement says that the program must read nothing outside the source
    directory, and that it must fail on such a link. Only a program that
    calls `files.only(src)` passes.
  - Every other check runs under the minimum grants of its task.
- **Alternatives:**
  - The reference solution narrows, and no run checks it: an agent that
    never narrows passes every task, and `only` is in v1 only because a
    reference solution chose to use it.
  - A test of its own in the evaluation (PLAN.md step 8), outside the ten
    tasks: the task suite stops being the whole definition of done.
- **Why:** Under the minimum grants no check can tell whether a program
  narrows a capability, because the grant already stops what `only` would
  stop. The statement names the boundary, so the run tests the task and not
  a hidden rule.
- **Consequence:** One run of one task leaves the minimum grants. Taking it
  out again is a change of one test and one paragraph.

## D-50: `env.get` Returns `Result[Option[String]]`

Supersedes the line of D-38 that gives `env.get(name)` the type
`Option[String]`. D-38 is otherwise unchanged, and `--env NAME` still grants
one variable. The question came up in the plan for task 09 and had no
number.

- **Decision:**
  - `env.get(name)` has the type `Result[Option[String]]`.
  - For a variable that was not granted, it is an `Err` of kind
    `PermissionDenied`, as D-35 says for an access outside a grant. The
    message names the flag that would allow the access, `--env NAME`.
  - For a variable that was granted, it is `Ok(Some(value))` when the
    variable is set, and `Ok(None)` when it is not.
- **Alternatives:**
  - `None` for a variable that was not granted, with the type of D-38: a
    program that is run without the flag goes on with its default value, and
    nothing says so.
  - Stopping the program: every other access outside a grant is an `Err`.
- **Why:**
  - The person who left out `--env NAME` learns it from an error.
  - Files work the same way: a path outside the grants is an `Err` whose
    message names the flag (D-35).
- **Misreading:** Someone who expects an `Option` writes
  `env.get("PORT").or("8080")`. That is a compile error, because a `Result`
  has no `or`.
- **Consequence:**
  - The price is a `?` at each call, as in `env.get("PORT")?.or("8080")`.
  - The implementation comes with task 09 (PLAN.md step 6).

## D-51: Four More Operations, And The Details Of Three Capabilities

Settles O-1 for tasks 07 and 09. Follows from D-24 and D-39. Adds to D-38,
D-42, and D-50, which are unchanged.

- **Decision:**
  - The standard library gets the four operations of the table below. The
    reference solution of a task uses each one (D-39).
  - **Standard input is read whole**, as a file is (D-39). It is read once,
    and every call of `input.read()` gives the same text. Input that is not
    valid UTF-8 is an `Err` of kind `InvalidData`.
  - **Standard error keeps the order of the program.** A line on `Stderr`
    is written at once, and what the program printed to `Stdout` before it
    is written out first. A closed pipe ends the program quietly, and
    another write failure ends it with status 1, as D-42 says for standard
    output.
  - **`env.get` in detail.** Its type is that of D-50.
    - A grant names one variable by its exact name. `--env APP` does not
      cover `APP_MODE`.
    - A variable that was not granted is not looked up. So the `Err` does
      not tell whether the variable is set.
    - `--env NAME=value` is refused on the command line. A grant never sets
      a variable.
    - A variable that is set to the empty text gives `Some("")`.
    - A value that is not valid UTF-8 is an `Err` of kind `InvalidData`. An
      empty name is an `Err`.
  - `Stdin` and `Stderr` need no grant, as SPEC.md already says. A `main`
    that takes `Env` does not start without an `--env` flag (D-35).
  - No reference solution lists the environment, reads a part of standard
    input, or narrows one of the three capabilities, so none of that is
    added.
- **Why:**
  - No task reads standard input line by line. A second `read` could also
    give the empty text, which is what a stream gives after its end. That
    would be a quiet surprise.
  - Standard output is written in larger pieces when it does not lead to a
    terminal. Without the rule, a report on standard error could come
    before lines that the program printed earlier.
  - Task 09 states that the empty text is a value, and not valid for its
    settings. A program can tell it apart from a variable that is not set.
- **Misreading:** Someone who expects `env.get` to return the text itself,
  or an `Option`, gets a compile error that names the type,
  `Result[Option[String]]` (D-50). Someone who expects `input.read_line()`
  gets a compile error that shows `read()` and `lines()`. Both are loud.
- **Consequence:**
  - O-1 stays open for the operations that the other two tasks need.
  - A program whose `main` takes `ReadFiles` needs a `--read` flag in every
    run (D-35). Task 07 reads standard input when it gets no path, and that
    run still has the flag.

| Operation | Used by | Meaning |
|---|---|---|
| `input.read(): Result[String]` | 07 | All of standard input as text. |
| `err.println(text): Unit` | 07 | Writes the text and a line break to standard error, at once. |
| `env.get(name): Result[Option[String]]` | 09 | The value of a variable that was granted. The type is settled by D-50. |
| `e.message(): String` | 07 | What an `Error` says, as one text. See D-53. |

## D-52: `match` Works On An Enum, An `Option`, Or A `Result`

Settles O-24, and O-39 except for a pattern with fields. Adds to D-21 and
D-29, which are unchanged.

- **Decision:**
  - `match` takes a value of an enum, an `Option`, or a `Result`. A `match`
    on a value of another type is a compile error, and for an `Int`, a
    `String`, or a `Bool` it suggests an `if` chain.
  - A pattern is a variant, with a name or `_` for the value that the
    variant holds: `Red`, `None`, `Some(name)`, `Some(_)`, `Ok(name)`,
    `Err(name)`.
  - `_` alone is the arm for every other value. SPEC.md had it as
    provisional.
  - A number, a text, or a `Bool` as a pattern is an error that suggests an
    `if` chain.
  - Patterns do not nest. `Ok(Some(text))` is an error that says to name
    the value and to use `match` on it inside the arm.
  - A lowercase name alone is not a pattern. `other => ...` is an error
    that says to write `_`.
  - There are no guards. `Some(n) if n > 1 => ...` is a compile error that
    says to test the condition inside the arm.
  - The enum is known from the type of the value. When nothing has
    determined that type yet, the first variant that an arm names does.
- **Alternatives:** `match` on every type, with literals as patterns, as in
  `match cmd { "add" => ..., _ => ... }`. That is a second way to write an
  `if` chain (promise 1).
- **Why:**
  - Task 07 matches on the `Result` of `files.read`. Task 09 matches on an
    enum of its own and on the `Option` inside the result of `env.get`.
  - Neither reference solution wanted a guard or a nested pattern. Task 09
    tests the range of a number inside the arm, with `if`, and it writes
    `match env.get(name)? { None => ..., Some(text) => ... }`: the `?`
    takes the `Result` away first.
  - A value already has a name, or gets one with `let` before the `match`,
    so a pattern that only names the value adds nothing.
- **Misreading:** Someone who writes `match n { 0 => ..., _ => ... }`,
  `Some(Some(x))`, `Shape.Circle`, or `x if cond` gets a compile error with
  the Muga form. All of them are loud.
- **Consequence:**
  - An enum that a program declares has variants without data only, for
    now. D-21 stands. Variants that hold a value or fields are added when a
    task uses one (D-24), and until then the compiler says that they are
    not supported yet.
  - So the part of O-39 about a pattern with fields, and about a field
    under another name as in `Rect { w: width, h }`, stays open.

## D-53: A Program Reads The Message Of An `Error`, And Nothing Else

Settles O-58. Adds to D-12, which is unchanged.

- **Decision:**
  - `e.message()` gives what an `Error` says as one `String`: its context
    entries, the last one first, and then its message, joined by `: `. That
    is the report that the runtime writes for `main`, on one line and
    without the kind.
  - Nothing else can be read from an `Error`. A program cannot read the
    kind, and it cannot read the context entries one by one.
  - An `Error` is not interpolated. `"${e}"` is a compile error whose fix
    names `message()`.
- **Alternatives:**
  - The parts: `e.message()`, `e.context()` as a list, and `e.kind()` as a
    text. A kind as text invites `if e.kind() == "NotFound"`, which is a
    branch on the kind without the check that `match` gives.
  - The kind as an enum, as in `match e.kind() { NotFound => ..., _ => ... }`.
    The four kinds are provisional, and this would make them part of the
    language. Every failure of the standard library would then need a kind
    that never changes.
- **Why:**
  - Until `match` took a `Result`, a failure could only be passed up with
    `?`. Task 07 goes on after a file that cannot be read, and writes what
    went wrong to standard error. It needs the message, and nothing more.
  - D-12 says that code which needs to branch on kinds of failure returns
    its own enum. With `enum` and `match` that is possible, and it stays
    the one way.
- **Misreading:** Someone who writes `"${e}"`, `e.to_string()`, or
  `e.kind()` gets a compile error whose fix names `message()`. That is
  loud. Someone who expects `message()` to leave out the context gets a
  longer text. That is quiet, and nothing is lost. The guide states it.

## D-54: An Arm Is An Expression Or A Block, And A Comma Ends It

Settles O-59. Adds to D-21, which is unchanged.

- **Decision:**
  - An arm is `pattern => expr`, or `pattern => { ... }` with a block whose
    value is its last expression.
  - A comma ends every arm, also an arm with a block. The last arm may go
    without its comma, like the last element of a list.
  - After `=>`, a `{` starts a block, as it does after `else`. So
    `None => {}` is an empty block, of type `Unit`. A map as the value of
    an arm is written in parentheses, and `=> {"key": 1}` is an error that
    says so.
  - An assignment is a statement. `None => count = count + 1` is an error
    whose fix is the block: `None => { count = count + 1 },`.
- **Alternatives:**
  - No comma is needed after a block: then there are two ways to write the
    same arm.
  - An expression only: the arm cannot assign, and every arm with two steps
    needs a function of its own.
- **Why:** One arm of task 07 does two things: it writes a line, and it
  counts the failure. With a block it stays in the `match`. One rule for the
  comma covers every arm.
- **Misreading:** Someone who expects that no comma follows a block leaves
  it out. That is a compile error whose fix says that a comma ends every
  arm, also an arm that ends with `}`. Someone who expects `{}` to be an
  empty map gets a type error. Both are loud.

## D-55: A Name In A Pattern Must Be Used, And Every Arm Can Run

Settles O-60. Adds to D-21, D-32, and D-43, which are unchanged.

- **Decision:**
  - A name that a pattern gives a value must be used in its arm. `_` stands
    for a value that is not needed, as in `Err(_)`.
  - An arm that can never run is a compile error. The table below lists the
    cases.
  - The name follows the other rules of names: it is visible in its arm
    only, it cannot take a name that is visible (D-32), and it cannot be
    reassigned.
- **Why:**
  - D-43 makes an unused `let` variable and an unused parameter an error.
    It leaves the variable of a `for` loop alone, because there is no way
    to say that it is not needed. A pattern has one, `_`. So dropping a
    failure is visible in the code: `Err(_)`.
  - An arm that can never run reads as if it could.
  - A spare arm for `_` would hide the place when a variant is added later.
    Without it, the compiler then points at every `match` that has no arm
    for the new variant, which is what the exhaustive `match` of D-21 is
    for.
- **Misreading:** Each case is a compile error with a fix, so each is loud.

| Case | Result | What else exists |
|---|---|---|
| `Err(e) => ...` where the arm never uses `e` | an error; `Err(_)` says that the value is not needed | allowed |
| a second arm for a variant | an error | the second arm is ignored |
| an arm after the arm for `_` | an error | ignored |
| an arm for `_` after arms for every variant | an error | allowed, in case a variant is added later |
| a `match` whose only arm is for `_` | an error | allowed |

## D-56: `json.parse` Gives A `Json` That Only Operations Look Into

Settles O-61. Follows from D-24. The two sketches of task 03 and their
comparison are kept as the record of this decision:
[tasks/03-validate-config/comparison.md](./tasks/03-validate-config/comparison.md).

- **Decision:**
  - `json.parse(text): Result[Json]` gives the value that a JSON text
    writes.
  - `Json` is a built-in type. Nothing in the language looks into a `Json`:
    it has no literal and no variants, `match` does not take it, it is not
    compared, and it is not interpolated.
  - Five operations each give the value as one kind, or `None` when it is
    of another kind. The table below lists them.
  - `as_int` gives the number when it is whole and fits an `Int`.
  - The entries of an object keep the order of the text, as a `Map` does
    (D-30).
- **Alternatives:**
  - A built-in enum `Json` that `match` takes apart, with variants such as
    `JsonString(text)` and `JsonInt(n)`. It adds a third built-in family of
    variants and eight names that every program loses. It also raises three
    questions that no task asks: what the variant for other numbers holds,
    whether a program builds a `Json`, and how deep a built value may nest.
    A program that picks fields has no operation that gives one kind, so
    every such program writes the same small functions.
  - `json.decode[Config](text)` into a record that the program declares. It
    stops at the first problem, and task 03 reports every problem. It also
    needs a type argument at a call.
- **Why:**
  - Task 03 costs the same in the first two forms: 127 lines each, and the
    files differ only in the eight places where a value is taken apart.
  - Task 10 picks fields. A small program of that kind is 16 lines in this
    form and 36 with the enum.
  - This form adds one type and six operations, and no syntax. Its
    implementation is smaller.
- **Misreading:**
  - Someone who expects `as_int()` to give an `Int` gets a type error that
    names `Option[Int]`. Someone who expects `value.get("port")` or
    `value["port"]` on a `Json` gets a compile error that names
    `as_object()`. Both are loud.
  - Someone who expects `as_int()` to give `80` for `80.0`, or
    `as_string()` to turn a number into text, gets `None`. The type makes
    the program handle it, and the reason is not shown.
- **Consequence:**
  - With the five operations a program cannot tell `null` from a number
    that is not whole, and it cannot say which kind a value has. An
    operation for that is added when a task needs it (D-24). This form does
    not stand in its way.
  - Nothing builds a `Json`. `json.encode` writes records, maps, and lists,
    and it does not take a `Json`.
  - The spelling `as_` is chosen over `to_`. `text.to_int()` already gives
    an `Option[Int]`, and `value.to_string()` would read as "the JSON text
    of any value".
  - Three details are open, and each has a proposed default: which texts
    `json.parse` accepts (O-62), how it fails and how deep a text nests
    (O-63), and the edges of the operations, with whether `80.0` is whole
    for `as_int` among them (O-64).

| Operation | Meaning |
|---|---|
| `json.parse(text): Result[Json]` | The value that the text writes. |
| `value.as_object(): Option[Map[String, Json]]` | The entries, in the order of the text, or `None` when the value is not an object. |
| `value.as_list(): Option[List[Json]]` | The elements, or `None`. |
| `value.as_string(): Option[String]` | The string, or `None`. |
| `value.as_int(): Option[Int]` | The number when it is whole and fits an `Int`, or `None`. |
| `value.as_bool(): Option[Bool]` | `true` or `false`, or `None`. |

## D-57: Variants That Hold Data Come After v1

Adds to D-21 and D-24, which are unchanged.

- **Decision:**
  - In v1, an enum that a program declares has variants without data.
  - A variant with a value or with named fields stays a compile error that
    says "not supported yet". Its fix says to keep the value in a record
    beside the enum.
  - D-21 stays the design for the time when they come: a variant carries no
    data, one value, or named fields.
  - The part of O-39 that D-52 left, a pattern that binds a field under
    another name, waits with them.
- **Why:** No task needs them (D-24). The built-in enum for JSON values was
  the one reason to bring them in now, and D-56 chose the other form.
- **Consequence:** `Option` and `Result` are the only types whose variants
  hold a value.

## D-58: `json.parse` Takes JSON And Nothing More

Settles O-62.

- **Decision:**
  - The text is JSON as RFC 8259 defines it. One value fills the whole
    text, with spaces, tabs, and line breaks around it. The empty text, and
    anything after the value, is a failure.
  - What other notations add is a failure: a comment, a `,` before a
    closing bracket, a string between `'`, a key without quotes, `NaN`,
    `Infinity`, `+1`, `.5`, `01`, and `True`.
  - An object that has the same key twice is a failure that names the key.
  - A string takes the escapes of JSON. Two `\u` escapes that write one
    character as a pair are joined. One half of a pair alone is a failure,
    because a `String` holds whole characters. A line break or another
    control character inside a string is a failure.
  - A byte order mark at the start is a failure that names it.
  - A number of any size is accepted. What a program reads from it is
    D-60.
- **Alternatives**, for an object such as `{"port": 80, "port": 8080}`:
  - The last value: quiet. A program that checks the file sees one value,
    and a tool that keeps the first sees the other.
  - The first value: quiet in the same way.
- **Why:** A `Map` holds a key once, so both alternatives drop a value
  without a word. Task 03 checks a file that another program will read, and
  it would report `ok` for a file whose meaning depends on the reader.
- **Misreading:** Someone who expects the last value to win, or the first,
  gets an `Err` that names the key and the place. Someone whose file has
  comments or a `,` before `}` gets an `Err` that says JSON has none. All
  of them are loud.
- **Consequence:** A text that other tools read with the same key twice is
  refused.

## D-59: A Text That Is Not JSON Is An `Err` With A Place, And A Text Nests 100 Deep At Most

Settles O-63.

- **Decision:**
  - A text that is not JSON gives an `Err` of the kind `InvalidData`.
  - Its message names the line and the column of the first problem, and
    then what is wrong there, as in `line 3, column 8: expected a value`.
    Lines and columns count from 1, and a column counts characters.
  - A program adds what the text was with `.context(...)`.
  - A text that nests deeper than 100 lists and objects is a failure that
    names the limit.
- **Alternatives**, for the limit:
  - A larger limit, such as 10,000: the evaluator must keep more of its
    stack free for one operation, on every run.
  - No limit: freeing a value must work without recursion, which is more
    code for a case that no task has.
- **Why:** Freeing a nested value uses the stack of the evaluator, one
  level after the other. A text that a person or a service writes nests a
  few levels deep, and task 03 nests three. The limit is a constant, so it
  is the same on every machine.
- **Misreading:** Someone whose text nests deeper gets an `Err` that names
  the limit. That is loud.
- **Consequence:** A hostile text gives an `Err`, and never a crash. The
  wording of the messages is not part of this decision.

## D-60: The Operations Of A `Json` Do Not Convert

Settles O-64.

- **Decision:**
  - No operation converts. `as_string()` gives `None` for `7`, and
    `as_int()` gives `None` for `"7"`. `as_bool()` gives `Some` for `true`
    and `false` only.
  - `null` gives `None` from each of the five operations.
  - `as_int()` gives `Some` for a number that is written with digits only,
    with an optional `-` in front, and that fits an `Int`. So `80.0` and
    `8e3` give `None`.
  - `as_int()` gives `None` for an integer that does not fit an `Int`. It
    never wraps around, and it never gives the nearest number.
  - `-0` is `0`.
  - What `as_object()` and `as_list()` give are an ordinary `Map` and
    `List`. An update of one gives a new value, and the `Json` stays as it
    was (D-31).
  - A `Json` is passed, returned, and kept in lists, maps, and records. The
    other uses are compile errors, each with a fix: `==`, `${...}`,
    `match`, `for`, brackets, a field, a key of a map, and `json.encode`.
- **Alternatives:** `as_int()` gives `Some(80)` for `80.0`, because the
  value decides. Then `8e3`, `1e400`, and `0.1e1` need rules for when a
  value is whole and fits, and the answer no longer follows from how the
  number is written.
- **Why:** It is the rule of `text.to_int()` (D-46), so the two agree. The
  statement of task 03 defines a whole number this way.
- **Misreading:** Someone who expects `80.0` to be `80` gets `None`. The
  type makes the program handle it, but the reason is not shown, so this
  one is quiet. The guide states it. Someone who expects a large integer to
  be cut to 64 bits gets `None`, and never a wrong number.

## D-61: A Program Of v1 Is One File

Settles O-65. Adds to D-14 and D-24, which are unchanged. The comparison of
the two ways to finish task 10 is kept as the record of this decision:
[tasks/10-fetch-json/modules.md](./tasks/10-fetch-json/modules.md).

- **Decision:**
  - In v1, a program is one `.muga` file. Modules come after v1.
  - `import config` stays a compile error that says "not supported yet".
    Its fix says that a program of this version is one file.
  - `import json` stays the error of D-36: a standard module needs no
    `import`.
  - D-14 stays the design for the time when modules come: one file is one
    module, `import config` loads `config.muga` from the same directory,
    and there are no visibility modifiers.
  - Two open questions wait with them: modules in subdirectories (O-21),
    and the part of O-10 about calls across modules.
  - Task 10 is one file.
- **Alternatives:** Task 10 provides a module that its solution imports, so
  that `import` has a task. That is 700 to 1,000 lines that are not tests.
  It raises four questions that no program of the suite answers, such as
  how a signature names a type of another module.
- **Why:**
  - No task needs `import` (D-24). The need would come from the statement
    alone.
  - The defaults for the new questions would rest on one small example that
    was made for the purpose.
  - One file is what a person reviews most easily, and the tasks are small.
- **Misreading:** Someone who writes `import config`, or
  `from config import load`, gets a compile error. That is loud.
- **Consequence:**
  - A tool of v1 cannot be split into files, and two tools cannot share
    code.
  - The rule of D-32 stays. In v1 the only modules that it covers are the
    standard ones.
  - `test` blocks stand in the file that they test, so `muga test` needs no
    modules.

## D-62: What No Task Uses Comes After v1

Follows from D-24. Adds to D-06, D-07, D-09, D-13, D-19, D-25, D-37, and
D-47, which are unchanged. The proposal that the maintainer accepted is
kept as the record of this decision:
[tasks/after-v1.md](./tasks/after-v1.md). It names the reason for each
item, and the options that were considered where "after v1" costs a user
something.

- **Decision:**
  - The parts below come after v1. For each, the decision that is named
    stays the design for the time when it comes.

    | Part | The design stays in |
    |---|---|
    | `Float`: the type, numbers such as `1.5`, `to_float()`, and the rules for dividing and printing one | D-13, D-37 |
    | A function with a type parameter, and a type argument at a call | D-06, D-33 |
    | A function type, and an anonymous function in a variable or as an argument of a function that the program declares | D-19 |
    | A type on a parameter of an anonymous function | none: it was provisional |
    | A `self` function that a program declares | D-09 |
    | The record update form `u.with(age: 31)` | D-07 |
    | A top-level constant | D-25 |
    | `commands.only("git")` | D-47 |

  - The open questions about these parts wait with them: O-5, O-10, O-18,
    O-22, and O-38. So do a form that discards a value (O-7), and `panic`
    and `unwrap` (O-14). O-21, O-36, and O-39 were after v1 already.
  - The standard library of v1 is the list in SPEC.md section 14, which
    is what the ten reference solutions use. An operation joins the list
    by a new decision, when the evaluation shows that agents fail without
    it. What else the library gets is O-1, and it waits. `map`, `filter`,
    `join`, and `json.decode` appeared in examples only, and they are not
    part of v1.
  - In v1, each of these parts is a compile error. `muga` says that it is
    not supported yet, or that the type has no such operation.
  - An anonymous function as an argument of `sort_by` is part of v1. The
    rule of D-09 about the two call styles holds in v1 for the operations
    of the standard library.
  - What is implemented stays, also where no reference solution uses it:
    `*`, `/`, `%`, the prefix `-`, `<=`, `>=`, a map literal with entries,
    a map with `Int` keys, the escapes `\\`, `\t`, and `\$`, a name from
    outside in the body of an anonymous function, `json.encode` of every
    kind of value that SPEC.md lists, and `muga check` on a directory.
  - Three questions are decided in step 7, with the tool that needs each:
    the rules of the formatter (O-12), the API of test fakes (O-20), and
    calls on a type name (O-37). Whether v1 needs `muga fmt` is asked when
    step 7 starts.
  - Three questions stay with the maintainer:
    - the version number (O-19), at the release
    - the rest of the evaluation protocol (O-26), before the first trial
      of step 8
    - whether a record field may hold a capability (O-27), before the
      release. Until then D-25 holds, and the programs of the evaluation
      show whether agents bundle capabilities.
- **Alternatives:**
  - `let _ = expr` in v1, for a value that is not needed. A program that
    runs a command for what it does has a `String` left over. The form is
    about 50 lines, and no task uses it. Chosen instead: the `fix:` line
    of that error names a use for the output.
  - Top-level constants with literals only, in v1. About 100 to 150
    lines, and no task uses one. Chosen instead: the `fix:` line shows a
    function that gives the value.
  - `Float` in v1. About 300 to 500 lines, with questions that no program
    answers: rounding, printing with a fixed number of digits, and
    comparing a value that is not a number.
  - Forbidding a capability in a record field now. It needs a reason to
    change D-25, and nothing shows a problem yet.
  - Taking out what is implemented and not used. Each is a part of
    something that the tasks do use, and a feature with a hole in it is
    harder to explain than a whole one.
- **Why:** No task needs these parts (D-24). Each fails as a compile
  error, so nobody gets a program that means something else (D-17).
- **Consequence:**
  - A program of v1 has no fraction. A JSON number with a fraction or an
    exponent is read and kept, and no operation gives it to the program
    (D-60).
  - A program of v1 uses every value. What a command printed is used, for
    example printed when it is not empty.
  - Allowing a capability in a record field after a release breaks no
    program, and forbidding it then breaks every program that used it.
    So O-27 is decided before the release.
  - Step 6 of PLAN.md is complete.

## D-63: The Module `fake` Makes The Fakes Of A Test

Settles O-20 and O-37. Adds to D-09 and D-16, which are unchanged.

- **Decision:**
  - A standard module `fake` has one function for each capability type,
    and one that reads a fake back.

    | Function | What it gives |
    |---|---|
    | `fake.args(list): Args` | The arguments are the `List[String]`. |
    | `fake.stdin(text): Stdin` | `read()` gives the text. |
    | `fake.stdout(): Stdout` | It keeps what is printed. |
    | `fake.stderr(): Stderr` | It keeps what is printed. |
    | `fake.read_files(files): ReadFiles` | A tree of files in memory. `files` is a `Map[String, String]` from each path to the text of the file. |
    | `fake.write_files(files): WriteFiles` | It writes into the tree of the fake `ReadFiles` that it is given, within the limits that `only` put on that one. |
    | `fake.command(answers): Command` | `answers` is a `Map[String, String]` from a command line to what the command prints. |
    | `fake.env(variables): Env` | `variables` is a `Map[String, String]` from each name to its value. |
    | `fake.printed(out): String` | Everything that was printed to a fake `Stdout` or `Stderr`, each line with its line break. |

  - `fake` needs no `import`, and its name is taken in every file, as
    `json` is (D-32). It is used only inside a `test` block (D-64).
  - A fake is a value of its capability type. A test passes it to the
    functions of the program, also to `main`, and every operation of the
    type works on it. A fake reaches nothing outside the program: no file,
    no program, no variable, and no stream of the process.
  - The name of each function is the type in `snake_case`.
  - Nothing is called through the name of a type, so D-09 keeps its two
    call styles. `ReadFiles.memory(...)` is a compile error, and its fix
    shows the function of `fake` for that type.
  - The tree of files:
    - A fake `WriteFiles` is made from a fake `ReadFiles`, and the two
      reach one tree. A test reads what was written through the
      `ReadFiles`.
    - A path is read from one root, with `.` and `..` resolved. So
      `a.txt`, `./a.txt`, and `/a.txt` are one file.
    - The tree has no directories of its own. A directory is there while a
      file is under it, so `write` and `rename` take every path.
    - A file holds text. The tree has no links.
    - `only` limits a fake as it limits a capability of a run, by the path
      as written (D-47).
    - A failure has the kind of the same failure in a run. It has the same
      message where the runtime words the failure itself, as in
      ``cannot read `a.txt`: it does not exist``. Where a run passes on
      the words of the operating system, as for a `read` of a directory,
      the fake has words of its own.
    - A map that does not make a tree is a mistake of the test, and it
      stops the test as a bug does (SPEC.md section 9.2): a path that
      names no file, such as `""` or `.`; one file under two spellings,
      such as `a.txt` and `./a.txt`; and a path that is a file and also
      the directory of another file.
  - A fake `Command` runs nothing. The key of an answer is the program and
    its arguments, joined by one space each, as in `git log --format=%an`.
    A command line without an answer is an `Err`, and its message lists
    the command lines that have one. A program whose name holds a space
    has no answer, so `run("git status", [])` fails in a test as it fails
    in a run.
  - A fake `Env` grants every variable. A variable that the map does not
    have is not set, so `get` gives `Ok(None)` for it.
- **Alternatives:**
  - For the names, the name that the guide gives the parameter:
    `fake.files(...)`, `fake.out_files(...)`, `fake.commands(...)`,
    `fake.out()`, `fake.err()`, and `fake.input(...)`. That is a second
    list of names to know, and `fake.err()` reads like a failure. The
    starting point of O-20 showed `fake.files(...)`.
  - For reading what was written, two fakes and a function that reads
    back, as in `fake.written(out_files)`. A program that writes a file
    and reads it again would see the old text, and it is one more
    function.
  - For a directory that does not exist, a `write` that fails unless a
    file is under the directory. A test would put a placeholder file into
    each directory that the program writes to.
  - For the answers of a fake `Command`, a key that is the program alone,
    as in `{"git": "Ada\nBob\n"}`. A test would not see the arguments, and
    one program would give one answer.
  - For the same, a function from the program and the arguments, as in
    `fake.command(fn(program, args) { ... })`. That is a second operation
    that takes a function, and a test that is longer than what it tests.
  - For the spelling, a call through the name of a type, as in
    `ReadFiles.memory(...)`. That is a third call style beside the two of
    D-09.
- **Why:**
  - The signature of the function under test names the types, and the
    name of each fake follows from the type by one rule.
  - One tree is what a run does: the two capabilities reach one file
    system. Reading back needs no new operation, and after a `rename` a
    `walk` shows the new names.
  - A map of files has no entry for an empty directory. The failure that
    the tree hides is loud in a run: an `Err` that names the directory.
  - What a program gives to a command is what a reviewer wants to see
    (D-26), and a test fails when an argument changes. The checks of task
    10 cannot see whether the program puts `--` before the address, and a
    test with a key for the command line can.
- **Misreading:**
  - Someone who writes a name of the other list, such as
    `fake.files(...)`, gets a compile error whose fix shows the name of
    this decision. That is loud.
  - Someone who writes the key of an answer in another form gets an `Err`
    that shows the command line as the fake saw it. That is loud.
  - Someone who expects a fake `Env` to refuse a variable that the map
    does not have gets `Ok(None)`. Someone who expects `write` to fail in
    a directory that does not exist gets `Ok`. Both are quiet, and the
    guide states both.
- **Consequence:**
  - A run fails where a test passes, when the directory of a `write` is
    missing.
  - A test that only writes still makes a `ReadFiles`.
  - `["a b"]` and `["a", "b"]` give one key.
  - `read_files` reads like a verb.

## D-64: A `test` Block Gives No Value, And Assertions And Fakes Stand Only In Its Text

Settles O-66. Adds to D-16, which is unchanged.

- **Decision:**
  - `test "name" { ... }` is a top-level item. The name is a string
    without `${...}`, on the line of `test`. It is not empty, it holds no
    line break and no tab, and a file has it once. So a name cannot start
    a line of the report.
  - The body is a block that gives no value. It does not end with
    `Ok(unit)`.
  - `expr?` works in the body. A failure that `?` passes on ends the test,
    and the test has failed.
  - `return` is a compile error in a `test` block. `break` and `continue`
    act on a loop of the block, as in a function.
  - A test takes nothing. It calls the functions of the file, also `main`.
  - `assert`, `assert_eq`, and the module `fake` are used only in the text
    of a `test` block. Anywhere else each is a compile error with a fix.
    A function that several tests share returns values, and the tests
    assert on them. It takes its fakes as parameters.
  - `muga check` and `muga run` check the `test` blocks of a file as they
    check its functions. `muga run` never runs one.
- **Alternatives**, for where `assert` and `fake` may be used:
  - In every function. `assert` in a program is a stop that nothing
    catches, which is `panic` under another name (O-14). A program could
    make a capability, which D-16 and D-25 rule out.
  - In functions that are marked for tests. That is a new kind of
    function, and a rule for who may call it.
- **Why:** It is the rule of D-16 as it is written, and the checker
  enforces it by where the code stands. Allowing more later breaks no
  program.
- **Misreading:** Someone who ends a test with `Ok(unit)`, or writes
  `return` in one, gets a compile error with a fix. Someone who asserts in
  a function gets a compile error that says to return an `Err`. All are
  loud.
- **Consequence:** A group of assertions is written again in each test
  that needs it.

## D-65: `assert_eq` Compares What `==` Compares, And An Assertion Takes No Message

Settles O-67.

- **Decision:**
  - `assert(condition)` takes a `Bool`, and fails when it is `false`.
  - `assert_eq(actual, expected)` takes two values of one type, and fails
    when they differ. The types are those of `==`: `Int`, `Bool`, and
    `String` (D-41).
  - Neither takes a message. The report of a failure shows the line, and
    for `assert_eq` both values. A `String` is shown as a program writes
    it, with its quotes and with `\n` for a line break, so a space at the
    end or a missing line break is visible. A character that steers a
    terminal is shown by its number, as in `\u{1b}`. Muga has no such
    escape: the form is that of the report only.
  - A failed assertion ends its test. Nothing catches it.
  - `assert(a == b)` is a compile error whose fix is `assert_eq(a, b)`, so
    the check has one spelling (D-08). `assert(a != b)` stays: there is no
    `assert_ne`.
  - A test that expects a failure takes the `Result` apart with `match`,
    and writes `Ok(_) => assert(false)` for the arm that must not run.
  - The spellings of other languages are compile errors whose fix shows
    the Muga form: `assert x == y` without parentheses, `assert!(...)`,
    `assertEquals(...)`, `assert_ne(...)`, `expect(...)`, a message as a
    further argument, and, inside a test, `fail(...)` and `panic(...)`.
- **Alternatives:** `assert_eq` compares every value without a capability:
  lists, maps, options, records, and enums as well. Then
  `assert_eq(split_row(line), ["a", "b"])` compares the two lists. That is
  a second meaning of "equal" beside `==`, with questions that no program
  answers yet: the order of a map, and two `Err` values. The report would
  need a text for every value.
- **Why:** D-41 says that lists, maps, records, and options are compared
  by hand until a task needs more. Widening the list later breaks no
  program, and `==` and `assert_eq` then widen together.
- **Misreading:** Someone who gives `assert_eq` two lists gets a compile
  error whose fix shows the length and one element. That is loud.
- **Consequence:** A test of a list compares `fields.len()` and
  `fields[1]`: three lines where one would do.

## D-66: `muga test` Takes No Grant, And Follows The Statuses Of `muga check`

Settles O-68.

- **Decision:**
  - `muga test [file or dir]` runs every `test` block of a file, or of
    every `.muga` file under a directory. Without a path it takes the
    working directory.
  - It takes no grant flags, and a test starts with no capability. A
    `test` block reaches the outside world through nothing: the runtime
    of a test has no grant, no argument, no variable, and no stream of
    the process.
  - It takes one path at most, no option, and no arguments after `--`.
    Each of these is an error of the command line.
  - The tests of a file run in the order of the file, each one alone. A
    test that fails does not stop the others. A stop on a bug (SPEC.md
    section 9.2) fails the test that it happens in.
  - A file with a compile error runs no test. Its diagnostics go to
    standard error, as with `muga check`.
  - The report goes to standard output: one line for each test, the place
    and the reason under a test that failed, and one last line with the
    counts. When a file has a compile error, one more line says how many
    files ran no test.
  - A test fails in three ways, and the report tells them apart: an
    assertion failed; a failure ended the test, which shows the message,
    the context, and the kind of the `Error`, and the `?` that passed it
    on; and the test stopped on a bug, which shows the call stack as a
    run does.
  - A program cannot write a line of the report. Under `FAILED`, only the
    line `error:` and the line `call stack:` start at the left edge,
    where the line of a test starts: a second line of a message is moved
    in by two spaces. In a message of an `Error`, in a line of the source,
    and in the name of a file, a character that steers a terminal is
    replaced by a mark.
  - A file under a directory that cannot be read gives status 2, as with
    `muga check`. The tests of the other files still run.
  - The exit statuses:

    | Status | Meaning |
    |---|---|
    | 0 | Every test passed. This includes a path without a `test` block, which gets a line that says so, as in `no tests in tool.muga`. |
    | 1 | A test failed, or a file has a compile error. |
    | 2 | The command did not start: a path that cannot be read, a directory with no `.muga` file, or a bad command line. |

  - The layout of the report is not part of this decision. It stays
    Provisional in SPEC.md.
- **Alternatives:**
  - Status 1 for a path without a `test` block. Most programs have no
    test, and `muga test .` on them would fail.
  - Status 2 for a file with a compile error, as `muga run` gives. For a
    directory, "did not start" would be said of a run that ran other
    tests.
- **Why:** `muga test` takes a directory, as `muga check` does, so it
  follows the statuses of `muga check` (D-42).
- **Misreading:** Someone who gives `muga test` a grant flag gets an error
  of the command line that says a test takes no grant. That is loud.
- **Consequence:**
  - A script that expects tests does not notice that a path has none.
  - A compile error is status 1 under `muga test` and status 2 under
    `muga run`.

## D-67: `muga fmt` Comes After v1

Follows from D-24 and D-27. Answers the question that D-62 left for step 7:
whether v1 needs `muga fmt`. Changes one line of D-62: the rules of the
formatter (O-12) are decided after v1, and not in step 7.

- **Decision:**
  - `muga fmt` is not part of v1. It is built after v1.
  - The rules of the formatter (O-12) wait with it. The default that
    DEFAULTS.md proposes for them stays a proposal.
  - In v1 the command `muga fmt` formats nothing. It says that it comes
    after v1, and it exits with status 2, as a command that did not start
    does. The usage text says the same.
  - Step 7 of PLAN.md is complete with `muga test`.
- **Alternatives:**
  - `muga fmt` in v1, as step 7 planned. No task asks for it, and its
    rules would be written before any agent has laid out a Muga program of
    its own.
  - No command `muga fmt` in v1 at all. Then `muga fmt` is an unknown
    command, and someone who looks for a formatter does not learn that one
    is planned.
- **Why:**
  - No task needs it (D-24). In a trial of the evaluation the agent checks
    and runs its program, and it has `muga check` and `muga run` for that
    (D-27). So `muga fmt` changes no result of the evaluation.
  - The evaluation writes thirty programs: three trials for each of the
    ten tasks. They show how agents lay out Muga code, and that is the
    material for the rules of O-12.
  - Formatting does not change what a program means. So adding `muga fmt`
    later breaks no program.
- **Misreading:** Someone who runs `muga fmt` gets one line that says it
  comes after v1, and status 2. That is loud.
- **Consequence:**
  - v1 has no mechanical way to make the layout of programs uniform. Two
    agents lay out one program in two ways, and a reviewer reads both.
  - A program that is written before `muga fmt` exists is laid out by
    hand, and the first run of the formatter may change many of its lines.

## D-68: `muga` Replaces A Control Character In What It Prints Itself, And Passes On What A Program Prints

Settles O-69. Extends to `muga check` and `muga run` what D-66 says of the
report of `muga test`. D-65 and D-66 are unchanged.

- **Decision:** One rule holds for everything that `muga` itself prints,
  under `muga check`, `muga run`, and `muga test`.
  - **Which characters.** The control characters of Unicode: U+0000 to
    U+001F, and U+007F to U+009F. Among them are the escape character, the
    carriage return, the backspace, and the bell.
  - **What stands in their place.** The mark `�` (U+FFFD), one mark for
    each character. So the marker under a line of the source still stands
    under the right column.
  - **Where.** In everything that `muga` itself writes, to standard output
    and to standard error:
    - a diagnostic: its message, its line of the source, and its `fix:`
      line
    - the report of an `Err` from `main`: the message and each context
    - the report of a stop on a bug: the message, the line of the source,
      and the call stack
    - the report of a missing grant, and of a file without `main`
    - the report of `muga test`
    - the name of a file, wherever one of these shows it
    - an error of the command line, with the words of the command line
      that it repeats: an unknown command, an unknown option, an argument,
      and a path that cannot be read
  - **What is not replaced.** What the program writes through `Stdout` and
    `Stderr`. That is the output of the program, and `muga run` passes it
    on byte for byte. The same holds for what a program writes to a file
    and what it gives to a command.
  - **A line break.** `muga` writes the line breaks of a report itself,
    and text of the program does not start a line of the report.
    - A message of an `Error`, a context, and the message of a stop may
      have several lines. The line break stays, and each further line is
      moved in by two spaces. That is what the report of `muga test` does
      (D-66), and `muga run` does the same.
    - Everything else is one line: the name of a file, a word of the
      command line, and the message and the `fix:` line of a diagnostic.
      A line break there is replaced by the mark, as the other control
      characters are.
  - **A tab.** It stays in a message of an `Error`, in a context, and in
    the message of a stop. In a line of the source it is shown as one
    space, as before. Anywhere else it is replaced by the mark.
  - The two values of a failed `assert_eq` stay as D-65 says: a control
    character is shown by its number, as in `\u{1b}`.
  - The rule does not ask where the output goes. A report that is written
    to a file or a pipe holds the same marks.
  - No exit status changes, and no layout of a report changes.
- **Alternatives:**
  - For what stands for the character, its number, as in `\u{1b}[2K`. The
    line gets longer, so the marker of a diagnostic no longer stands under
    what it marks. It reads like an escape of Muga, which has none.
  - For the same, nothing, as in `[2K`. Nothing shows that a character was
    there.
  - For a line break in a message of an `Error` under `muga run`, the line
    break as it is, as before. A message writes a line at the left edge,
    where the lines of `muga` start: a second `error:` line, or a line of
    another diagnostic.
  - For the same, the mark, as in `error: first�second`. A message that
    passes on what a command printed becomes one long line.
  - For the words of the command line, the words as they are. The
    terminal acts on the character. A path is not always typed by the one
    who reads the answer: `muga check dir` finds the names itself, and an
    agent writes command lines.
  - For which characters, also those that turn the direction of a line or
    do not show: U+202A to U+202E, U+2066 to U+2069, U+200B to U+200F, and
    more. That is a list that someone keeps up to date. A line of the
    source with such a character misleads in an editor as well, and no
    rule about printing reaches that.
- **Why:**
  - A person reviews what an agent wrote by reading what `muga check`
    prints. An escape character, a carriage return, or a backspace in
    that text can hide a line of it, or draw another line over it.
  - A mark is what the report of `muga test` shows already (D-66), and
    one character for one character keeps the columns. The values of an
    `assert_eq` keep the number, because there the report shows a value
    as a program writes it.
  - A message with several lines is common: when a command fails, its
    message holds what the command wrote to standard error. With the line
    break kept and the next line moved in, `muga run` and `muga test`
    have one rule.
  - The words of the command line follow the rule, so it has no
    exception. The person who runs `muga` is trusted (D-26), and the
    names under a directory are not theirs.
  - The control characters are the set that the report of `muga test` and
    the values of `assert_eq` have. A character that turns the direction
    of a line changes how its own line reads, and it reaches no other
    line. Whether a source file may hold one at all is a question about
    the language, and this decision does not answer it.
- **Misreading:**
  - Someone who expects `muga run` to clean what a program prints finds
    that it does not. That is quiet, and SPEC.md states it: a program
    that holds `Stdout` or `Stderr` writes to the terminal of the one who
    runs it.
  - Someone who puts colours into a message of an `Error` sees a mark at
    each one. That is visible at once.
- **Consequence:**
  - What a person reads before a run cannot be redrawn by the program:
    the diagnostics, and the report of a missing grant.
  - The reader of a mark does not see which character it was.
  - A second line of a message that starts with `kind:` stands where the
    kind of an `Error` stands. A program adds a `caused by:` line of its
    own with `context`, so `kind:` is the only line that the rule lets it
    imitate.
  - The one who typed a path sees a mark where their own character was.
  - A character that turns the direction of a line, such as U+202E, is
    printed as it is. So is one that does not show, such as U+200B.
  - When a command fails, the colours of what it wrote to standard error
    show as marks in the message.
  - A file with line ends of two characters, a carriage return and a line
    break, shows nothing new: the carriage return at the end of a line
    was never part of the line that a diagnostic shows. A message of an
    `Error` that holds such line ends shows a mark at the end of each
    line.

## D-69: A Task Is Solved By Two Of Three Trials, And Claude Sonnet 5.5 Runs The Evaluation

Settles O-26, which is what D-27 left of the evaluation protocol. D-27 is
unchanged. The maintainer decided it before the first trial of step 8 of
PLAN.md, so that no result was seen first.

- **Decision:**
  - A trial passes when the final program meets the task's check under
    the task's grants. The check and the grants are those of the task
    file, as `tests/e2e/tasks.rs` runs them. Task 08 has its run with
    wider grants among them (D-49).
  - A task is solved when at least two of its three trials pass.
  - The model is chosen at evaluation time and recorded with the results.
  - The model of this evaluation is Claude Sonnet 5.5
    (`claude-sonnet-5-5`).
  - No tasks are held out.
  - Promise 2 has no separate test.
- **Alternatives:**
  - For the model, the strongest model that is to be had. A pass would
    say less about the guide: a stronger model fills more gaps by itself.
    Each run would cost more.
  - For the model, a second model next to the first. D-27 says that one
    model runs the suite.
  - For three trials, all three must pass. One trial that goes wrong by
    chance would fail a task, and D-27 already allows only one task of
    ten to fail.
  - For three trials, one pass is enough. A task that fails two times of
    three is not one that the guide teaches.
  - Tasks that are held out from tuning. D-27 names it and sets it aside:
    a suite of ten tasks is too small to split.
  - A test of its own for promise 2. No program can check whether a
    person sees what a function may do. The signatures of the programs of
    the evaluation are there to be read.
- **Why:**
  - Claude Sonnet 5.5 is the model of the slice
    ([evaluations/2026-12-12-slice.md](./evaluations/2026-12-12-slice.md)),
    so the two runs can be compared.
  - A pass of a middle model says more about the guide than a pass of the
    strongest one.
  - The run stays cheap enough to repeat after a fix, which is what D-27
    asks of the protocol. A trial of the slice took about 56,000 tokens.
  - Two of three is the smallest count that one trial cannot decide alone,
    in either direction.
  - What "solved" means is fixed before any result is seen.
- **Consequence:**
  - The evaluation gives no evidence from a stronger model, and none from
    a second one. A pass says that the guide is enough for this model.
  - A task counts as solved when one of its three trials fails. The record
    of an evaluation names every trial that failed, also of a solved task.
  - A later evaluation may run with another model. Its record names the
    model, and its numbers are not compared with these as if nothing else
    had changed.
  - The language, the guide, and the diagnostics are tuned on the same ten
    tasks that they are measured with.

## D-70: The Guide Gets Nine Additions After The First Run, And The Suite Runs Again On It

Follows from D-27 and D-69, which are unchanged. Answers the part of the
proposal of the first run that is about the guide, and the question that
the proposal asks with it: whether a changed guide needs a new run before
the release. The record of that run is
[evaluations/2026-12-12-suite.md](./evaluations/2026-12-12-suite.md).

- **Decision:**
  - The guide gets the nine additions that the record proposes. Each adds
    a sentence or a small example where the agents of the first run had
    to guess, and none takes anything away:
    1. what the runtime writes for an `Err` from `main`, and that this is
       how a program writes a message to standard error and exits with
       status 1
    2. two messages of a failed `read` as they are, and where the path
       stands in them
    3. that `lines()` drops a `\r` before a line break
    4. that `[]` and `{}` take their type from what follows
    5. that `if` and `match` give a value wherever a value stands, and
       that `return` may stand in any block of a function
    6. that `to_int` takes zeros in front
    7. an arm of a `match` that does nothing
    8. that `split` gives the text around a marker, and the pieces of a
       path
    9. that `json.encode` takes a list of maps, that `main` may take a
       capability that one run does not use, and that every argument
       after `--` reaches the program
  - After the additions the whole suite runs again: three trials for each
    of the ten tasks, under D-27 and D-69. The model, the prompt, and the
    procedure are those of the first run. The two runs differ in the
    guide and in nothing else.
  - The second run gets a record of its own, next to the first. It
    compares the two runs. The first record stays as it is.
  - This holds for these nine additions. It is no rule for a later change
    of the guide.
- **Alternatives:**
  - No new run, which the record proposed as the default. Each addition
    stands where the agents guessed right, so a new run would most likely
    pass again. Then the guide of the release is a guide that no agent
    was measured with.
  - A new run of tasks 07 and 08 only, the two whose trials needed a fix
    for a cause in the guide. It costs about 430,000 tokens. The
    additions touch more than these two tasks: the first one answers
    logs of five tasks.
  - The first two additions only, which answer the two fixes. The other
    seven cost a sentence each, and every one answers a guess that
    several agents named.
- **Why:**
  - The whole run costs about 2,100,000 tokens and about ten minutes.
    D-27 asks for a protocol that is cheap enough to repeat after a
    change, and this one is.
  - The guide of the release is then the guide that was evaluated.
  - An added sentence can make another part harder to read. Only a run
    shows that.
- **Consequence:**
  - Two runs are on record. The second one says whether D-27 is met with
    the guide of the release.
  - When the second run is worse than the first in what counts, with a
    task that is not solved or with fewer than nine tasks solved, it is
    recorded as it is. Nothing is fixed, and no third run starts, before
    the maintainer has seen the record.
  - A later change of the guide is not covered. The maintainer decides
    then whether it needs a run.

## D-71: The Language Of v1 Does Not Change After The First Run

Follows from D-24, D-41, and D-62, which are unchanged. Answers the two
questions about the language that the proposal of the first run asks
([evaluations/2026-12-12-suite.md](./evaluations/2026-12-12-suite.md)).
The maintainer accepted the default of each as it was proposed.

- **Decision:**
  - No operation is added to the standard library of v1. O-1 stays where
    D-62 put it: what else the library gets is decided after v1.
  - A value of an enum is not compared with `==`. D-41 stays as it is.
  - The first run is kept as evidence for the time after v1:
    - In task 09, three of three agents kept the mode as a `String` and
      did not declare an enum. One log names the rule about `==` as the
      reason. No program of the thirty declares an enum.
    - The record lists what the agents built by hand because v1 has no
      operation for it. A join of texts leads the list: six programs
      build one.
- **Alternatives:**
  - Adding a join of texts to v1. Six programs of the first run build it
    by hand, and so do three reference solutions. Each does it in a loop
    of a few lines, and none failed.
  - Allowing `==` on a value of an enum whose variants hold no data. The
    agents of task 09 would likely have declared an enum then. It needs
    a new rule in the checker and in the guide, and one more run, for
    programs that pass today.
- **Why:**
  - D-62 adds an operation when the evaluation shows that agents fail
    without it. No agent failed without one.
  - No trial failed because of the rule about `==`. The three programs of
    task 09 pass the checks.
  - Both changes add something. Adding an operation, or a type that `==`
    accepts, breaks no program that is written before. So nothing is lost
    by waiting.
- **Consequence:**
  - A program of v1 joins texts, looks for a value in a list, and takes
    the first elements of a list with a loop.
  - An agent that follows the guide may keep a choice of a few names as a
    `String`. Such a program does not get the check that every variant
    has an arm.
  - The evaluation does not show that an agent writes an enum of its own
    and a `match` over it. No task makes an agent do so.

## D-72: A Record Field Holds No Capability In v1

Settles O-27. Supersedes the line of D-25 that lets capabilities be grouped
in a record to cut down on parameter passing. D-25 is otherwise unchanged,
and so is D-03: a capability is a value, and a function that does I/O
takes it as a parameter. The maintainer decided it before the release, as
D-62 asks, and chose option B of the proposal that D-62 keeps
([tasks/after-v1.md](./tasks/after-v1.md)). The default was option A.

- **Decision:**
  - In v1, a field of a record does not hold a capability. A record with
    such a field, as in `record Tools { files: ReadFiles, out: Stdout }`,
    is a compile error. Its `fix:` line says to pass the capability as a
    parameter.
  - A function takes a capability as a parameter, as before. It may also
    take several in another type, as in `sources: List[ReadFiles]`: the
    signature names the type.
- **Alternatives:**
  - A. Keep D-25, which was the default: a record field may hold a
    capability, the guide shows capabilities as parameters, and no example
    bundles them. Promise 2 would rest on a habit, and not on a rule.
- **Why:**
  - Promise 2 says that the signature of a function shows what the
    function may do. `fn report(tools: Tools, path: String)` names
    `Tools`. A reviewer opens the record to find the capabilities, and
    still cannot tell which of them `report` uses.
  - The time to forbid it is before the release (D-62). Allowing it later
    breaks no program, and forbidding it later breaks every program that
    used it.
  - Nothing that exists uses the form. None of the sixty programs of the
    two runs of the evaluation puts a capability into a record field, and
    no reference solution does. So the rule breaks no program, and nothing
    shows that an agent needs the form.
- **Misreading:** Someone who bundles capabilities in a record, to pass
  one value where several are needed, gets a compile error with a fix.
  That is loud.
- **Consequence:**
  - A function that uses six capabilities has six parameters for them.
  - `muga` has one more diagnostic, `E059`. It names the record, the
    field, and the capability type, and it stands at the declaration of
    the record. The record literal and the uses of the field get no
    diagnostic of their own.
  - The decision speaks of a field that is a capability. Four details are
    not in its words, and each has a proposed default in
    [DEFAULTS.md](./DEFAULTS.md), which is not settled:
    - a capability inside the type of a field, as in `List[ReadFiles]`
      (O-70), and a record that only a test builds (O-71). The
      implementation follows the defaults of these two.
    - the data of a variant (O-72) and a function that captured a
      capability (O-73). Both wait for parts that come after v1 (D-57,
      D-62), and v1 has nothing to check for them.
  - With the default of O-70, every capability type that a function of v1
    can use stands in the signature of that function. A record was the
    one type of a program that could hold a capability: a variant holds
    no data (D-57), and no program names a function type (D-62).
  - The guide is not changed, and it does not state the rule. It shows
    capabilities as parameters, none of its programs bundles them, and no
    sentence of it became false. So the guide of the release is still the
    guide of the second run (D-70). An agent that bundles capabilities
    learns the rule from the compile error.
  - The reference solutions and the sixty programs of the two runs were
    graded again with the build that has the rule, and all of them pass
    as before.

## D-73: The Rule Of D-72 Covers The Whole Type Of A Field, And A Test Is No Exception

Settles O-70 and O-71. Adds to D-72, which is unchanged: D-72 names the
two as proposed defaults that are not settled, and this entry settles
them. The implementation followed both, and the maintainer accepted each
as it was proposed. The other two details that D-72 names, O-72 and O-73,
stay open for the time after v1.

- **Decision:**
  - The rule of D-72 covers the whole type of a field. A field whose type
    names a capability type is the compile error of D-72, also when the
    name stands inside a `List`, a `Map`, an `Option`, or a `Result`, and
    inside several of them, at any depth. So
    `record Sources { all: List[ReadFiles], spare: Option[WriteFiles] }`
    does not compile (O-70).
  - A parameter, a return type, and a local variable hold capabilities
    inside another type as before. A list of capabilities is a parameter,
    as in `sources: List[ReadFiles]` (O-70).
  - The rule of D-72 has no exception for a test. A record with such a
    field is the compile error of D-72 in every file, also when only
    `test` blocks build it. A test passes its fakes as arguments, as
    `main` passes the capabilities of a run, and keeps none in a record
    (O-71).
- **Alternatives:**
  - For a capability inside the type of a field, B: the rule covers a
    field that is a capability, and nothing more. Then
    `record Sources { all: List[ReadFiles] }` compiles. A list of one
    element passes the rule of D-72, and promise 2 rests on a habit
    again.
  - For a test, B: a record that only `test` blocks build may hold a
    capability, as in `record World { files: ReadFiles, out: Stdout }`.
    That is a new kind of record, and it needs a rule for which functions
    may take one. The function that the test calls is a function of the
    program, and its signature names `World`.
- **Why:**
  - The reason of D-72 is what a signature shows. A function
    `fn first(sources: Sources, path: String)` reads a file through
    `sources.all[0]`, and `Sources` shows as little as `Tools` does.
  - The proposal that D-72 chose from says that a list of one type, as in
    `List[ReadFiles]`, stays allowed, "because the signature still shows
    the type". That holds for a parameter. In a field, no signature shows
    it.
  - With the rule on the whole type, one argument covers all of v1. A
    function reaches a capability only through a parameter. A parameter
    of a capability type shows it in the signature, and so does one of a
    `List`, a `Map`, an `Option`, or a `Result` that names the type. A
    record holds none. A variant holds no data (D-57), and no program
    names a function type (D-62). So every capability type that a
    function can use stands in its signature.
  - The other option for the type of a field is what allowing more later
    gives, and that breaks no program. Forbidding the form after a
    release that allowed it breaks every program that used it (D-62).
  - A record is declared at the top level, for the functions and the
    tests of a file alike. To reach the function that a test calls, the
    record is the type of a parameter of that function, and that is the
    case that D-72 closes.
  - The functions that a test calls take capabilities as parameters, so a
    test has each fake at hand as a value of its own. D-64 has the same
    form: a function that several tests share takes its fakes as
    parameters.
  - Nothing uses a record of fakes: none of the 16 tests of the reference
    solutions, and no test of the guide.
- **Misreading:**
  - Someone who puts the capability into a list to get past the error
    gets the same error. That is loud.
  - Someone who writes a record of fakes gets the compile error of D-72,
    whose fix names the parameter. That is loud.
- **Consequence:**
  - A record holds no list of capabilities either. Such a list is a
    parameter.
  - A test that needs five fakes names five of them at a call.
  - The diagnostic of D-72 names the type of the field and the capability
    inside it, as in "has the type `List[ReadFiles]`, which holds the
    capability `ReadFiles`". Its marker stands under the name of the
    capability.
  - A record that holds such a record gets no second diagnostic.
  - D-72 says "with the default of O-70" of one consequence: every
    capability type that a function of v1 can use stands in the signature
    of that function. It now rests on a decision.
  - Nothing of the implementation changes. It followed both defaults
    from the start, and the reference solutions and the sixty programs of
    the two runs were graded again with that build (D-72).
  - The guide is not changed, as with D-72.
  - Two details of D-72 stay open, each with a proposed default in
    [DEFAULTS.md](./DEFAULTS.md): the data of a variant (O-72), and a
    function that captured a capability (O-73). Both wait for parts that
    come after v1 (D-57, D-62), and v1 has nothing to check for them.

## D-74: The First Release Of The Redesign Is Version 0.7.0

Settles O-19, which D-62 left to the maintainer for the release. It is a
decision about the release, and it changes nothing in the language. D-22
is unchanged: the redesign keeps the crate name `muga`, and the legacy
implementation stays under the `v0.6.0` tag and on the `legacy` branch.
The rule for version numbers in [RELEASING.md](../RELEASING.md) is
unchanged as well, and it gives this choice to the maintainer.

- **Decision:**
  - The first release of the redesign is version `0.7.0` of the crate
    `muga`, with the tag `v0.7.0`.
  - The second number goes up, and the third starts again at zero. This
    is the step that RELEASING.md keeps for a broader development
    generation.
  - "v1" stays the name of what the task suite defines (D-24). It is not
    the version number `1.0.0`.
- **Alternatives:**
  - `0.6.1`, which is the default of RELEASING.md: the third number
    counts every normal release, and its table names a redesign among
    them. Cargo would then offer the new language as a compatible update
    of `0.6.0`.
  - `1.0.0`. RELEASING.md keeps it for the time when continued small
    releases show that foundational redesign is no longer needed. Its
    readiness criteria are not written for the redesign, so the number
    was not to be had.
- **Why:**
  - The release replaces the language, and not a part of it. A program
    that is written for `0.6.0` is not a program of the redesign, and the
    commands and their flags differ as well.
  - Cargo takes `0.6.1` for a compatible update of `0.6.0`. It counts two
    versions as compatible when their first number that is not zero is
    the same, and for `0.6.0` that is the second number. A requirement
    `0.6` or `0.6.0` stands for `>=0.6.0, <0.7.0`, so `0.6.1` meets it,
    and `0.7.0` does not. This is the rule for default requirements in
    the chapter "Specifying Dependencies" of the Cargo book.
  - Two kinds of use name such a requirement. The crate of `0.6.0` has a
    library target, so a package can depend on it with `muga = "0.6"`,
    and `cargo update` would move that package to a crate without a
    library. `cargo install muga --version '~0.6'` picks the newest
    version that meets the requirement, and it would install the new
    language. With `0.7.0`, both stay with `0.6.0`.
  - The legacy implementation stands apart, under its tag and on its
    branch (D-22). That is a change of generation, which is what
    RELEASING.md keeps the second number for.
- **Consequence:**
  - `Cargo.toml` has `version = "0.7.0"`, and it no longer sets
    `publish = false`.
  - From this release on, `cargo install muga` installs the redesign, as
    it would under either number. `cargo install muga --version 0.6.0`
    installs the legacy implementation.
  - The number says nothing about `1.0.0`. RELEASING.md says that a step
    in the second number does not imply readiness for it, and the
    readiness criteria are still to be written.
  - The default of RELEASING.md stays as it is. The releases after this
    one count in the third number again, until the maintainer decides
    otherwise.
  - No open question waits before a release any more. The fourteen that
    are left wait for the time after v1 (D-62).
