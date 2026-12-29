//! Draws the frames of an animation in which an artwork builds up word by word.

use std::{collections::BTreeMap, vec::IntoIter};

use image::RgbImage;
use rayon::prelude::*;

use crate::{
    animation_config::AnimationConfig,
    backdrop::Backdrop,
    camera::{Camera, View, opening_word},
    canvas::Canvas,
    error::Result,
    layout::Placement,
    raster::Raster,
    render::{Artwork, PlacedWord, Rendered},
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
pub struct Animation<'a> {
    width: usize,
    height: usize,
    background: [u8; 3],
    canvas: Canvas<3>,
    drawn: usize,
    scene: Scene<'a>,
    placed: Placed,
    camera: Camera,
    backdrop: Option<Backdrop>,
    steps: IntoIter<Step>,
    frame_count: u32,
}

impl<'a> Animation<'a> {
    /// Plans the animation of an artwork.
    pub fn new(
        rendered: Rendered<'a>,
        config: &AnimationConfig,
        format: FrameFormat,
    ) -> Result<Self> {
        config.validate()?;

        let Rendered { artwork, photo, config: render, font } = rendered;
        let Artwork { words, photo_size, background, .. } = artwork;
        let size = config.frame_size.pixels();
        let (width, height) = size.unwrap_or_else(|| photo_shape(*photo_size, format.longest_side));
        let (width, height) = (width as usize, height as usize);
        let canvas_size = (width * OVERSAMPLING, height * OVERSAMPLING);

        let whole = View::whole(*photo_size, canvas_size);
        let opening = config.zoom.then(|| opening_word(words, *photo_size, *background)).flatten();
        let camera = opening.map_or(Camera::still(whole), |index| {
            let word = &words[index];
            Camera::starting_at(word, &render.words[word.word], font, whole, canvas_size)
        });

        // An enlarged photo needs more pixels than a still one.
        let photo_scale = if config.zoom { whole.scale } else { whole.scale / OVERSAMPLING as f32 };
        let backdrop = config
            .reveal
            .then(|| Backdrop::new(photo, *background, render.color_mode, photo_scale));

        let Timeline { order, steps } =
            Timeline::new(words, config, format.frames_per_second, opening);
        let words = order.into_iter().map(|index| words[index]).collect();
        let scene = Scene { words, texts: &render.words, font };

        Ok(Self {
            width,
            height,
            background: *background,
            canvas: Canvas::new(canvas_size.0, canvas_size.1, 1.0, *background),
            drawn: 0,
            placed: scene.place(camera.view(1.0), artwork.words.len()),
            scene,
            camera,
            backdrop,
            frame_count: steps.iter().map(|step| step.frames).sum(),
            steps: steps.into_iter(),
        })
    }

    /// Width and height of the frames in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    /// Number of frames, including repeated ones.
    pub fn frame_count(&self) -> u32 {
        self.frame_count
    }

    /// RGB colour behind the words.
    pub fn background(&self) -> [u8; 3] {
        self.background
    }

    /// Images with all colours of the animation: the finished artwork and, if it is shown,
    /// the photo.
    pub fn color_samples(&mut self) -> Vec<RgbImage> {
        self.show(self.scene.words.len(), 1.0);
        let artwork = self.reduced();
        let photo = self.backdrop.as_ref().map(|backdrop| {
            let mut image = artwork.clone();
            backdrop.mix_into(&mut image, self.placed.view, OVERSAMPLING, 1.0);
            image
        });

        std::iter::once(artwork).chain(photo).collect()
    }

    /// Changes the canvas so that it shows the first `count` words from a camera position.
    fn show(&mut self, count: usize, camera: f32) {
        let view = self.camera.view(camera);
        let is_placed = view == self.placed.view && count <= self.placed.placements.len();

        if !is_placed {
            self.placed = self.scene.place(view, count);
        }
        if !is_placed || count < self.drawn {
            self.canvas.clear(self.background);
            self.drawn = 0;
        }

        let Placed { placements, masks, .. } = &self.placed;
        self.canvas.draw(&placements[self.drawn..count], masks);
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

impl Iterator for Animation<'_> {
    type Item = AnimationFrame;

    fn next(&mut self) -> Option<AnimationFrame> {
        let step = self.steps.next()?;
        self.show(step.words, step.camera);

        let mut image = self.reduced();
        if let Some(backdrop) = self.backdrop.as_ref().filter(|_| step.photo > 0.0) {
            backdrop.mix_into(&mut image, self.placed.view, OVERSAMPLING, step.photo);
        }

        Some(AnimationFrame { image, repeats: step.frames })
    }
}

/// Size of frames shaped like the photo. Video needs even numbers.
fn photo_shape((width, height): (u32, u32), longest_side: u32) -> (u32, u32) {
    let scale = longest_side as f32 / width.max(height) as f32;
    let side = |side: u32| ((side as f32 * scale / 2.0).round() as u32 * 2).max(MIN_SIDE);

    (side(width), side(height))
}

/// The words of an artwork in the order in which they appear.
struct Scene<'a> {
    words: Vec<PlacedWord>,
    texts: &'a [String],
    font: &'a Font,
}

impl Scene<'_> {
    /// Finds the places of the first `count` words. Every word is drawn once in each of its
    /// sizes.
    fn place(&self, view: View, count: usize) -> Placed {
        let mut names = BTreeMap::new();
        let mut sizes = Vec::new();

        let place = |placed: &PlacedWord| {
            let key = (placed.font_size.to_bits(), placed.word);
            let mask = *names.entry(key).or_insert_with(|| {
                sizes.push((&self.texts[placed.word], placed.font_size * view.scale));
                sizes.len() - 1
            });
            view.placement(placed, mask)
        };
        let placements = self.words[..count].iter().map(place).collect();

        let rasterize = |(mask, &(text, size)): (usize, &(&String, f32))| {
            (mask, self.font.rasterize(text, size))
        };
        let masks = sizes.par_iter().enumerate().map(rasterize).collect();

        Placed { view, placements, masks }
    }
}

/// The words of a scene, ready to be drawn.
struct Placed {
    view: View,
    /// The words are positions in `masks`.
    placements: Vec<Placement<3>>,
    masks: BTreeMap<usize, GlyphMask>,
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
