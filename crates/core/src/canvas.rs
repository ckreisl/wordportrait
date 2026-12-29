//! Draws placed words.

use std::collections::BTreeMap;

use rayon::prelude::*;

use crate::{
    bands::rows_per_band,
    layout::Placement,
    raster::{Raster, blend},
    text::GlyphMask,
};

/// The output image. Its size may differ from the layout grid.
pub struct Canvas<const C: usize> {
    raster: Raster<C>,
    scale: f32,
}

impl<const C: usize> Canvas<C> {
    /// Creates an empty canvas.
    ///
    /// `scale` is the size of a layout pixel in canvas pixels.
    pub fn new(width: usize, height: usize, scale: f32, background: [u8; C]) -> Self {
        Self { raster: Raster::filled(width, height, background), scale }
    }

    /// Removes everything that was drawn. Faster than a new canvas, whose memory is slow to
    /// use for the first time.
    pub fn clear(&mut self, background: [u8; C]) {
        self.raster.fill(background);
    }

    /// The image drawn so far.
    pub fn raster(&self) -> &Raster<C> {
        &self.raster
    }

    /// Turns the canvas into its image.
    pub fn into_raster(self) -> Raster<C> {
        self.raster
    }

    /// Draws words. `masks` holds every placed word, rendered at output size.
    pub fn draw(&mut self, placements: &[Placement<C>], masks: &BTreeMap<usize, GlyphMask>) {
        if placements.is_empty() {
            return;
        }

        let scale = self.scale;
        let to_canvas = |position: i32| (position as f32 * scale).round() as i32;
        let (width, height) = (self.raster.width(), self.raster.height());

        let drawn_pixels: usize =
            placements.iter().map(|placement| masks[&placement.word].area()).sum();
        let band_rows = rows_per_band(drawn_pixels.div_ceil(height), height);

        self.raster.pixels_mut().par_chunks_mut(band_rows * width).enumerate().for_each(
            |(band, pixels)| {
                let mut target = Band { top: (band * band_rows) as i32, width, pixels };

                for placement in placements {
                    let mask = &masks[&placement.word];
                    let left = to_canvas(placement.x) + mask.left;
                    let top = to_canvas(placement.y) + mask.top;
                    target.draw(mask, left, top, placement.color);
                }
            },
        );
    }
}

/// Some consecutive rows of the canvas.
struct Band<'a, const C: usize> {
    top: i32,
    width: usize,
    pixels: &'a mut [[u8; C]],
}

impl<const C: usize> Band<'_, C> {
    /// Draws the part of a mask that lies within the band.
    fn draw(&mut self, mask: &GlyphMask, left: i32, top: i32, color: [u8; C]) {
        let rows = (self.pixels.len() / self.width) as i32;
        let offset = top - self.top;

        let first = (-offset).max(0);
        let last = (rows - offset).min(mask.height as i32);

        let skipped = ((-left).max(0) as usize).min(mask.width);
        let start = (left.max(0) as usize).min(self.width);

        for mask_y in first..last {
            let row = &mut self.pixels[(offset + mask_y) as usize * self.width..][..self.width];
            let coverage = &mask.row(mask_y as usize)[skipped..];

            for (pixel, &alpha) in row[start..].iter_mut().zip(coverage) {
                for (value, above) in pixel.iter_mut().zip(color) {
                    *value = blend(*value, above, alpha);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Font;

    #[test]
    fn words_are_clipped_at_the_border() {
        let mask = Font::default().rasterize("M", 30.0);
        let mut canvas = Canvas::new(20, 20, 1.0, [0]);
        let corners = [(-10, 5), (15, 5), (-10, 35), (15, 35)];

        let placements = corners.map(|(x, y)| Placement { word: 0, x, y, color: [200] });
        canvas.draw(&placements, &BTreeMap::from([(0, mask)]));

        assert!(canvas.raster().as_bytes().contains(&200));
    }
}
