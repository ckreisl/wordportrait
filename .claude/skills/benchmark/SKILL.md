---
name: benchmark
description: Measure whether a change made rendering faster or slower. Use after changing code in crates/core that runs per pixel, or when asked about speed or memory.
---

# Benchmark a change

Run measurements one at a time, with no other build running: they share the processor and distort each other.

1. **Baseline.** Measure the code without the change, in a separate worktree so that the working files stay untouched:

   ```sh
   export CARGO_TARGET_DIR="$PWD/target/bench"   # must be absolute
   git worktree add target/baseline HEAD
   (cd target/baseline && cargo bench -p wordportrait-core --bench components -- --save-baseline before)
   git worktree remove target/baseline
   ```

2. **Compare.** Measure the working files against it:

   ```sh
   export CARGO_TARGET_DIR="$PWD/target/bench"
   cargo bench -p wordportrait-core --bench components -- --baseline before
   ```

3. **Whole renders.** Repeat both steps with `--bench render`. Narrow it with a filter such as `'threads on/24MP'`; the full set takes a few minutes. Check 1MP as well as 24MP, since threading helps one and can hurt the other.
4. **Memory**, if data structures changed: `/usr/bin/time -v target/release/wordportrait …` and read "Maximum resident set size".

Report before and after with units. Differences below 5 % are noise unless they repeat. Done when every benchmark that got slower is explained or fixed.
