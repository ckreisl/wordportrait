//! Runs all passes and reports progress.

use std::ops::ControlFlow;

use image::{DynamicImage, GrayImage, RgbImage};
use rayon::ThreadPoolBuilder;

use crate::{
    color_mode::ColorMode,
    config::RenderConfig,
    engine::Engine,
    error::{Error, Result},
    raster::{Channels, Grey, Rgb},
    text::Font,
    window::MAX_SIDE,
};

/// Largest artwork that enlarging with a scale may create. In colour, it takes 1.2 GB.
const MAX_ENLARGED_MEGAPIXELS: f64 = 400.0;

/// The finished image.
#[derive(Debug, Clone)]
pub struct Artwork {
    /// The drawn image.
    pub image: DynamicImage,
    /// All words in drawing order, largest first.
    pub words: Vec<PlacedWord>,
    /// Width and height of the photo in pixels.
    pub photo_size: (u32, u32),
    /// RGB colour behind the words, grey in grey mode.
    pub background: [u8; 3],
    /// Detail that was used, which can be lower than requested.
    pub detail: u32,
}

impl Artwork {
    /// How often each of the first `words` entries of the word list appears, as a
    /// fraction of all placed words.
    pub fn word_shares(&self, words: usize) -> Vec<f64> {
        let mut counts = vec![0_u32; words];
        for placed in self.words.iter().filter(|placed| placed.word < words) {
            counts[placed.word] += 1;
        }

        let total = self.words.len().max(1) as f64;
        counts.into_iter().map(|count| f64::from(count) / total).collect()
    }
}

/// An artwork together with everything it was made from.
#[derive(Clone, Copy)]
pub struct Rendered<'a> {
    /// The artwork.
    pub artwork: &'a Artwork,
    /// The photo.
    pub photo: &'a DynamicImage,
    /// The settings.
    pub config: &'a RenderConfig,
    /// The font.
    pub font: &'a Font,
}

/// A word on the finished image. Positions and sizes are in photo pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedWord {
    /// Index of the word in [`RenderConfig::words`].
    pub word: usize,
    /// Horizontal start of the baseline.
    pub x: f32,
    /// Vertical position of the baseline.
    pub y: f32,
    /// Font size.
    pub font_size: f32,
    /// RGB colour.
    pub color: [u8; 3],
}

/// The image as drawn so far.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Grey has one byte per pixel, colour has three.
    pub color_mode: ColorMode,
    /// Pixel data, row by row.
    pub bytes: &'a [u8],
}

/// Describes a finished pass.
#[derive(Debug, Clone, Copy)]
pub struct PassReport<'a> {
    /// Number of the pass, starting at 0.
    pub index: usize,
    /// Total number of passes.
    pub total: usize,
    /// Font size of the pass in pixels.
    pub font_size: f32,
    /// Words placed in this pass.
    pub placed: usize,
    /// The image after this pass.
    pub frame: Frame<'a>,
}

/// Follows a render while it runs.
pub trait RenderObserver: Send {
    /// Called after every pass. Return [`ControlFlow::Break`] to cancel.
    fn pass_finished(&mut self, report: &PassReport<'_>) -> ControlFlow<()>;
}

/// Ignores all progress.
impl RenderObserver for () {
    fn pass_finished(&mut self, _: &PassReport<'_>) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// Rebuilds `image` out of words.
pub fn render(
    image: &DynamicImage,
    config: &RenderConfig,
    font: &Font,
    observer: &mut dyn RenderObserver,
) -> Result<Artwork> {
    config.validate()?;
    config.words.iter().try_for_each(|word| font.check_support(word))?;
    check_size((image.width(), image.height()), config.max_megapixels)?;
    check_output_size(image, config.scale)?;

    with_cores(config.parallel, || match config.color_mode {
        ColorMode::Grey => render_channels::<Grey, 1>(image, config, font, observer),
        ColorMode::Color => render_channels::<Rgb, 3>(image, config, font, observer),
    })
}

/// Runs `work` on all processor cores, or on a single one.
pub fn with_cores<T: Send>(all: bool, work: impl FnOnce() -> T + Send) -> T {
    if all {
        return work();
    }

    ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("starting a single thread succeeds")
        .install(work)
}

/// Checks that a photo can be rendered. `limit` is in megapixels.
pub fn check_size((width, height): (u32, u32), limit: f64) -> Result<()> {
    let (width, height) = (width as usize, height as usize);
    let actual = (width * height) as f64 / 1e6;

    if width == 0 || height == 0 {
        Err(Error::EmptyImage)
    } else if width.max(height) > MAX_SIDE {
        Err(Error::SideTooLong(MAX_SIDE))
    } else if actual > limit {
        Err(Error::ImageTooLarge { actual, limit })
    } else {
        Ok(())
    }
}

/// Refuses a `scale` that could take more memory than there is.
///
/// Without one, the output follows the detail, which is already limited.
fn check_output_size(image: &DynamicImage, scale: Option<u32>) -> Result<()> {
    let scale = f64::from(scale.unwrap_or(1));
    let actual = f64::from(image.width()) * f64::from(image.height()) * scale * scale / 1e6;

    if scale > 1.0 && actual > MAX_ENLARGED_MEGAPIXELS {
        return Err(Error::OutputTooLarge { actual, limit: MAX_ENLARGED_MEGAPIXELS });
    }
    Ok(())
}

fn render_channels<Kind: Channels<C>, const C: usize>(
    image: &DynamicImage,
    config: &RenderConfig,
    font: &Font,
    observer: &mut dyn RenderObserver,
) -> Result<Artwork> {
    let mut engine = Engine::<Kind, C>::new(image, config, font);
    let passes = engine.passes();
    let total = passes.len();

    for (index, pass) in passes.into_iter().enumerate() {
        let placed = engine.run_pass(pass);
        let frame = engine.frame();
        let report = PassReport { index, total, font_size: pass.font_size, placed, frame };

        if observer.pass_finished(&report).is_break() {
            return Err(Error::Cancelled);
        }
    }

    Ok(engine.finish())
}

impl Frame<'_> {
    /// Copies the frame into an image.
    pub fn to_image(&self) -> DynamicImage {
        to_image(self.width, self.height, self.color_mode, self.bytes.to_vec())
    }
}

pub(crate) fn to_image(
    width: usize,
    height: usize,
    color_mode: ColorMode,
    bytes: Vec<u8>,
) -> DynamicImage {
    let (width, height) = (width as u32, height as u32);

    let image = match color_mode {
        ColorMode::Grey => GrayImage::from_raw(width, height, bytes).map(Into::into),
        ColorMode::Color => RgbImage::from_raw(width, height, bytes).map(Into::into),
    };

    image.expect("the buffer holds exactly one image")
}
