//! Decides from colour sums which boxes can hold a word.

use crate::{search::Criteria, window::Sums};

/// Keep rounding from settling the matter for a group when one of its boxes is a close call.
const MARGIN: f64 = 1.0 + 1e-9;
const TOLERANCE: f64 = 1e-6;

/// The search criteria in terms of sums, which saves divisions.
///
/// With `n` pixels, mean = values / n and variance = squares / n - mean².
pub struct Limits<const C: usize> {
    height: f64,
    /// Pixels per box, called `n` here.
    area: f64,
    background: [f64; C],
    /// Highest variance, times n².
    variance: f64,
    /// Smallest contrast, as it is and times n.
    min_contrast: f64,
    contrast: f64,
    /// Highest sum of squared differences to the mean.
    spread: f64,
    /// Boxes with a lower sum of squared differences to the background are too faint.
    energy: f64,
}

impl<const C: usize> Limits<C> {
    /// Prepares the limits for boxes of one size.
    pub fn new(criteria: &Criteria<C>) -> Self {
        let area = (criteria.width * criteria.height) as f64;

        Self {
            height: criteria.height as f64,
            area,
            background: criteria.background.map(f64::from),
            variance: criteria.max_variance * area * area,
            min_contrast: criteria.min_contrast,
            contrast: criteria.min_contrast * area,
            spread: criteria.max_variance * area,
            energy: criteria.min_contrast.powi(2) * area,
        }
    }

    /// Whether a box is even and stands out from the background.
    pub fn accept(&self, sums: &Sums<C>) -> bool {
        let is_even = self
            .channels(sums)
            .all(|(value, square, _)| square * self.area - value * value < self.variance);
        let is_visible = self
            .channels(sums)
            .any(|(value, _, background)| (value - background * self.area).abs() >= self.contrast);

        is_even && is_visible
    }

    /// Whether every box that contains these `columns` is too uneven.
    ///
    /// Adding pixels never lowers the sum of squared differences to the mean.
    pub fn rejects_around(&self, sums: &Sums<C>, columns: usize) -> bool {
        let pixels = columns as f64 * self.height;

        self.channels(sums).any(|(value, square, _)| {
            square * pixels - value * value >= self.spread * pixels * MARGIN
        })
    }

    /// Whether every box within these `columns` is suitable or none is, if that is certain.
    pub fn judge_within(&self, sums: &Sums<C>, columns: usize) -> Option<bool> {
        let pixels = columns as f64 * self.height;
        let (mut is_even, mut is_visible, mut is_faint) = (true, false, true);

        for (value, square, background) in self.channels(sums) {
            let mean = value / pixels;
            let distance = (mean - background).abs();
            let spread = square - value * mean;

            // Leaving out pixels never raises the sum of squared differences.
            is_even &= spread * MARGIN < self.spread;
            // The mean of n pixels differs from the mean of all by at most √(spread / n).
            let deviation = (spread.max(0.0) / self.area).sqrt();
            is_visible |= distance - deviation > self.min_contrast + TOLERANCE;
            // The squared sum of n differences is at most n times the sum of their squares.
            is_faint &= (spread + distance * distance * pixels) * MARGIN < self.energy;
        }

        if is_faint { Some(false) } else { (is_even && is_visible).then_some(true) }
    }

    /// Sum, squared sum and background of every channel.
    fn channels(&self, sums: &Sums<C>) -> impl Iterator<Item = (f64, f64, f64)> {
        // Signed integers convert faster, and the sums stay far below their limit.
        let to_float = |sum: u64| sum as i64 as f64;

        (0..C).map(move |channel| {
            let (value, square) = (sums.values[channel], sums.squares[channel]);
            (to_float(value), to_float(square), self.background[channel])
        })
    }
}
