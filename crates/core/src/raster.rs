//! Pixel storage with one or three channels.

use image::{DynamicImage, Rgba};
use rayon::prelude::*;

use crate::bands::rows_per_band;

/// An image with `C` bytes per pixel, stored row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raster<const C: usize> {
    width: usize,
    height: usize,
    pixels: Vec<[u8; C]>,
}

impl<const C: usize> Raster<C> {
    /// Creates an image filled with one colour.
    pub fn filled(width: usize, height: usize, color: [u8; C]) -> Self {
        Self::from_rows(width, height, |_, row| row.fill(color))
    }

    /// Creates an image by computing every pixel from its position.
    pub fn from_fn(
        width: usize,
        height: usize,
        pixel: impl Fn(usize, usize) -> [u8; C] + Sync,
    ) -> Self {
        Self::from_rows(width, height, |y, row| {
            for (x, output) in row.iter_mut().enumerate() {
                *output = pixel(x, y);
            }
        })
    }

    /// Creates an image by filling every row, given its position.
    ///
    /// Memory is slow to use for the first time, so even plain rows are worth sharing.
    fn from_rows(width: usize, height: usize, fill: impl Fn(usize, &mut [[u8; C]]) + Sync) -> Self {
        let mut pixels = vec![[0; C]; width * height];
        let band_rows = rows_per_band(width, height);

        pixels.par_chunks_mut((band_rows * width).max(1)).enumerate().for_each(|(band, pixels)| {
            for (index, row) in pixels.chunks_exact_mut(width).enumerate() {
                fill(band * band_rows + index, row);
            }
        });

        Self { width, height, pixels }
    }

    /// Replaces all pixels by one colour.
    pub fn fill(&mut self, color: [u8; C]) {
        let band_rows = rows_per_band(self.width, self.height);
        let bands = self.pixels.par_chunks_mut((band_rows * self.width).max(1));

        bands.for_each(|pixels| pixels.fill(color));
    }

