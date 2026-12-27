---
paths:
  - "**/*.rs"
---

# Rust style

- Errors: `thiserror` enum in `core`, `anyhow` with a `context` naming the file elsewhere. `expect` only for impossible states, with a message saying why it holds ("the bundled font is valid").
- Messages for users say what is wrong and what to do, in plain words.
- Prefer iterators over index loops, unless neighbours are accessed as in `bitmap.rs`.
- Separate steps within a function by blank lines: prepare, work, return.
- Names are whole words. Booleans read as statements: `is_even`, `has_words`.
- Every public item has a doc comment saying what it means to the caller. Comments inside functions explain why.
- `unsafe` is forbidden in the workspace.
- A new dependency needs a reason that a few lines of code could not cover. Disable its default features and keep the `rust-version` of the crate.
