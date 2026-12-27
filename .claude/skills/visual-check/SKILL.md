---
name: visual-check
description: Render a photo and look at the result. Use after changing placement, drawing, fonts, colours or default settings, or when asked how the output looks.
---

# Look at the output

1. **Photo.** Use one the user names. Otherwise look for a portrait on this machine, or ask. Shapes with soft shading and fine detail, such as a face, show the most.
2. **Render before and after** into the scratchpad with the same options:

   ```sh
   cargo run --release --bin wordportrait -- photo.jpg --scale 1 -o <scratchpad>/after.png
   ```

   For the "before" image, build the last commit in a separate worktree.
3. **View both images** with the Read tool, then a crop at full size, as shrinking hides defects.
4. **Judge each point:**
   - The subject is recognisable, and edges follow the photo.
   - Words are readable and do not touch or overlap.
   - No visible rows, seams or empty patches in even areas.
   - Black and white backgrounds both work (`--background ffffff`).
   - `--mode color` and `-o out.svg` show the same picture.

Done when every point has a verdict. Show the user the file paths and name anything that got worse.
