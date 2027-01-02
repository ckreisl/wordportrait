//! Render settings and the pass schedule derived from them.

use crate::{
    error::{Error, Result},
    window::MAX_SIDE,
};

/// Highest detail that can be requested.
pub const MAX_DETAIL: u32 = 8;

/// Largest layout grid created by enlarging a photo, per requested detail.
///
/// Whoever asks for more detail accepts a longer render, so the limit grows with it.
const LAYOUT_PIXELS_PER_DETAIL: usize = 25_000_000;

/// Whether the artwork is drawn in shades of grey or in colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    /// Shades of grey.
    #[default]
    Grey,
    /// Full colour.
    Color,
}

/// All settings of a render.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderConfig {
    /// Words or phrases, used in rotation. Long lists are spread over the passes.
    pub words: Vec<String>,
    /// How often each word should appear compared to the others, in the order of the words.
    ///
    /// Without weights, words appear more often the shorter they are. The last pass fills
    /// gaps with any word, so the artwork can differ from the weights.
    pub weights: Option<Vec<f32>>,
    /// Grey or colour output.
    pub color_mode: ColorMode,
    /// RGB colour behind the words.
    pub background: [u8; 3],
    /// How many layout pixels, per side, each photo pixel is split into.
    ///
    /// Reduced for large photos, see [`RenderConfig::effective_detail`].
    pub detail: u32,
    /// Largest font size as a fraction of the image height.
    pub start_size: f32,
    /// Smallest font size in layout pixels.
    pub min_size: f32,
    /// Fraction by which the font shrinks after each pass.
    pub shrink: f32,
    /// Highest colour variance under a word in the first pass.
    pub evenness_start: f32,
    /// Highest colour variance under a word in the last pass.
    pub evenness_end: f32,
    /// Smallest difference to the background that is worth drawing.
    pub min_contrast: u8,
    /// How far word colours move away from the background, from 0 to 1.
    pub brighten: f32,
    /// Output size as a multiple of the photo size. Follows the detail if not set.
    ///
    /// Enlarged artworks can have up to 400 megapixels.
    pub scale: Option<u32>,
    /// Largest accepted input image, in megapixels.
    pub max_megapixels: f64,
    /// Whether to use all processor cores. Never changes the result.
    pub parallel: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            words: vec!["Genius".to_owned()],
            weights: None,
            color_mode: ColorMode::Grey,
            background: [0, 0, 0],
            detail: 2,
            start_size: 0.03,
            min_size: 4.0,
            shrink: 0.07,
            evenness_start: 35.0,
            evenness_end: 550.0,
            min_contrast: 13,
            brighten: 0.0,
            scale: None,
            max_megapixels: 25.0,
            parallel: true,
        }
    }
}

/// Settings of one pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    /// Font size in pixels.
    pub font_size: f32,
    /// Boxes with a colour variance at or above this are rejected.
    pub max_variance: f32,
    /// Whether any word may be used to fill gaps, even if that upsets the weights.
    pub fills_gaps: bool,
}

impl RenderConfig {
    /// Checks that every setting is within its valid range.
    pub fn validate(&self) -> Result<()> {
        let has_words = !self.words.is_empty() && self.words.iter().all(|w| !w.trim().is_empty());

        let has_weights = self.weights.as_ref().is_none_or(|weights| {
            weights.len() == self.words.len()
                && weights.iter().all(|&weight| in_range(weight, 0.0, f32::MAX))
        });

        let checks = [
            (has_words, "text", "needs at least one word, and none may be blank"),
            (has_weights, "weights", "needs one number above 0 for every word"),
            (in_range(self.start_size, 0.0, 1.0), "start_size", "must be above 0 and at most 1"),
            ((1.0..=10_000.0).contains(&self.min_size), "min_size", "must be from 1 to 10000"),
            (in_range(self.shrink, 0.001, 0.9), "shrink", "must be above 0.001 and at most 0.9"),
            (in_range(self.evenness_start, 0.0, f32::MAX), "evenness_start", "must be above 0"),
            (in_range(self.evenness_end, 0.0, f32::MAX), "evenness_end", "must be above 0"),
            ((1..=MAX_DETAIL).contains(&self.detail), "detail", "must be from 1 to 8"),
            ((0.0..=1.0).contains(&self.brighten), "brighten", "must be from 0 to 1"),
            (self.scale.is_none_or(|s| (1..=8).contains(&s)), "scale", "must be from 1 to 8"),
            (self.max_megapixels > 0.0, "max_megapixels", "must be above 0"),
        ];

        match checks.into_iter().find(|(valid, ..)| !valid) {
            Some((_, name, reason)) => Err(Error::InvalidSetting { name, reason }),
            None => Ok(()),
        }
    }

    /// The weights, if there are several words to balance.
    pub fn balancing_weights(&self) -> Option<&[f32]> {
        self.weights.as_deref().filter(|weights| weights.len() > 1)
    }

