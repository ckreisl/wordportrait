//! Loads photos and fonts, and saves artworks. Shared by all user interfaces.

mod gif;
mod jpeg;
mod mp4;
mod save;

use std::{fs, path::Path};

use anyhow::{Context, Result, bail};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use wordportrait_core::{Font, render::check_size};

pub use save::{Progress, save_artwork, save_new_artwork};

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
///
/// Images above `max_megapixels` are refused before they take up memory.
pub fn load_image(path: &Path, max_megapixels: f64) -> Result<LoadedImage> {
    let load = || -> Result<LoadedImage> {
        let reader = ImageReader::open(path)?.with_guessed_format()?;
        let is_jpeg = reader.format() == Some(ImageFormat::Jpeg);

        let mut decoder = reader.into_decoder()?;
        check_size(decoder.dimensions(), max_megapixels)?;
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
