---
paths:
  - "crates/*/tests/**"
  - "crates/*/benches/**"
  - "crates/*/src/**/*.rs"
---

# Tests

- Test names are statements about behaviour: `placed_words_never_overlap`.
- Unit tests sit in the module they test; `tests/` holds what crosses modules or runs a whole program.
- Fast algorithms are compared with a deliberately simple version in `crates/core/tests/support`. Keep that version naive, as it is the specification.
- `rows_per_band` leaves small images in one piece. Tests about threading need at least 1100 × 900 pixels to be split.
- A bug fix starts with a test that fails.
- GUI tests drive `App` through `egui_kittest` by label and wait for a visible text instead of a fixed time. The test harness panics on characters the interface font lacks; the real application draws a box.
