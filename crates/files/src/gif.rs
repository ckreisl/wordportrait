//! Writes animations as GIF.
//!
//! All frames share one palette, so colours do not flicker, and store only what changed.

use anyhow::Result;
use color_quant::NeuQuant;
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use image::{Rgb, RgbImage};
use wordportrait_core::{Animation, ColorMode, Error, FrameFormat};

use crate::Progress;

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
    mut animation: Animation<'_>,
    color_mode: ColorMode,
    repeat: bool,
    progress: &Progress<'_>,
) -> Result<Vec<u8>> {
    let (width, height) = animation.size();
    let (width, height) = (u16::try_from(width)?, u16::try_from(height)?);
    let palette = match color_mode {
        ColorMode::Grey => Palette::Grey,
        ColorMode::Color => Palette::of(&animation.color_samples(), animation.background()),
    };

    let mut encoder = Encoder::new(Vec::new(), width, height, &palette.colors())?;
    encoder.set_repeat(if repeat { Repeat::Infinite } else { Repeat::Finite(0) })?;

    let mut previous: Option<RgbImage> = None;
    while let Some(frame) = animation.next() {
        encoder.write_frame(&Frame {
            width,
            height,
            delay: u16::try_from(frame.repeats * FRAME_DELAY)?,
            dispose: DisposalMethod::Keep,
            transparent: Some(UNCHANGED),
            buffer: palette.indices(&frame.image, previous.as_ref()).into(),
            ..Frame::default()
        })?;
        previous = Some(frame.image);
        if progress(animation.progress()).is_break() {
            return Err(Error::Cancelled.into());
        }
    }

    Ok(encoder.into_inner()?)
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

    /// Chooses the colours that suit some images best. The background covers large areas and stays exact.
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

    fn index(&self, Rgb([r, g, b]): Rgb<u8>) -> u8 {
        match self {
            Self::Grey if r == UNCHANGED => 0,
            Self::Grey => r,
            Self::Colors { background, .. } if *background == [r, g, b] => 0,
            Self::Colors { others, .. } => others.index_of(&[r, g, b, 255]) as u8 + Self::RESERVED,
        }
    }

    /// Palette entries of a frame that is shown on top of `previous`.
    fn indices(&self, image: &RgbImage, previous: Option<&RgbImage>) -> Vec<u8> {
        let Some(previous) = previous else {
            return image.pixels().map(|&pixel| self.index(pixel)).collect();
        };

        let changed = |(&pixel, before): (&Rgb<u8>, &Rgb<u8>)| {
            if pixel == *before { UNCHANGED } else { self.index(pixel) }
        };
        image.pixels().zip(previous.pixels()).map(changed).collect()
    }
}