    /// Enlarges the image by a whole number, blending between pixels.
    pub fn enlarged(self, factor: usize) -> Self {
        if factor == 1 {
            return self;
        }

        let (width, height) = (self.width * factor, self.height * factor);
        let columns: Vec<_> = (0..width).map(|x| Blend::new(x, factor, self.width)).collect();

        Self::from_rows(width, height, |y, output| {
            let vertical = Blend::new(y, factor, self.height);
            let (upper, lower) = (self.row(vertical.first), self.row(vertical.second));

            for (pixel, horizontal) in output.iter_mut().zip(&columns) {
                let above = horizontal.mix(upper);
                let below = horizontal.mix(lower);
                *pixel =
                    std::array::from_fn(|channel| vertical.finish(above[channel], below[channel]));
            }
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// One row of pixels.
    pub fn row(&self, y: usize) -> &[[u8; C]] {
        &self.pixels[y * self.width..][..self.width]
    }

    /// All pixels, row by row.
    pub fn pixels_mut(&mut self) -> &mut [[u8; C]] {
        &mut self.pixels
    }

    /// All channel values, row by row.
    pub fn as_bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }

    /// Turns the image into its channel values without copying them.
    pub fn into_bytes(self) -> Vec<u8> {
        self.pixels.into_flattened()
    }

    /// Mean colour of a box.
    pub fn mean(&self, x: usize, y: usize, width: usize, height: usize) -> [u8; C] {
        let mut sums = [0u64; C];

        for row in y..y + height {
            for pixel in &self.row(row)[x..x + width] {
                for (sum, &value) in sums.iter_mut().zip(pixel) {
                    *sum += u64::from(value);
                }
            }
        }

        let count = (width * height) as u64;
        sums.map(|sum| (sum / count) as u8)
    }
}

/// The two neighbours an enlarged pixel lies between, and their weights.
struct Blend {
    first: usize,
    second: usize,
    first_weight: u32,
    second_weight: u32,
}

impl Blend {
    /// Weights add up to twice the factor, which keeps them whole numbers.
    fn new(position: usize, factor: usize, length: usize) -> Self {
        // Distance between pixel centres, in units of half an enlarged pixel.
        let step = 2 * factor;
        let distance = 2 * position + 1 + factor;
        let (index, second_weight) = (distance / step, distance % step);

        Self {
            first: index.saturating_sub(1),
            second: index.min(length - 1),
            first_weight: (step - second_weight) as u32,
            second_weight: second_weight as u32,
        }
    }

    /// Mixes the two neighbours of a row, scaled up by the sum of the weights.
    fn mix<const C: usize>(&self, row: &[[u8; C]]) -> [u32; C] {
        let (first, second) = (row[self.first], row[self.second]);

        std::array::from_fn(|channel| self.weigh(first[channel].into(), second[channel].into()))
    }

    /// Mixes two results of [`Self::mix`] and scales them back down.
    fn finish(&self, first: u32, second: u32) -> u8 {
        let whole = (self.first_weight + self.second_weight).pow(2);

        ((self.weigh(first, second) + whole / 2) / whole) as u8
    }

    fn weigh(&self, first: u32, second: u32) -> u32 {
        first * self.first_weight + second * self.second_weight
    }
}

/// Conversion between RGB and the channels a render works with.
pub trait Channels<const C: usize> {
    /// Converts an RGB colour.
    fn from_rgb(rgb: [u8; 3]) -> [u8; C];

    /// Converts back to RGB.
    fn to_rgb(color: [u8; C]) -> [u8; 3];

    /// Reads an image, placing transparent areas on top of `background`.
    fn read(image: &DynamicImage, background: [u8; 3]) -> Raster<C> {
        use image::GenericImageView;

        let convert = |Rgba([r, g, b, a]): Rgba<u8>| {
            let over = |value, behind| blend(behind, value, a);
            Self::from_rgb([over(r, background[0]), over(g, background[1]), over(b, background[2])])
        };

        Raster::from_fn(image.width() as usize, image.height() as usize, |x, y| {
            convert(image.get_pixel(x as u32, y as u32))
        })
    }
}

/// One channel holding the brightness.
pub struct Grey;

/// Red, green and blue.
pub struct Rgb;

impl Channels<1> for Grey {
    fn from_rgb([r, g, b]: [u8; 3]) -> [u8; 1] {
        let weighted = 11 * u32::from(r) + 16 * u32::from(g) + 5 * u32::from(b);
        [(weighted / 32) as u8]
    }

    fn to_rgb([value]: [u8; 1]) -> [u8; 3] {
        [value; 3]
    }
}

impl Channels<3> for Rgb {
    fn from_rgb(rgb: [u8; 3]) -> [u8; 3] {
        rgb
    }

    fn to_rgb(color: [u8; 3]) -> [u8; 3] {
        color
    }
}

/// Mixes `above` over `below`; an `alpha` of 255 yields `above`.
pub fn blend(below: u8, above: u8, alpha: u8) -> u8 {
    // At most 255 × 255 + 127, which just fits. Small numbers allow blending many pixels at once.
    let alpha = u16::from(alpha);
    let mixed = u16::from(above) * alpha + u16::from(below) * (255 - alpha);

    ((mixed + 127) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_covers_only_the_box() {
        let raster = Raster::from_fn(4, 3, |x, _| [if x < 2 { 10 } else { 200 }]);

        assert_eq!(raster.mean(0, 0, 2, 3), [10]);
        assert_eq!(raster.mean(1, 1, 2, 2), [105]);
    }

    #[test]
    fn enlarging_blends_evenly() {
        let raster = Raster::from_fn(2, 1, |x, _| [if x == 0 { 0 } else { 200 }]);

        assert_eq!(raster.clone().enlarged(2).row(0), [[0], [50], [150], [200]]);
        assert_eq!(raster.clone().enlarged(3).row(2), [[0], [0], [67], [133], [200], [200]]);
        assert_eq!(raster.clone().enlarged(1), raster);
    }

    #[test]
    fn grey_keeps_black_and_white() {
        assert_eq!(Grey::from_rgb([0; 3]), [0]);
        assert_eq!(Grey::from_rgb([255; 3]), [255]);
    }

    #[test]
    fn transparent_pixels_show_the_background() {
        let image =
            DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(1, 1, Rgba([9, 9, 9, 0])));

        assert_eq!(Rgb::read(&image, [1, 2, 3]).row(0), [[1, 2, 3]]);
    }

    #[test]
    fn blend_is_exact_at_both_ends() {
        assert_eq!(blend(7, 201, 0), 7);
        assert_eq!(blend(7, 201, 255), 201);
    }
}
