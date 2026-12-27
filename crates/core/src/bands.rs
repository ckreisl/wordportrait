//! Splits images into bands of rows for parallel work.

/// Smaller bands cost more to coordinate than they save.
const MIN_PIXELS: usize = 1 << 18;

/// More bands than threads, so that threads with little work can take over more.
/// Each band has some work of its own, so many small ones are slower again.
const BANDS_PER_THREAD: usize = 2;

/// Number of rows per band for the current `rayon` pool.
///
/// `pixels_per_row` counts only pixels that are worked on. Waking a thread can
/// take milliseconds, so little work on a large image stays in one piece.
pub fn rows_per_band(pixels_per_row: usize, height: usize) -> usize {
    let threads = rayon::current_num_threads();
    let bands = if threads == 1 { 1 } else { threads * BANDS_PER_THREAD };

    height.div_ceil(bands).max(MIN_PIXELS.div_ceil(pixels_per_row.max(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_images_are_not_split() {
        assert!(rows_per_band(300, 200) >= 200);
    }
}
