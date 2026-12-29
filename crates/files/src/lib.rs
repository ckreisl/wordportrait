//! Loads photos and fonts, and saves artworks. Shared by all user interfaces.

mod gif;
mod jpeg;
mod mp4;

use std::{fs, io::Cursor, ops::ControlFlow, path::Path};

use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use wordportrait_core::{
    Animation, AnimationConfig, Artwork, Font, RenderConfig, render::with_cores, svg,
};

/// Extensions of the file types that photos can be loaded from.
///
/// The type itself is recognised by the content of a file.
pub const PHOTO_EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "webp", "tif", "tiff", "bmp"];

/// File types an artwork can be saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Pixels, without loss.
    Png,
    /// Pixels, compressed with loss.
    Jpeg,
    /// Vector graphic.
    Svg,
    /// Animation of the words as they appear, as an image.
    Gif,
    /// The same animation as a video.
    Mp4,
}

impl OutputFormat {
    /// Chooses the format by file extension.
    pub fn from_path(path: &Path) -> Result<Self> {
        let extension = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();

        match extension.as_str() {
            "png" => Ok(Self::Png),
            "jpg" | "jpeg" => Ok(Self::Jpeg),
            "svg" => Ok(Self::Svg),
            "gif" => Ok(Self::Gif),
            "mp4" => Ok(Self::Mp4),
            _ => bail!("{} must end in .png, .jpg, .jpeg, .svg, .gif or .mp4", path.display()),
        }
    }

    /// Whether the file shows how the artwork builds up.
    pub fn is_animated(self) -> bool {
        matches!(self, Self::Gif | Self::Mp4)
    }
}

/// A photo as read from a file.
#[derive(Debug)]
pub struct LoadedImage {
    /// The pixels.
    pub image: DynamicImage,
    /// What is wrong with the file, if the photo is usable but damaged.
    pub warning: Option<String>,
}

/// Loads an image, turned the way the camera recorded it.
pub fn load_image(path: &Path) -> Result<LoadedImage> {
    let load = || -> Result<LoadedImage> {
        let reader = ImageReader::open(path)?.with_guessed_format()?;
        let is_jpeg = reader.format() == Some(ImageFormat::Jpeg);

        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);

        // Other formats report missing data themselves.
        let is_damaged = is_jpeg && !jpeg::is_complete(&fs::read(path)?);
        Ok(LoadedImage { image, warning: is_damaged.then(|| incomplete(path)) })
    };

    load().with_context(|| format!("could not load image {}", path.display()))
}

fn incomplete(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();

    format!(
        "{name} is incomplete: the file ends too early, so a part of the photo may be missing. \
         Try to copy or download it again."
    )
}

/// Loads a font file.
pub fn load_font(path: &Path) -> Result<Font> {
    let context = || format!("could not load font {}", path.display());
    let bytes = fs::read(path).with_context(context)?;
    Font::from_bytes(bytes).with_context(context)
}

/// Receives the finished part of an animation, from 0 to 1. Returning [`ControlFlow::Break`]
/// cancels it with [`wordportrait_core::Error::Cancelled`], and no file is written.
pub type Progress<'a> = dyn Fn(f32) -> ControlFlow<()> + Sync + 'a;

/// An artwork together with what it was rendered with.
#[derive(Clone, Copy)]
pub struct Rendered<'a> {
    /// The artwork.
    pub artwork: &'a Artwork,
    /// The settings.
    pub config: &'a RenderConfig,
    /// The font.
    pub font: &'a Font,
}

/// Saves an artwork in the format given by the file extension.
///
/// `animation` matters only for animated formats. Only they take long enough to use `progress`.
pub fn save_artwork(
    path: &Path,
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    progress: &Progress<'_>,
) -> Result<()> {
    let Rendered { artwork, config, font } = rendered;
    let format = OutputFormat::from_path(path)?;

    let animate = |format| Animation::new(artwork, config, font, animation, format);

    let save = || -> Result<()> {
        // An existing file is touched only once its replacement is complete.
        let mut contents = Cursor::new(Vec::new());

        match format {
            OutputFormat::Png => artwork.image.write_to(&mut contents, ImageFormat::Png)?,
            OutputFormat::Jpeg => {
                check_jpeg_size(&artwork.image)?;
                artwork.image.write_to(&mut contents, ImageFormat::Jpeg)?;
            }
            OutputFormat::Svg => svg::write(&mut contents, artwork, config, font)?,
            OutputFormat::Gif => {
                let frames = animate(gif::FORMAT)?;
                let write = || gif::write(frames, config.color_mode, animation.repeat, progress);
                contents = Cursor::new(with_cores(config.parallel, write)?);
            }
            OutputFormat::Mp4 => {
                let frames = animate(mp4::FORMAT)?;
                contents =
                    Cursor::new(with_cores(config.parallel, || mp4::write(frames, progress))?);
            }
        }

        Ok(fs::write(path, contents.into_inner())?)
    };

    save().with_context(|| format!("could not write {}", path.display()))
}

fn check_jpeg_size(image: &DynamicImage) -> Result<()> {
    let longest = image.width().max(image.height());

    ensure!(
        longest <= u32::from(u16::MAX),
        "JPEG images can be at most {} pixels wide and high, but this one has {longest}; \
         save it as PNG or SVG, or choose a smaller image size",
        u16::MAX
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_selects_the_format() {
        let format = |path: &str| OutputFormat::from_path(Path::new(path)).ok();

        assert_eq!(format("a.PNG"), Some(OutputFormat::Png));
        assert_eq!(format("a.b.jpeg"), Some(OutputFormat::Jpeg));
        assert_eq!(format("a.svg"), Some(OutputFormat::Svg));
        assert_eq!(format("a.gif"), Some(OutputFormat::Gif));
        assert_eq!(format("a.mp4"), Some(OutputFormat::Mp4));
        assert_eq!(format("svg"), None);
    }
}
