//! Shared by tests and benchmarks: a synthetic portrait and a deliberately
//! simple search that serves as the reference.
#![allow(dead_code, missing_docs)]

use image::{DynamicImage, RgbImage};
use wordportrait_core::{bitmap::Bitmap, raster::Raster, search::Criteria};

/// A bright oval with soft shading, stripes and a dark background.
pub fn portrait(width: u32, height: u32) -> DynamicImage {
    let image = RgbImage::from_fn(width, height, |x, y| {
        let u = x as f32 / width as f32 * 2.0 - 1.0;
        let v = y as f32 / height as f32 * 2.0 - 1.0;
        let distance = (u * u * 1.8 + v * v).sqrt();

        let face = (1.0 - distance).max(0.0).sqrt();
        let stripes = 0.85 + 0.15 * (v * 25.0 + (u * 9.0).sin() * 2.0).sin();
        let light = face * stripes * (0.75 + 0.25 * u);

        image::Rgb([255.0, 205.0, 160.0].map(|tone| (light * tone) as u8))
    });

    image.into()
}

/// Checks every pixel of every box, like the original C++ program.
pub fn find_candidates_simple<const C: usize>(
    source: &Raster<C>,
    occupied: &Bitmap,
    criteria: &Criteria<C>,
) -> Bitmap {
    let mut candidates = Bitmap::new(source.width(), source.height());

    for y in 0..(source.height() + 1).saturating_sub(criteria.height) {
        for x in 0..(source.width() + 1).saturating_sub(criteria.width) {
            if is_free(occupied, x, y, criteria) && is_suitable(source, x, y, criteria) {
                candidates.set(x, y);
            }
        }
    }

    candidates
}

fn is_free<const C: usize>(occupied: &Bitmap, x: usize, y: usize, box_: &Criteria<C>) -> bool {
    (y..y + box_.height).all(|y| (x..x + box_.width).all(|x| !occupied.get(x, y)))
}

fn is_suitable<const C: usize>(
    source: &Raster<C>,
    x: usize,
    y: usize,
    criteria: &Criteria<C>,
) -> bool {
    let area = (criteria.width * criteria.height) as f64;
    let (mut is_even, mut is_visible) = (true, false);

    for channel in 0..C {
        let (mut sum, mut squares) = (0u64, 0u64);
        for row in y..y + criteria.height {
            for pixel in &source.row(row)[x..x + criteria.width] {
                let value = u64::from(pixel[channel]);
                sum += value;
                squares += value * value;
            }
        }

        let mean = sum as f64 / area;
        let variance = squares as f64 / area - mean * mean;
        is_even &= variance < criteria.max_variance;
        is_visible |=
            (mean - f64::from(criteria.background[channel])).abs() >= criteria.min_contrast;
    }

    is_even && is_visible
}
