---
paths:
  - "crates/**/*.rs"
---

# Design

**One reason to change.** A module's `//!` line states its single responsibility in one sentence. When the sentence needs an "and" that joins unrelated jobs, split the module.

**Size limits are signals.** Files: 300 lines, tests included. Functions: 40 lines, 5 parameters. On reaching one, look for the hidden concept and give it a name: a struct for parameters that travel together, a module for a group of functions sharing state. Cutting a function at an arbitrary line only hides the problem.

**Structs own their invariants.** Fields are private unless the struct is plain data. A struct whose methods use disjoint sets of fields is two structs.

**Depend on what you use.** Pass the values a function needs rather than the whole `RenderConfig`. Pass side effects in from outside, as `RenderObserver` and the worker's `notify` do.

**Extend by adding.** A new output format is a new module plus one arm in `files`; a new colour space is a new `Channels` implementation. When a feature needs edits across many existing modules, propose a better seam first.

**One source of truth.** Defaults live in `RenderConfig::default()`, valid ranges in `RenderConfig::validate()`. User interfaces read or test against them.
