---
paths:
  - "crates/core/src/**"
---

# Performance

Reference on the development machine (Ryzen 7 7735U): 24 megapixels in grey take about 0.6 s and 85 MB, including loading and saving.

- Memory is proportional to the image: one raster per image, one bit per pixel for sets. Everything else is per row or per column. This is why `window.rs` keeps running sums for one row of boxes instead of storing a summed-area table, which took 16 bytes per pixel and channel.
- The cost of a position is independent of the box size. Loops over a whole box are for placed words only.
- `search.rs` settles most positions in groups, by the area all boxes share and the area they cover together. These tests must stay on the safe side: when in doubt, the group is split and each box is tested exactly.
- Parallel work goes through `rows_per_band`, which counts the pixels that are worked on. Waking all threads takes about 2.4 ms on WSL even if there is nothing to do, so a parallel step must be worth more than that. Prefer one step over all words to one step per word.
- The first write to new memory is slow. `Raster` fills images in parallel for this reason.
- Column sums are `u32`; `MAX_SIDE` guarantees they cannot overflow. Check that bound when changing what is summed.
