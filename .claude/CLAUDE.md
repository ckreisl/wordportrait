# wordportrait

Rebuilds a photo out of words: each pass uses one font size, from large to small, and places words where the photo is evenly coloured and still free. Rust rewrite of the word part of the user's C++ project `artwork`.

## Boundaries

Dependencies point inwards: `cli`, `gui` → `files` → `core`.

- `core`: the renderer. Pure: takes images, fonts and settings as values, reports through `RenderObserver`, returns typed errors.
- `files`: everything that touches the disk and is needed by both user interfaces.
- `cli`, `gui`: translate user input into a `RenderConfig` and show the result.

New behaviour goes into the innermost crate that can own it without breaking its line above.

## Definition of done

`make check` passes. The pre-commit hook runs the same on the staged files; when it fails, fix the cause. Raising a limit, adding `#[allow]` outside tests, or `--no-verify` is the user's decision.

Changes to placement or drawing also need a look at a rendered image (`visual-check` skill), since tests cannot judge quality. Changes to code that runs per pixel also need numbers (`benchmark` skill).

## Decisions behind the code

- Priorities when goals conflict: image quality, then speed. Matching the old C++ output is not a goal.
- The result is identical for any thread count. Threads search and draw; placing words is sequential because each word blocks later ones.
- Small, single-purpose modules; traits only where two real implementations exist.
- The GUI draws its own file dialog because the development machine (WSL) has no system one.
- MIT licensed. The C++ original is GPL with a co-author, so write from the described algorithm and leave its source uncopied.

Commit only when the user asks.
