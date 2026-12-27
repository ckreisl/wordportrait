//! Converts frames into textures.

use eframe::egui::{Color32, ColorImage};
use image::DynamicImage;
use wordportrait_core::{
    ColorMode, Frame,
    raster::{Channels, Rgb},
};

/// Longest side of a preview that is not replaced soon. Every graphics card supports it.
pub const FINAL_SIDE: usize = 4096;

/// Converts a photo, placing transparent areas on top of `background`.
pub fn photo_to_texture_image(photo: &DynamicImage, background: [u8; 3]) -> ColorImage {
    let raster = Rgb::read(photo, background);
    let frame = Frame {
        width: raster.width(),
        height: raster.height(),
        color_mode: ColorMode::Color,
        bytes: raster.as_bytes(),
    };

    to_texture_image(&frame, FINAL_SIDE)
}

/// Converts a frame, shrinking it so that no side is longer than `max_side`.
///
/// Pixels are averaged in square blocks, which keeps small words visible as tone.
pub fn to_texture_image(frame: &Frame<'_>, max_side: usize) -> ColorImage {
    let channels = match frame.color_mode {
        ColorMode::Grey => 1,
        ColorMode::Color => 3,
    };
    let block = frame.width.max(frame.height).div_ceil(max_side).max(1);
    let size = [frame.width.div_ceil(block), frame.height.div_ceil(block)];
    let row_bytes = frame.width * channels;

    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for rows in frame.bytes.chunks(block * row_bytes) {
        for x in 0..size[0] {
            let columns = x * block..((x + 1) * block).min(frame.width);
            pixels.push(average(rows, row_bytes, columns, channels));
        }
    }

    ColorImage::new(size, pixels)
}

fn average(
    rows: &[u8],
    row_bytes: usize,
    columns: std::ops::Range<usize>,
    channels: usize,
) -> Color32 {
    let mut sums = [0u32; 3];
    let mut count = 0;

    for row in rows.chunks_exact(row_bytes) {
        for pixel in row[columns.start * channels..columns.end * channels].chunks_exact(channels) {
            for (channel, sum) in sums.iter_mut().enumerate() {
                *sum += u32::from(pixel[channel % channels]);
            }
            count += 1;
        }
    }

    let [r, g, b] = sums.map(|sum| (sum / count) as u8);
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_frames_keep_their_size() {
        let bytes = [1, 2, 3, 4, 5, 6];
        let frame = Frame { width: 2, height: 1, color_mode: ColorMode::Color, bytes: &bytes };
        let image = to_texture_image(&frame, 100);

        assert_eq!(image.resolution(), [2, 1]);
        assert_eq!(image.pixels()[1], Color32::from_rgb(4, 5, 6));
    }

    #[test]
    fn large_frames_are_averaged() {
        let bytes = [0, 100, 7, 100, 200, 9, 50, 70, 1];
        let frame = Frame { width: 3, height: 3, color_mode: ColorMode::Grey, bytes: &bytes };
        let image = to_texture_image(&frame, 2);

        assert_eq!(image.resolution(), [2, 2]);
        assert_eq!(image.pixels(), [100, 8, 60, 1].map(Color32::from_gray));
    }
}
