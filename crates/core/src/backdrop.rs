//! Shows the photo behind the words of an animation while it fades out.

use image::{
    DynamicImage, Rgb as Pixel, RgbImage,
    imageops::{FilterType, resize},
};
use rayon::prelude::*;

use crate::{
    camera::View,
    config::ColorMode,
    raster::{Channels, Grey, Rgb, blend},
};

/// The photo in the colours of the artwork.
pub struct Backdrop {
    photo: RgbImage,
    /// Pixels of `photo` per pixel of the original.
    scale: f32,
}

impl Backdrop {
    /// Prepares a photo that is shown with up to `scale` pixels per photo pixel.
    pub fn new(
        photo: &DynamicImage,
        background: [u8; 3],
        color_mode: ColorMode,
        scale: f32,
    ) -> Self {
        let (width, height) = (photo.width(), photo.height());
        let pixels = Rgb::read(photo, background).into_bytes();
        let mut photo = RgbImage::from_raw(width, height, pixels).expect("the size is unchanged");

        if color_mode == ColorMode::Grey {
            photo.pixels_mut().for_each(|pixel| pixel.0 = Grey::to_rgb(Grey::from_rgb(pixel.0)));
        }
        // Without this, large photos would flicker as pixels are left out.
        if scale < 1.0 {
            let shrink = |side: u32| ((side as f32 * scale).round() as u32).max(1);
            photo = resize(&photo, shrink(width), shrink(height), FilterType::Triangle);
        }

        Self { scale: photo.width() as f32 / width as f32, photo }
    }

    /// Mixes the photo into a frame, from 0 (invisible) to 1 (covers everything).
    ///
    /// `view` tells where the photo lies on the canvas, whose pixels are `oversampling` times
    /// as many per side as those of the frame.
    pub fn mix_into(&self, frame: &mut RgbImage, view: View, oversampling: usize, strength: f32) {
        let alpha = (strength * 255.0).round() as u8;
        let row_bytes = 3 * frame.width() as usize;
        let to_canvas = |position: usize| (position as f32 + 0.5) * oversampling as f32;

        frame.par_chunks_exact_mut(row_bytes).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let (photo_x, photo_y) = view.photo_position((to_canvas(x), to_canvas(y)));

                if let Some(color) = self.color(photo_x * self.scale, photo_y * self.scale) {
                    *pixel = std::array::from_fn(|index| blend(pixel[index], color[index], alpha));
                }
            }
        });
    }

    /// The colour at a position, blended between pixels, or `None` outside the photo.
    fn color(&self, x: f32, y: f32) -> Option<[u8; 3]> {
        let (width, height) = (self.photo.width(), self.photo.height());
        if x < 0.0 || y < 0.0 || x >= width as f32 || y >= height as f32 {
            return None;
        }

        // Pixel centres lie half a pixel away from the corners.
        let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
        let (left, top) = (x as u32, y as u32);
        let (right, bottom) = ((left + 1).min(width - 1), (top + 1).min(height - 1));
        let weight = |position: f32| (position.fract() * 255.0) as u8;
        let mix = |Pixel(a): &Pixel<u8>, Pixel(b): &Pixel<u8>, weight| {
            Pixel(std::array::from_fn(|index| blend(a[index], b[index], weight)))
        };

        let at = |x, y| self.photo.get_pixel(x, y);
        let above = mix(at(left, top), at(right, top), weight(x));
        let below = mix(at(left, bottom), at(right, bottom), weight(x));
        Some(mix(&above, &below, weight(y)).0)
    }
}
