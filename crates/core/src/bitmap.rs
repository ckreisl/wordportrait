//! One bit per pixel, processed 64 pixels at a time.

use std::ops::Range;

const BITS: usize = u64::BITS as usize;

/// A two-dimensional set of pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    width: usize,
    height: usize,
    stride: usize,
    words: Vec<u64>,
}

impl Bitmap {
    /// Creates an empty bitmap.
    pub fn new(width: usize, height: usize) -> Self {
        let stride = width.div_ceil(BITS);

        Self { width, height, stride, words: vec![0; stride * height] }
    }

    /// Width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Number of 64-bit words per row.
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// Adds a pixel.
    pub fn set(&mut self, x: usize, y: usize) {
        set_bit(&mut self.words[y * self.stride..][..self.stride], x);
    }

    /// Whether the pixel is in the set.
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.row(y)[x / BITS] >> (x % BITS) & 1 == 1
    }

    /// Adds all pixels of `other`, moved right by `x` and down by `y`.
    ///
    /// The moved pixels must lie within the bitmap.
    pub fn add(&mut self, other: &Self, x: usize, y: usize) {
        let (offset, bits) = (x / BITS, x % BITS);

        for index in 0..other.height {
            let row = &mut self.words[(y + index) * self.stride..][..self.stride];

            for (column, &word) in other.row(index).iter().enumerate() {
                row[offset + column] |= word << bits;

                let rest = if bits == 0 { 0 } else { word >> (BITS - bits) };
                if rest != 0 {
                    row[offset + column + 1] |= rest;
                }
            }
        }
    }

    /// The words of one row.
    pub fn row(&self, y: usize) -> &[u64] {
        self.rows(y, 1)
    }

    /// The words of `count` consecutive rows.
    pub fn rows(&self, y: usize, count: usize) -> &[u64] {
        &self.words[y * self.stride..][..count * self.stride]
    }

    /// The words of all rows.
    pub fn words_mut(&mut self) -> &mut [u64] {
        &mut self.words
    }
}

/// Sets bit `x` of a row.
pub fn set_bit(row: &mut [u64], x: usize) {
    row[x / BITS] |= 1 << (x % BITS);
}

/// Sets all bits of a row in `range`.
pub fn set_bits(row: &mut [u64], range: Range<usize>) {
    let mut position = range.start;

    while position < range.end {
        let (index, bit) = (position / BITS, position % BITS);
        let count = (BITS - bit).min(range.end - position);

        row[index] |= (u64::MAX >> (BITS - count)) << bit;
        position += count;
    }
}

/// Position of the first set bit at or after `from`.
pub fn next_set(row: &[u64], from: usize) -> Option<usize> {
    next_bit(row, from, |word| word)
}

/// Position of the first clear bit at or after `from`.
pub fn next_clear(row: &[u64], from: usize) -> Option<usize> {
    next_bit(row, from, |word| !word)
}

fn next_bit(row: &[u64], from: usize, view: impl Fn(u64) -> u64) -> Option<usize> {
    let first = from / BITS;
    let head = view(*row.get(first)?) & (u64::MAX << (from % BITS));

    if head != 0 {
        return Some(first * BITS + head.trailing_zeros() as usize);
    }

    row.iter()
        .enumerate()
        .skip(first + 1)
        .map(|(index, &word)| (index, view(word)))
        .find(|&(_, word)| word != 0)
        .map(|(index, word)| index * BITS + word.trailing_zeros() as usize)
}

/// Marks every row that has a set bit within the `span` rows starting at it.
///
/// The covered span doubles each round, so the cost grows only with the
/// logarithm of `span`.
pub fn spread_up(rows: &mut [u64], stride: usize, span: usize) {
    for step in doubling_steps(span) {
        let offset = step * stride;

        for index in 0..rows.len().saturating_sub(offset) {
            rows[index] |= rows[index + offset];
        }
    }
}

/// Marks every pixel that has a set bit within the `span` pixels starting at it.
pub fn spread_left(row: &mut [u64], span: usize) {
    for step in doubling_steps(span) {
        let (words, bits) = (step / BITS, step % BITS);

        for index in 0..row.len() - words.min(row.len()) {
            let near = row[index + words] >> bits;
            let far = match row.get(index + words + 1) {
                Some(word) if bits > 0 => word << (BITS - bits),
                _ => 0,
            };
            row[index] |= near | far;
        }
    }
}

/// Offsets that grow a covered span from 1 to `span`, at most doubling it.
fn doubling_steps(span: usize) -> impl Iterator<Item = usize> {
    let mut covered = 1;

    std::iter::from_fn(move || {
        let step = covered.min(span.saturating_sub(covered));
        covered += step;
        (step > 0).then_some(step)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sparse(width: usize, height: usize) -> Bitmap {
        let mut bitmap = Bitmap::new(width, height);
        for index in (0..width * height).step_by(97) {
            bitmap.set(index % width, index / width);
        }
        bitmap
    }

    #[test]
    fn next_bit_crosses_word_borders() {
        let mut bitmap = Bitmap::new(200, 1);
        bitmap.set(3, 0);
        bitmap.set(130, 0);

        assert_eq!(next_set(bitmap.row(0), 0), Some(3));
        assert_eq!(next_set(bitmap.row(0), 4), Some(130));
        assert_eq!(next_set(bitmap.row(0), 131), None);
        assert_eq!(next_clear(bitmap.row(0), 3), Some(4));
        assert_eq!(next_set(bitmap.row(0), 9999), None);
    }

    #[test]
    fn ranges_are_set_completely() {
        for range in [0..0, 3..4, 0..64, 60..70, 5..200, 128..192] {
            let mut bitmap = Bitmap::new(200, 1);
            set_bits(bitmap.words_mut(), range.clone());

            assert!((0..200).all(|x| bitmap.get(x, 0) == range.contains(&x)), "{range:?}");
        }
    }

    #[test]
    fn adding_moves_every_pixel() {
        for (x, y) in [(0, 0), (1, 2), (63, 0), (64, 5), (100, 3)] {
            let small = sparse(130, 12);
            let mut large = Bitmap::new(230, 17);
            large.set(229, 16);
            large.add(&small, x, y);

            for (column, row) in (0..17).flat_map(|row| (0..230).map(move |column| (column, row))) {
                let is_inside = (x..x + 130).contains(&column) && (y..y + 12).contains(&row);
                let expected =
                    (is_inside && small.get(column - x, row - y)) || (column, row) == (229, 16);
                assert_eq!(large.get(column, row), expected, "({column}, {row}) at ({x}, {y})");
            }
        }
    }

    #[test]
    fn spreading_left_matches_a_direct_check() {
        for span in [1, 2, 5, 63, 64, 65, 150, 400] {
            let source = sparse(300, 1);
            let mut spread = source.clone();
            spread_left(spread.words_mut(), span);

            for x in 0..300 {
                let expected = (x..(x + span).min(300)).any(|x| source.get(x, 0));
                assert_eq!(spread.get(x, 0), expected, "span {span}, x {x}");
            }
        }
    }

    #[test]
    fn spreading_up_matches_a_direct_check() {
        for span in [1, 2, 3, 7, 16, 50] {
            let source = sparse(70, 40);
            let mut spread = source.clone();
            let stride = spread.stride();
            spread_up(spread.words_mut(), stride, span);

            for (x, y) in (0..40).flat_map(|y| (0..70).map(move |x| (x, y))) {
                let expected = (y..(y + span).min(40)).any(|y| source.get(x, y));
                assert_eq!(spread.get(x, y), expected, "span {span}, ({x}, {y})");
            }
        }
    }
}
