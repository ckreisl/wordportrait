//! Decides which word goes where.

use crate::{
    bitmap::{self, Bitmap},
    raster::Raster,
    text::SizedWord,
    turns::Turns,
};

/// A word placed on the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement<const C: usize> {
    /// Index of the word in the word list.
    pub word: usize,
    /// Horizontal start of the baseline, in layout pixels.
    pub x: i32,
    /// Vertical position of the baseline, in layout pixels.
    pub y: i32,
    /// Colour of the word.
    pub color: [u8; C],
}

/// A word of the current pass and the places it may go to.
pub struct Offer<'a> {
    /// The word.
    pub word: &'a SizedWord,
    /// Corners of all boxes that were suitable before the pass. Only words placed
    /// during the pass still have to be avoided.
    pub candidates: &'a Bitmap,
}

/// Places words in reading order and remembers the pixels they cover.
pub struct Layout {
    occupied: Bitmap,
    turns: Turns,
}

impl Layout {
    /// Starts with a completely free area. The words take turns.
    pub fn new(width: usize, height: usize) -> Self {
        Self { occupied: Bitmap::new(width, height), turns: Turns::new(None) }
    }

    /// Makes words appear in proportion to `weights`, which has one entry per word.
    pub fn balanced(self, weights: Option<&[f32]>) -> Self {
        Self { turns: Turns::new(weights), ..self }
    }

    /// The pixels covered so far.
    pub fn occupied(&self) -> &Bitmap {
        &self.occupied
    }

    /// Fills the area with words of one size.
    ///
    /// `offers` has one entry per word of the word list, or `None` for words that
    /// cannot be placed at this size. In a balanced layout, spots stay free if only
    /// words that are ahead of their share fit there.
    pub fn place_pass<const C: usize>(
        &mut self,
        source: &Raster<C>,
        offers: &[Option<Offer<'_>>],
    ) -> Vec<Placement<C>> {
        self.scan(source, offers, false)
    }

    /// Like [`Self::place_pass`], but uses every spot, whatever word fits there.
    pub fn fill_gaps<const C: usize>(
        &mut self,
        source: &Raster<C>,
        offers: &[Option<Offer<'_>>],
    ) -> Vec<Placement<C>> {
        self.scan(source, offers, true)
    }

    fn scan<const C: usize>(
        &mut self,
        source: &Raster<C>,
        offers: &[Option<Offer<'_>>],
        fills_gaps: bool,
    ) -> Vec<Placement<C>> {
        let available: Vec<_> = offers.iter().map(Option::is_some).collect();
        self.turns.start_scan(&available, fills_gaps);

        let mut placements = Vec::new();
        let mut columns = ColumnBlocks::new(source.width());

        for y in 0..source.height() {
            let mut from = 0;

            while let Some((index, word, x)) = self.next_fit(offers, &columns, y, from) {
                self.cover(word, x, y, &mut columns);
                placements.push(Placement {
                    word: index,
                    x: (x + word.padding) as i32 - word.mask.left,
                    y: (y + word.padding) as i32 - word.mask.top,
                    color: source.mean(x, y, word.box_width(), word.box_height()),
                });

                from = x + 1;
                self.turns.placed(index);
            }
        }

        placements
    }

    /// Finds the next free box in row `y`, trying the words in the order of their turns.
    fn next_fit<'a>(
        &self,
        offers: &[Option<Offer<'a>>],
        columns: &ColumnBlocks,
        y: usize,
        from: usize,
    ) -> Option<(usize, &'a SizedWord, usize)> {
        self.turns.order().find_map(|index| {
            let Offer { word, candidates } = offers[index].as_ref()?;
            let x = columns.first_fit(candidates.row(y), word.box_width(), y, from)?;
            Some((index, *word, x))
        })
    }

    fn cover(&mut self, word: &SizedWord, x: usize, y: usize, columns: &mut ColumnBlocks) {
        let (x, y) = (x + word.padding, y + word.padding);

        self.occupied.add(&word.covered, x, y);
        columns.block(x, y, &word.depths);
    }
}

/// How far down the words of the current pass reach, per column.
///
/// Rows are visited top to bottom, so one number per column is enough.
struct ColumnBlocks {
    free_from: Vec<u32>,
}

impl ColumnBlocks {
    fn new(width: usize) -> Self {
        Self { free_from: vec![0; width] }
    }

    /// Blocks columns from `x` on, each down to its depth below row `y`.
    fn block(&mut self, x: usize, y: usize, depths: &[u32]) {
        for (free_from, &depth) in self.free_from[x..].iter_mut().zip(depths) {
            if depth > 0 {
                *free_from = (*free_from).max(y as u32 + depth);
            }
        }
    }

    /// First candidate at or after `from` whose columns are all free at row `y`.
    fn first_fit(&self, candidates: &[u64], width: usize, y: usize, from: usize) -> Option<usize> {
        let mut from = from;

        loop {
            let x = bitmap::next_set(candidates, from)?;
            let blocker =
                self.free_from[x..x + width].iter().rposition(|&free_from| free_from > y as u32);

            match blocker {
                Some(offset) => from = x + offset + 1,
                None => return Some(x),
            }
        }
    }
}
