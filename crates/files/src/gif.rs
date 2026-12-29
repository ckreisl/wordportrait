//! Writes animations as GIF.
//!
//! All frames share one palette, so colours do not flicker, and store only what changed.

use std::io::Write;

use anyhow::Result;
use color_quant::NeuQuant;
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use wordportrait_core::{Animation, ColorMode, FrameFormat, bands::rows_per_band};

use crate::{Progress, save::Frames};

/// Size and speed of the frames.
pub const FORMAT: FrameFormat = FrameFormat { longest_side: 800, frames_per_second: 20 };

/// Hundredths of a second, the unit of time in GIF files, per frame.
const FRAME_DELAY: u32 = 100 / FORMAT.frames_per_second;

/// Marks pixels that stay as they were. As a grey value it is hardly ever needed.
const UNCHANGED: u8 = 1;

/// The quantiser looks at one in this many pixels, from 1 (best) to 30 (fastest).
const SAMPLING: i32 = 5;

/// Encodes an animation unless `progress` cancels it.
pub fn write(
    output: &mut impl Write,
    mut animation: Animation<'_>,
    color_mode: ColorMode,
    repeat: bool,
    progress: &Progress<'_>,
) -> Result<()> {
    let (width, height) = animation.size();
    let (width, height) = (u16::try_from(width)?, u16::try_from(height)?);
    let palette = match color_mode {
        ColorMode::Grey => Palette::Grey,
        ColorMode::Color => Palette::of(&animation.color_samples(), animation.background()),
    };

    let mut encoder = Encoder::new(output, width, height, &palette.colors())?;
    encoder.set_repeat(if repeat { Repeat::Infinite } else { Repeat::Finite(0) })?;

    let mut frames = Frames::new(&animation, progress);
    let mut shown = Shown::nothing(width.into(), height.into());

    for frame in animation {
        encoder.write_frame(&Frame {
            width,
            height,
            delay: u16::try_from(frame.repeats * FRAME_DELAY)?,
            dispose: DisposalMethod::Keep,
            transparent: Some(UNCHANGED),
            buffer: shown.update(frame.image, &palette).into(),
            ..Frame::default()
        })?;
        frames.advance(frame.repeats)?;
    }

    encoder.into_inner()?;
    Ok(())
}

/// The colours of all frames.
enum Palette {
    /// Every shade of grey, by value.
    Grey,
    /// The colours that suit the animation best, after [`UNCHANGED`] and the background.
    Colors { background: [u8; 3], others: Box<NeuQuant> },
}

impl Palette {
    /// Reserved entries in front of the chosen colours.
    const RESERVED: u8 = 2;

    /// Chooses the colours that suit some images best. The background covers large areas and
    /// stays exact.
    fn of(images: &[RgbImage], background: [u8; 3]) -> Self {
        let pixels = images.iter().flat_map(RgbImage::pixels);
        let pixels: Vec<_> = pixels.flat_map(|&Rgb([r, g, b])| [r, g, b, 255]).collect();
        let count = 256 - usize::from(Self::RESERVED);

        Self::Colors { background, others: Box::new(NeuQuant::new(SAMPLING, count, &pixels)) }
    }

    fn colors(&self) -> Vec<u8> {
        match self {
            Self::Grey => (0..=255).flat_map(|value| [value; 3]).collect(),
            Self::Colors { background, others } => {
                [background.as_slice(), &[0; 3], &others.color_map_rgb()].concat()
            }
        }
    }

    /// How many pixels could be drawn in the time it takes to find an entry, roughly.
    fn search_effort(&self) -> usize {
        match self {
            Self::Grey => 1,
            Self::Colors { .. } => 8,
        }
    }

    /// The entry of a colour, which is never [`UNCHANGED`].
    fn index(&self, [r, g, b]: [u8; 3]) -> u8 {
        match self {
            Self::Grey if r == UNCHANGED => 0,
            Self::Grey => r,
            Self::Colors { background, .. } if *background == [r, g, b] => 0,
            Self::Colors { others, .. } => others.index_of(&[r, g, b, 255]) as u8 + Self::RESERVED,
        }
    }
}

/// The image on the screen of the player.
struct Shown {
    image: RgbImage,
    /// The same as palette entries, or [`UNCHANGED`] where nothing was drawn yet.
    indices: Vec<u8>,
}

impl Shown {
    fn nothing(width: u32, height: u32) -> Self {
        let image = RgbImage::new(width, height);
        Self { indices: vec![UNCHANGED; image.pixels().len()], image }
    }

    /// Replaces the image and returns what has to be stored to get there.
    fn update(&mut self, image: RgbImage, palette: &Palette) -> Vec<u8> {
        let (width, height) = (image.width() as usize, image.height() as usize);
        let (old, new) = (self.image.as_chunks::<3>().0, image.as_chunks::<3>().0);
        let mut changes = vec![UNCHANGED; new.len()];

        // Most frames change little, which is not worth waking other threads for.
        let changed = old.iter().zip(new).filter(|(old, new)| old != new).count();
        let effort = changed * palette.search_effort();
        let band = rows_per_band(effort.div_ceil(height), height) * width;

        let targets = changes.par_chunks_mut(band).zip(self.indices.par_chunks_mut(band));
        let sources = old.par_chunks(band).zip(new.par_chunks(band));
        targets.zip(sources).for_each(|((changes, shown), (old, new))| {
            for (((change, shown), old), &new) in changes.iter_mut().zip(shown).zip(old).zip(new) {
                if new == *old && *shown != UNCHANGED {
                    continue;
                }
                let index = palette.index(new);
                if index != *shown {
                    (*change, *shown) = (index, index);
                }
            }
        });

        self.image = image;
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_changes_matches_replacing_every_pixel() {
        let image = RgbImage::from_fn(32, 16, |x, y| Rgb([x as u8, y as u8, 255]));
        check_changes(&Palette::of(&[image], [0; 3]));
        check_changes(&Palette::Grey);
    }

    fn check_changes(palette: &Palette) {
        let mut shown = Shown::nothing(32, 16);
        let mut screen = vec![UNCHANGED; 32 * 16];
        for length in [0, 10, 10, 32, 1, 0] {
            let frame = RgbImage::from_fn(32, 16, |x, y| {
                Rgb([if x < length { (x * y) as u8 } else { 0 }; 3])
            });
            let expected: Vec<_> = frame.pixels().map(|pixel| palette.index(pixel.0)).collect();
            for (pixel, change) in screen.iter_mut().zip(shown.update(frame, palette)) {
                if change != UNCHANGED {
                    *pixel = change;
                }
            }
            assert_eq!(screen, expected);
        }
    }
}
