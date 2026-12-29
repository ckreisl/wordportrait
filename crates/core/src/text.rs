//! Fonts, and words turned into pixels.

use std::fmt::Write;

use ab_glyph::{Font as _, FontArc, GlyphId, OutlineCurve, OutlinedGlyph, Point, PxScale, point};

use crate::{
    bitmap::Bitmap,
    error::{Error, Result},
};

const DEFAULT_FONT: &[u8] = include_bytes!("../assets/DejaVuSans-Bold.ttf");

/// Free space around a word, as a fraction of the font size.
const PADDING: f32 = 0.04;

/// A TTF or OTF font.
pub struct Font(FontArc);

impl Default for Font {
    /// The bundled DejaVu Sans Bold.
    fn default() -> Self {
        Self(FontArc::try_from_slice(DEFAULT_FONT).expect("the bundled font is valid"))
    }
}

impl Font {
    /// Parses the contents of a font file.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        FontArc::try_from_vec(bytes).map(Self).map_err(|_| Error::InvalidFont)
    }

    /// Checks that the font can draw every character of `text`, and that there is
    /// something to see.
    pub fn check_support(&self, text: &str) -> Result<()> {
        if let Some(missing) = text.chars().find(|&character| self.0.glyph_id(character).0 == 0) {
            return Err(Error::MissingGlyph(missing));
        }

        let is_visible = |character| self.0.outline(self.0.glyph_id(character)).is_some();
        if text.chars().any(is_visible) {
            Ok(())
        } else {
            Err(Error::InvisibleWord(text.to_owned()))
        }
    }

    /// Number of font units in a font size of 1.
    pub fn units_per_em(&self) -> f32 {
        units_per_em(&self.0)
    }

    /// Outlines `text` as SVG path data, in font units.
    pub fn svg_path(&self, text: &str) -> String {
        let mut path = String::new();

        for (id, offset) in arrange(&self.0, text) {
            let curves = self.0.outline(id).map(|outline| outline.curves).unwrap_or_default();
            let mut pen = None;

            for curve in curves {
                let (start, segment, end) = match curve {
                    OutlineCurve::Line(start, end) => (start, ("L", vec![end]), end),
                    OutlineCurve::Quad(start, a, end) => (start, ("Q", vec![a, end]), end),
                    OutlineCurve::Cubic(start, a, b, end) => (start, ("C", vec![a, b, end]), end),
                };

                if pen != Some(start) {
                    push_segment(&mut path, "M", &[start], offset);
                }
                push_segment(&mut path, segment.0, &segment.1, offset);
                pen = Some(end);
            }
        }

        path
    }

    /// Width and height of the mask that [`Self::rasterize`] would draw.
    pub fn measure(&self, text: &str, size: f32) -> (usize, usize) {
        let Bounds { width, height, .. } = self.bounds(text, size);

        (width, height)
    }

    /// Ink bounds relative to the baseline, without allocating a mask.
    pub(crate) fn bounds(&self, text: &str, size: f32) -> Bounds {
        Bounds::of(&outline(&self.0, text, size))
    }

    /// Draws `text` with a font size of `size` pixels.
    pub fn rasterize(&self, text: &str, size: f32) -> GlyphMask {
        let glyphs = outline(&self.0, text, size);
        let Bounds { left, top, width, height } = Bounds::of(&glyphs);
        let mut coverage = vec![0u8; width * height];

        for glyph in &glyphs {
            let bounds = glyph.px_bounds();
            let offset_x = (bounds.min.x as i32 - left) as usize;
            let offset_y = (bounds.min.y as i32 - top) as usize;

            glyph.draw(|x, y, amount| {
                let pixel = &mut coverage[(offset_y + y as usize) * width + offset_x + x as usize];
                let amount = (amount * 255.0).round().min(255.0) as u8;
                *pixel = pixel.saturating_add(amount);
            });
        }

        GlyphMask { left, top, width, height, coverage }
    }
}

/// The smallest box around some glyphs, relative to the start of the baseline.
pub(crate) struct Bounds {
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
}

impl Bounds {
    fn of(glyphs: &[OutlinedGlyph]) -> Self {
        let bounds = glyphs.iter().map(OutlinedGlyph::px_bounds);
        let left = bounds.clone().map(|b| b.min.x as i32).min().unwrap_or(0);
        let top = bounds.clone().map(|b| b.min.y as i32).min().unwrap_or(0);
        let right = bounds.clone().map(|b| b.max.x as i32).max().unwrap_or(0);
        let bottom = bounds.map(|b| b.max.y as i32).max().unwrap_or(0);

        Self { left, top, width: (right - left) as usize, height: (bottom - top) as usize }
    }
}