    /// The detail used for a photo of the given size.
    ///
    /// Large photos already have fine detail, so the layout grid is limited to
    /// save time and memory.
    pub fn effective_detail(&self, width: usize, height: usize) -> usize {
        let max_pixels = LAYOUT_PIXELS_PER_DETAIL * self.detail as usize;
        let fits = |detail: &usize| {
            width * height * detail * detail <= max_pixels && width.max(height) * detail <= MAX_SIDE
        };

        (1..=self.detail as usize).rev().find(fits).unwrap_or(1)
    }

    /// Lists the passes for an image of the given height, largest font first.
    ///
    /// Small images get a single pass at the smallest font size.
    pub fn passes(&self, image_height: usize) -> Vec<Pass> {
        let start = (image_height as f32 * self.start_size).max(self.min_size);
        let sizes: Vec<f32> =
            std::iter::successors(Some(start), |size| Some(size * (1.0 - self.shrink)))
                .take_while(|&size| size >= self.min_size)
                .collect();

        let last_index = sizes.len() - 1;
        let steps = last_index.max(1) as f32;
        let evenness_range = self.evenness_end - self.evenness_start;

        sizes
            .into_iter()
            .enumerate()
            .map(|(index, font_size)| Pass {
                font_size,
                max_variance: self.evenness_start + evenness_range * (index as f32 / steps),
                fills_gaps: index == last_index,
            })
            .collect()
    }
}

/// Whether `value` lies in `(above, up_to]`. False for NaN.
fn in_range(value: f32, above: f32, up_to: f32) -> bool {
    value > above && value <= up_to
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert_eq!(RenderConfig::default().validate(), Ok(()));
    }

    #[test]
    fn invalid_settings_are_named() {
        let cases = [
            ("text", RenderConfig { words: vec![], ..Default::default() }),
            ("text", RenderConfig { words: vec![" ".into()], ..Default::default() }),
            ("weights", RenderConfig { weights: Some(vec![1.0, 1.0]), ..Default::default() }),
            ("weights", RenderConfig { weights: Some(vec![0.0]), ..Default::default() }),
            ("weights", RenderConfig { weights: Some(vec![f32::NAN]), ..Default::default() }),
            ("start_size", RenderConfig { start_size: f32::NAN, ..Default::default() }),
            ("min_size", RenderConfig { min_size: 0.995, ..Default::default() }),
            ("shrink", RenderConfig { shrink: 0.0, ..Default::default() }),
            ("detail", RenderConfig { detail: MAX_DETAIL + 1, ..Default::default() }),
            ("scale", RenderConfig { scale: Some(0), ..Default::default() }),
        ];

        for (expected, config) in cases {
            let Err(Error::InvalidSetting { name, .. }) = config.validate() else {
                panic!("{expected} should be rejected");
            };
            assert_eq!(name, expected);
        }
    }

    #[test]
    fn passes_shrink_the_font_and_relax_the_evenness() {
        let passes = RenderConfig::default().passes(1600);

        assert_eq!(passes[0], Pass { font_size: 48.0, max_variance: 35.0, fills_gaps: false });
        assert_eq!(passes.last().unwrap().max_variance, 550.0);
        assert!(passes.last().unwrap().font_size >= 4.0);
        assert!(passes.is_sorted_by(|a, b| a.font_size > b.font_size));
        assert!((30..40).contains(&passes.len()));
    }

    #[test]
    fn only_the_last_pass_fills_gaps() {
        for image_height in [10, 1600] {
            let passes = RenderConfig::default().passes(image_height);
            let (last, others) = passes.split_last().unwrap();

            assert!(last.fills_gaps);
            assert!(others.iter().all(|pass| !pass.fills_gaps));
        }
    }

    #[test]
    fn detail_is_reduced_for_large_photos() {
        let effective = |detail, width, height| {
            RenderConfig { detail, ..Default::default() }.effective_detail(width, height)
        };

        assert_eq!(effective(8, 1000, 1000), 8);
        assert_eq!(effective(8, 4000, 3000), 4);
        assert_eq!(effective(4, 4000, 3000), 2);
        assert_eq!(effective(2, 6000, 4000), 1);
        assert_eq!(effective(8, 60_000, 10), 1);
    }

    #[test]
    fn requesting_more_detail_never_gives_less() {
        for (width, height) in [(800, 600), (3000, 2000), (4000, 3000), (6000, 4000)] {
            let details = (1..=MAX_DETAIL).map(|detail| {
                RenderConfig { detail, ..Default::default() }.effective_detail(width, height)
            });

            assert!(details.is_sorted(), "{width} × {height}");
        }
    }

    #[test]
    fn tiny_images_get_one_pass() {
        assert_eq!(RenderConfig::default().passes(10).len(), 1);
    }
}
