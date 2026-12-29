//! Draws the frames of an animation in which an artwork builds up word by word.

use std::vec::IntoIter;

use image::RgbImage;
use rayon::prelude::*;

use crate::{
    animation_config::{AnimationConfig, FrameSize},
    backdrop::Backdrop,
    bands::rows_per_band,
    camera::{Camera, View, opening_word},
    canvas::Canvas,
    error::{Error, Result},
    raster::Raster,
    render::{Artwork, Rendered},
    scene::Scene,
    timeline::{Step, Timeline},
};

/// Frames are drawn this many times as large and then reduced, which keeps the smallest
/// words smooth.
const OVERSAMPLING: usize = 3;

/// Shortest side of a frame in pixels. Video encoders reject smaller ones.
const MIN_SIDE: u32 = 16;

/// The canvas uses 27 bytes per output pixel before glyph masks and encoder buffers.
const MAX_FRAME_MEGAPIXELS: f64 = 25.0;

/// What a video format asks for. Frames can contain up to 25 megapixels.
#[derive(Debug, Clone, Copy)]
pub struct FrameFormat {
    /// Longest side of frames shaped like the photo, from 1 to 65535 pixels.
    pub longest_side: u32,
    /// Frames per second, from 1 to 65535.
    pub frames_per_second: u32,
}

impl FrameFormat {
    fn dimensions(self, shape: FrameSize, photo: (u32, u32)) -> Result<(usize, usize)> {
        if !(1..=u16::MAX as u32).contains(&self.frames_per_second) {
            return Err(Error::InvalidSetting {
                name: "frames_per_second",
                reason: "must be from 1 to 65535",
            });
        }
        if !(1..=u16::MAX as u32).contains(&self.longest_side) {
            return Err(Error::InvalidSetting {
                name: "longest_side",
                reason: "must be from 1 to 65535",
            });
        }
        let (width, height) =
            shape.pixels().unwrap_or_else(|| photo_shape(photo, self.longest_side));
        let pixels = f64::from(width) * f64::from(height) / 1e6;
        if pixels > MAX_FRAME_MEGAPIXELS {
            return Err(Error::ImageTooLarge { actual: pixels, limit: MAX_FRAME_MEGAPIXELS });
        }
        Ok((width as usize, height as usize))
    }
}

impl Rendered<'_> {
    fn validate_animation(&self) -> Result<()> {
        let (width, height) = self.artwork.photo_size;
        if width == 0 || height == 0 || self.photo.width() == 0 || self.photo.height() == 0 {
            return Err(Error::EmptyImage);
        }
        if self.artwork.words.iter().any(|word| word.word >= self.config.words.len()) {
            return Err(Error::InvalidSetting {
                name: "text",
                reason: "use the word list that produced this artwork",
            });
        }
        Ok(())
    }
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
    scene: Scene<'a>,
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
        rendered.validate_animation()?;

        let Rendered { artwork, photo, config: render, font } = rendered;
        let Artwork { words, photo_size, background, .. } = artwork;
        let (width, height) = format.dimensions(config.frame_size, *photo_size)?;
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
        let scene = Scene::new(rendered, order, whole);

        Ok(Self {
            width,
            height,
            background: *background,
            canvas: Canvas::new(canvas_size.0, canvas_size.1, 1.0, *background),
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
        let view = self.show(self.scene.len(), 1.0);
        let artwork = self.reduced();
        let photo = self.backdrop.as_ref().map(|backdrop| {
            let mut image = artwork.clone();
            backdrop.mix_into(&mut image, view, OVERSAMPLING, 1.0);
            image
        });

        std::iter::once(artwork).chain(photo).collect()
    }

    /// Changes the canvas so that it shows the first `count` words from a camera position.
    fn show(&mut self, count: usize, camera: f32) -> View {
        let view = self.camera.view(camera);
        self.scene.draw(&mut self.canvas, view, count, self.background);
        view
    }

    /// The canvas at the size of a frame.
    fn reduced(&self) -> RgbImage {
        let raster = self.canvas.raster();
        let mut image = RgbImage::new(self.width as u32, self.height as u32);

        let band = rows_per_band(self.width * OVERSAMPLING.pow(2), self.height);
        image.par_chunks_exact_mut(3 * self.width).with_min_len(band).enumerate().for_each(
            |(y, row)| {
                for (x, pixel) in row.as_chunks_mut().0.iter_mut().enumerate() {
                    *pixel = average(raster, x, y);
                }
            },
        );

        image
    }
}

impl Iterator for Animation<'_> {
    type Item = AnimationFrame;

    fn next(&mut self) -> Option<AnimationFrame> {
        let step = self.steps.next()?;
        let view = self.show(step.words, step.camera);

        let mut image = self.reduced();
        if let Some(backdrop) = self.backdrop.as_ref().filter(|_| step.photo > 0.0) {
            backdrop.mix_into(&mut image, view, OVERSAMPLING, step.photo);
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
