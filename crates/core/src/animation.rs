//! Draws the frames of an animation in which an artwork builds up word by word.

use std::{collections::BTreeMap, vec::IntoIter};

use image::RgbImage;
use rayon::prelude::*;

use crate::{
    animation_config::AnimationConfig,
    canvas::Canvas,
    config::RenderConfig,
    error::Result,
    layout::Placement,
    raster::Raster,
    render::{Artwork, PlacedWord},
    text::{Font, GlyphMask},
    timeline::{Step, Timeline},
};

/// Frames are drawn this many times as large and then reduced, which keeps the smallest
/// words smooth.
const OVERSAMPLING: usize = 3;

/// Shortest side of a frame in pixels. Video encoders reject smaller ones.
const MIN_SIDE: u32 = 16;

/// What a video format asks for.
#[derive(Debug, Clone, Copy)]
pub struct FrameFormat {
    /// Longest side of frames that are shaped like the photo, in pixels.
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
    /// In the order in which they appear. The words are positions in `masks`.
    placements: Vec<Placement<3>>,
    masks: BTreeMap<usize, GlyphMask>,
    steps: IntoIter<Step>,
    step_count: usize,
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

        let Timeline { order, steps } =
            Timeline::new(&artwork.words, config, format.frames_per_second);
        let photo = artwork.photo_size;
        let size = config.frame_size.pixels();
        let (width, height) = size.unwrap_or_else(|| photo_shape(photo, format.longest_side));

        let area = PhotoArea::centered(photo, (width, height));
        let (masks, mask_of) = draw_masks(&artwork.words, &render.words, font, area.scale);
        let placement = |index: usize| area.placement(&artwork.words[index], mask_of[index]);
        let (width, height) = (width as usize, height as usize);

        Ok(Self {
            width,
            height,
            background: artwork.background,
            canvas: empty_canvas(width, height, artwork.background),
            drawn: 0,
            placements: order.into_iter().map(placement).collect(),
            masks,
            step_count: steps.len(),
            steps: steps.into_iter(),
        })
    }

    /// Width and height of the frames in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    /// The part of the animation that is drawn, from 0 to 1.
    pub fn progress(&self) -> f32 {
        1.0 - self.steps.len() as f32 / self.step_count as f32
    }

    /// RGB colour behind the words.
    pub fn background(&self) -> [u8; 3] {
        self.background
    }

    /// The last frame of the build-up, which shows every word.
    pub fn finished(&mut self) -> RgbImage {
        self.show(self.placements.len());
        self.reduced()
    }

    /// Changes the canvas so that it shows the first `count` words.
    fn show(&mut self, count: usize) {
        if count < self.drawn {
            self.canvas = empty_canvas(self.width, self.height, self.background);
            self.drawn = 0;
        }

        self.canvas.draw(&self.placements[self.drawn..count], &self.masks);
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

/// Size of frames shaped like the photo. Video needs even numbers.
fn photo_shape((width, height): (u32, u32), longest_side: u32) -> (u32, u32) {
    let scale = longest_side as f32 / width.max(height) as f32;
    let side = |side: u32| ((side as f32 * scale / 2.0).round() as u32 * 2).max(MIN_SIDE);

    (side(width), side(height))
}

/// The part of the canvas that shows the artwork.
struct PhotoArea {
    left: f32,
    top: f32,
    /// Canvas pixels per photo pixel.
    scale: f32,
}

impl PhotoArea {
    /// Makes the artwork as large as the frame allows.
    fn centered(photo: (u32, u32), frame: (u32, u32)) -> Self {
        let (photo_width, photo_height) = (photo.0 as f32, photo.1 as f32);
        let (width, height) = (frame.0 as f32, frame.1 as f32);
        let scale = (width / photo_width).min(height / photo_height);
        let margin = |frame, photo| (frame - photo * scale) / 2.0 * OVERSAMPLING as f32;

        Self {
            left: margin(width, photo_width),
            top: margin(height, photo_height),
            scale: scale * OVERSAMPLING as f32,
        }
    }

    fn placement(&self, word: &PlacedWord, mask: usize) -> Placement<3> {
        Placement {
            word: mask,
            x: (self.left + word.x * self.scale).round() as i32,
            y: (self.top + word.y * self.scale).round() as i32,
            color: word.color,
        }
    }
}

/// Draws every word once in each of its sizes. Also returns the mask of each placed word.
fn draw_masks(
    words: &[PlacedWord],
    texts: &[String],
    font: &Font,
    scale: f32,
) -> (BTreeMap<usize, GlyphMask>, Vec<usize>) {
    let mut keys = BTreeMap::new();
    let mut masks = BTreeMap::new();

    let mask_of = words.iter().map(|placed| {
        let next = keys.len();
        *keys.entry((placed.font_size.to_bits(), placed.word)).or_insert_with(|| {
            masks.insert(next, font.rasterize(&texts[placed.word], placed.font_size * scale));
            next
        })
    });
    let mask_of = mask_of.collect();

    (masks, mask_of)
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
