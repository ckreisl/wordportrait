//! Colour sums of boxes in one row of positions.
//!
//! Instead of a summed-area table for the whole image, only sums per column are
//! kept. Moving down by one row and adding up any box then take constant time
//! per column and per box.

use std::ops::Range;

use crate::raster::Raster;

/// Longest supported image side; squared sums of a column stay below `u32::MAX`.
pub const MAX_SIDE: usize = 65_535;

/// Sum and squared sum of some pixels, per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sums<const C: usize> {
    /// Sum of the values.
    pub values: [u64; C],
    /// Sum of the squared values.
    pub squares: [u64; C],
}

impl<const C: usize> Sums<C> {
    const ZERO: Self = Self { values: [0; C], squares: [0; C] };
}

/// Per-column sums over the rows a box currently covers.
///
/// Values and squares are stored apart, which lets the compiler update several
/// columns with one instruction.
pub struct ColumnSums<const C: usize> {
    values: Vec<[u32; C]>,
    squares: Vec<[u32; C]>,
}

impl<const C: usize> ColumnSums<C> {
    /// Sums `height` rows starting at `y`.
    pub fn new(source: &Raster<C>, y: usize, height: usize) -> Self {
        let nothing = vec![[0; C]; source.width()];
        let mut sums =
            Self { values: vec![[0; C]; source.width()], squares: vec![[0; C]; source.width()] };

        for row in y..y + height {
            sums.slide(&nothing, source.row(row));
        }

        sums
    }

    /// Moves down by one row.
    pub fn slide(&mut self, leaving: &[[u8; C]], entering: &[[u8; C]]) {
        let sums = self.values.as_flattened_mut().iter_mut().zip(self.squares.as_flattened_mut());
        let pixels = leaving.as_flattened().iter().zip(entering.as_flattened());

        for ((value, square), (&old, &new)) in sums.zip(pixels) {
            let (old, new) = (i32::from(old), i32::from(new));
            let change = new - old;

            *value = value.wrapping_add_signed(change);
            // The same as new² - old², with one multiplication less.
            *square = square.wrapping_add_signed(change * (new + old));
        }
    }
}

/// Column sums added up from left to right.
pub struct RunningSums<const C: usize> {
    /// Entry `x` holds the sum of all columns before `x`, starting at some column.
    totals: Vec<Sums<C>>,
    /// Entries up to this one are valid.
    end: usize,
}

impl<const C: usize> RunningSums<C> {
    /// Prepares sums for rows of `width` columns.
    pub fn new(width: usize) -> Self {
        Self { totals: vec![Sums::ZERO; width + 1], end: 0 }
    }

    /// Forgets all sums, because the columns have changed.
    pub fn restart(&mut self) {
        self.end = 0;
    }

    /// Makes `range` available. Ranges must be added from left to right.
    pub fn add(&mut self, columns: &ColumnSums<C>, range: Range<usize>) {
        if range.start > self.end {
            self.totals[range.start] = Sums::ZERO;
            self.end = range.start;
        }

        let new = self.end..range.end.max(self.end);
        let mut total = self.totals[new.start];
        let sums = columns.values[new.clone()].iter().zip(&columns.squares[new.clone()]);

        for (entry, (values, squares)) in self.totals[new.start + 1..].iter_mut().zip(sums) {
            for channel in 0..C {
                total.values[channel] += u64::from(values[channel]);
                total.squares[channel] += u64::from(squares[channel]);
            }
            *entry = total;
        }

        self.end = new.end;
    }

    /// Sums over a range within one that was added.
    pub fn sums(&self, range: Range<usize>) -> Sums<C> {
        let (before, through) = (&self.totals[range.start], &self.totals[range.end]);

        Sums {
            values: std::array::from_fn(|channel| through.values[channel] - before.values[channel]),
            squares: std::array::from_fn(|channel| {
                through.squares[channel] - before.squares[channel]
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_match_a_direct_count() {
        let source = Raster::from_fn(23, 17, |x, y| [(x * 31 + y * y * 7) as u8, (x * y) as u8]);
        let height = 5;

        let mut columns = ColumnSums::new(&source, 0, height);
        let mut running = RunningSums::new(23);
        for y in 0..=17 - height {
            if y > 0 {
                columns.slide(source.row(y - 1), source.row(y + height - 1));
            }

            running.restart();
            // The first two ranges overlap, the last one leaves a gap.
            for range in [1..8, 5..11, 15..23] {
                running.add(&columns, range.clone());

                let direct = |channel: usize, power: u32| -> u64 {
                    let pixels = (y..y + height).flat_map(|y| &source.row(y)[range.clone()]);
                    pixels.map(|pixel| u64::from(pixel[channel]).pow(power)).sum()
                };
                let expected = Sums {
                    values: [direct(0, 1), direct(1, 1)],
                    squares: [direct(0, 2), direct(1, 2)],
                };
                assert_eq!(running.sums(range.clone()), expected, "row {y}, {range:?}");
            }
        }
    }
}