/// Appends an SVG path command. SVG counts downwards, fonts count upwards.
fn push_segment(path: &mut String, command: &str, points: &[Point], offset: f32) {
    path.push_str(command);

    for (index, point) in points.iter().enumerate() {
        let separator = if index == 0 { "" } else { " " };
        let (x, y) = ((point.x + offset).round() as i32, (-point.y).round() as i32);
        write!(path, "{separator}{x} {y}").expect("writing into memory succeeds");
    }
}

/// The pixels a word covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphMask {
    /// Distance from the start of the baseline to the left edge.
    pub left: i32,
    /// Distance from the baseline to the top edge; negative is above.
    pub top: i32,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    coverage: Vec<u8>,
}

impl GlyphMask {
    /// Number of pixels, covered or not.
    pub fn area(&self) -> usize {
        self.coverage.len()
    }

    /// One row of coverage values, from 0 (empty) to 255 (fully covered).
    pub fn row(&self, y: usize) -> &[u8] {
        &self.coverage[y * self.width..][..self.width]
    }
}

/// A word at a fixed size, together with the box it needs.
#[derive(Debug, Clone)]
pub struct SizedWord {
    /// The pixels of the word.
    pub mask: GlyphMask,
    /// Free space on every side of the word.
    pub padding: usize,
    /// The pixels of the mask that are covered at least partly.
    pub covered: Bitmap,
    /// For each column of the mask, the number of rows down to its lowest covered pixel.
    pub depths: Vec<u32>,
}

impl SizedWord {
    /// Draws `text` and reserves space around it.
    pub fn new(font: &Font, text: &str, size: f32) -> Self {
        let mask = font.rasterize(text, size);
        let mut covered = Bitmap::new(mask.width, mask.height);
        let mut depths = vec![0; mask.width];

        for y in 0..mask.height {
            for (x, _) in mask.row(y).iter().enumerate().filter(|&(_, &coverage)| coverage > 0) {
                covered.set(x, y);
                depths[x] = y as u32 + 1;
            }
        }

        Self { mask, padding: ((size * PADDING).round() as usize).max(1), covered, depths }
    }

    /// Whether the word covers at least one pixel. Tiny words may be too faint.
    pub fn is_visible(&self) -> bool {
        self.depths.iter().any(|&depth| depth > 0)
    }

    /// Width of the box in pixels.
    pub fn box_width(&self) -> usize {
        self.mask.width + 2 * self.padding
    }

    /// Height of the box in pixels.
    pub fn box_height(&self) -> usize {
        self.mask.height + 2 * self.padding
    }
}

/// Outlines the glyphs of `text` on a baseline that starts at the origin.
fn outline(font: &FontArc, text: &str, size: f32) -> Vec<OutlinedGlyph> {
    let pixels_per_unit = size / units_per_em(font);
    let scale = PxScale::from(font.height_unscaled() * pixels_per_unit);

    arrange(font, text)
        .filter_map(|(id, x)| {
            let position = point(x * pixels_per_unit, 0.0);
            font.outline_glyph(id.with_scale_and_position(scale, position))
        })
        .collect()
}

/// The glyphs of `text` with their horizontal positions, in font units.
fn arrange(font: &FontArc, text: &str) -> impl Iterator<Item = (GlyphId, f32)> {
    let mut cursor = 0.0;
    let mut previous = None;

    text.chars().map(move |character| {
        let id = font.glyph_id(character);
        let kerning = previous.map_or(0.0, |previous| font.kern_unscaled(previous, id));
        let position = cursor + kerning;

        cursor = position + font.h_advance_unscaled(id);
        previous = Some(id);
        (id, position)
    })
}

fn units_per_em(font: &FontArc) -> f32 {
    font.units_per_em().unwrap_or_else(|| font.height_unscaled())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_grow_with_the_font_size() {
        let font = Font::default();
        let (small, large) = (font.rasterize("Genius", 10.0), font.rasterize("Genius", 40.0));

        assert!(large.width > 3 * small.width);
        assert!(large.height > 3 * small.height);
        assert!((0..large.height).any(|y| large.row(y).contains(&255)));
    }

    #[test]
    fn masks_fit_tightly() {
        let mask = Font::default().rasterize("no", 40.0);

        assert!(mask.height < 30, "no room is kept for tall letters");
        assert!(mask.top < 0);
    }

    #[test]
    fn unsupported_characters_are_reported() {
        assert_eq!(Font::default().check_support("a漢"), Err(Error::MissingGlyph('漢')));
        assert_eq!(Font::default().check_support("Grüße you"), Ok(()));
    }

    #[test]
    fn measuring_matches_the_drawn_size() {
        let font = Font::default();

        for (text, size) in [("Genius", 31.7), ("jÄ", 8.0), ("two words", 100.0)] {
            let mask = font.rasterize(text, size);
            assert_eq!(font.measure(text, size), (mask.width, mask.height));
        }
    }

    #[test]
    fn broken_fonts_are_rejected() {
        assert_eq!(Font::from_bytes(vec![1, 2, 3]).err(), Some(Error::InvalidFont));
    }
}
