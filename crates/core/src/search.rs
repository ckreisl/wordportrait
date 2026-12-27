//! Finds every position where a box is free and evenly coloured.

use std::ops::Range;

use rayon::prelude::*;

use crate::{
    bands::rows_per_band,
    bitmap::{self, Bitmap},
    limits::Limits,
    raster::Raster,
    window::{ColumnSums, RunningSums},
};

/// What a box must look like to hold a word.
#[derive(Debug, Clone, Copy)]
pub struct Criteria<const C: usize> {
    /// Width of the box in pixels.
    pub width: usize,
    /// Height of the box in pixels.
    pub height: usize,
    /// Variance that every channel must stay below.
    pub max_variance: f64,
    /// Colour behind the words.
    pub background: [u8; C],
    /// Difference to the background that at least one channel must reach.
    pub min_contrast: f64,
}

/// Marks the top-left corner of every suitable box.
///
/// Bands of rows are searched independently on the current `rayon` pool, so the
/// result does not depend on the number of threads.
pub fn find_candidates<const C: usize>(
    source: &Raster<C>,
    occupied: &Bitmap,
    criteria: &Criteria<C>,
) -> Bitmap {
    let mut candidates = Bitmap::new(source.width(), source.height());

    let fits = criteria.width <= source.width() && criteria.height <= source.height();
    if !fits {
        return candidates;
    }

    let start_rows = source.height() - criteria.height + 1;
    let band_rows = rows_per_band(source.width(), start_rows).max(criteria.height);
    let stride = candidates.stride();

    candidates.words_mut()[..start_rows * stride]
        .par_chunks_mut(band_rows * stride)
        .enumerate()
        .for_each(|(band, output)| {
            search_band(source, occupied, criteria, band * band_rows, output);
        });

    candidates
}

/// Searches the rows of `output`, the first of which is row `top` of the image.
fn search_band<const C: usize>(
    source: &Raster<C>,
    occupied: &Bitmap,
    criteria: &Criteria<C>,
    top: usize,
    output: &mut [u64],
) {
    let &Criteria { width, height, .. } = criteria;
    let stride = occupied.stride();
    let rows = output.len() / stride;

    let mut blocked = occupied.rows(top, rows + height - 1).to_vec();
    bitmap::spread_up(&mut blocked, stride, height);

    let mut columns = ColumnSums::new(source, top, height);
    let mut boxes =
        BoxRow { limits: Limits::new(criteria), width, sums: RunningSums::new(source.width()) };

    for (index, (blocked, output)) in
        blocked.chunks_exact_mut(stride).zip(output.chunks_exact_mut(stride)).enumerate()
    {
        if index > 0 {
            let y = top + index;
            columns.slide(source.row(y - 1), source.row(y + height - 1));
        }

        bitmap::spread_left(blocked, width);
        boxes.sums.restart();

        for run in clear_runs(blocked, source.width() - width + 1) {
            boxes.search(&columns, run, output);
        }
    }
}

/// All boxes whose top edge lies in one row of the image.
struct BoxRow<const C: usize> {
    limits: Limits<C>,
    width: usize,
    sums: RunningSums<C>,
}

impl<const C: usize> BoxRow<C> {
    /// Marks the suitable ones among the free boxes that start in `run`.
    fn search(&mut self, columns: &ColumnSums<C>, run: Range<usize>, output: &mut [u64]) {
        self.sums.add(columns, run.start..run.end - 1 + self.width);

        // Boxes that start this close to each other have at least half their area in common.
        let group = self.width.div_ceil(2);
        for start in run.clone().step_by(group) {
            self.mark(start..run.end.min(start + group), output);
        }
    }

    /// Marks the suitable boxes that start in `starts`.
    ///
    /// The area that all boxes share and the area they cover together often settle
    /// the matter for all of them; otherwise each half is judged on its own.
    fn mark(&self, starts: Range<usize>, output: &mut [u64]) {
        let (first, last) = (starts.start, starts.end - 1);

        if first == last {
            if self.limits.accept(&self.sums.sums(first..first + self.width)) {
                bitmap::set_bit(output, first);
            }
            return;
        }

        let shared = last..first + self.width;
        if self.limits.rejects_around(&self.sums.sums(shared.clone()), shared.len()) {
            return;
        }

        let covered = first..last + self.width;
        match self.limits.judge_within(&self.sums.sums(covered.clone()), covered.len()) {
            Some(true) => bitmap::set_bits(output, starts),
            Some(false) => {}
            None => {
                let middle = first + starts.len() / 2;
                self.mark(first..middle, output);
                self.mark(middle..starts.end, output);
            }
        }
    }
}

/// Ranges of clear bits below `limit`.
fn clear_runs(row: &[u64], limit: usize) -> impl Iterator<Item = Range<usize>> {
    let mut position = 0;

    std::iter::from_fn(move || {
        let start = bitmap::next_clear(row, position).filter(|&start| start < limit)?;
        let end = bitmap::next_set(row, start).map_or(limit, |end| end.min(limit));
        position = end;
        Some(start..end)
    })
}
