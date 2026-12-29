//! Draws the frames of an animation in which an artwork builds up word by word.

use std::{collections::BTreeMap, vec::IntoIter};

use image::RgbImage;
use rayon::prelude::*;

use crate::{
    canvas::Canvas,
    config::RenderConfig,
    error::Result,
    layout::Placement,
    raster::Raster,
    render::{Artwork, PlacedWord},
    text::{Font, GlyphMask},
    timeline::{self, AnimationConfig, Step},
};

/// Frames are drawn this many times as large and then reduced, which keeps the smallest
/// words smooth.
const OVERSAMPLING: usize = 3;

/// What a video format asks for.
#[derive(Debug, Clone, Copy)]
pub struct FrameFormat {
    /// Longest side of the frames in pixels.
    pub longest_side: u32,
    /// Frames per second.
    pub frames_per_second: u32,
}

/// An image of the animation.
pub struct AnimationFrame {
    /// The pixels.
    pub image: RgbImage,
    /// How many frames it stays.
    pub repeats: u32,
}

/// Draws one frame after the other, so that only one is in memory.
pub struct Animation {
    width: usize,
    height: usize,
    background: [u8; 3],
    canvas: Canvas<3>,
    drawn: usize,
    /// In the order in which they appear, in canvas pixels.
    words: Vec<PlacedWord>,
    /// The masks of every pass, by word.
    masks: Vec<BTreeMap<usize, GlyphMask>>,
    steps: IntoIter<Step>,
}

impl Animation {
    /// Plans the animation of an artwork.
    ///
    /// `render` and `font` must be the ones the artwork was rendered with.
    pub fn new(
        artwork: &Artwork,
        render: &RenderConfig,
        font: &Font,
        config: &AnimationConfig,
        format: FrameFormat,
    ) -> Result<Self> {
        config.validate()?;

        let (width, height) = artwork.photo_size;
        let scale = format.longest_side as f32 / width.max(height) as f32;
        let pixels = |side: u32| ((side as f32 * scale).round() as usize).max(1);
        let (width, height) = (pixels(width), pixels(height));

        let steps = timeline::plan(&artwork.words, config, format.frames_per_second);
        let mut words = enlarge(&artwork.words, scale * OVERSAMPLING as f32);
        timeline::arrange(&mut words, config.style);

        Ok(Self {
            width,
            height,
            background: artwork.background,
            canvas: empty_canvas(width, height, artwork.background),
            drawn: 0,
            masks: words
                .chunk_by(timeline::is_same_pass)
                .map(|pass| draw_masks(pass, &render.words, font))
                .collect(),
            words,
            steps: steps.into_iter(),
        })
    }

    /// Width and height of the frames in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    /// RGB colour behind the words.
    pub fn background(&self) -> [u8; 3] {
        self.background
    }

    /// The last frame of the build-up, which shows every word.
    pub fn finished(&mut self) -> RgbImage {
        self.show(self.words.len());
        self.reduced()
    }

    /// Changes the canvas so that it shows the first `count` words.
    fn show(&mut self, count: usize) {
        if count < self.drawn {
            self.canvas = empty_canvas(self.width, self.height, self.background);
            self.drawn = 0;
        }

        let mut start = 0;
        for (pass, masks) in self.words.chunk_by(timeline::is_same_pass).zip(&self.masks) {
            let end = start + pass.len();
            let new = self.drawn.max(start)..count.min(end);

            if !new.is_empty() {
                let placements: Vec<_> = self.words[new].iter().map(placement).collect();
                self.canvas.draw(&placements, masks);
            }
            start = end;
        }

        self.drawn = count;
    }

    /// The canvas at the size of a frame.
    fn reduced(&self) -> RgbImage {
        let raster = self.canvas.raster();
        let mut image = RgbImage::new(self.width as u32, self.height as u32);

        image.par_chunks_exact_mut(3 * self.width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.as_chunks_mut().0.iter_mut().enumerate() {
                *pixel = average(raster, x, y);
            }
        });

        image
    }
}

impl Iterator for Animation {
    type Item = AnimationFrame;

    fn next(&mut self) -> Option<AnimationFrame> {
        let step = self.steps.next()?;
        self.show(step.words);

        Some(AnimationFrame { image: self.reduced(), repeats: step.frames })
    }
}

fn empty_canvas(width: usize, height: usize, background: [u8; 3]) -> Canvas<3> {
    Canvas::new(width * OVERSAMPLING, height * OVERSAMPLING, 1.0, background)
}

fn enlarge(words: &[PlacedWord], scale: f32) -> Vec<PlacedWord> {
    let enlarge = |word: &PlacedWord| PlacedWord {
        x: word.x * scale,
        y: word.y * scale,
        font_size: word.font_size * scale,
        ..*word
    };

    words.iter().map(enlarge).collect()
}

/// Draws every word that appears in a pass once.
fn draw_masks(pass: &[PlacedWord], texts: &[String], font: &Font) -> BTreeMap<usize, GlyphMask> {
    let mut masks = BTreeMap::new();

    for placed in pass {
        masks
            .entry(placed.word)
            .or_insert_with(|| font.rasterize(&texts[placed.word], placed.font_size));
    }

    masks
}

fn placement(word: &PlacedWord) -> Placement<3> {
    Placement {
        word: word.word,
        x: word.x.round() as i32,
        y: word.y.round() as i32,
        color: word.color,
    }
}

/// Mean colour of the canvas pixels that make up a pixel of the frame, rounded.
fn average(raster: &Raster<3>, x: usize, y: usize) -> [u8; 3] {
    let mut sums = [0; 3];

    for row in y * OVERSAMPLING..(y + 1) * OVERSAMPLING {
        for pixel in &raster.row(row)[x * OVERSAMPLING..(x + 1) * OVERSAMPLING] {
            for (sum, &value) in sums.iter_mut().zip(pixel) {
                *sum += usize::from(value);
            }
        }
    }

    let count = OVERSAMPLING * OVERSAMPLING;
    sums.map(|sum| ((sum + count / 2) / count) as u8)
}
