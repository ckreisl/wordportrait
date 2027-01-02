//! The photo that is open.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use eframe::egui::Context;
use image::DynamicImage;
use wordportrait_core::ColorMode;
use wordportrait_files::LoadedImage;

use crate::{canvas::Canvas, preview::photo_to_texture_image};

/// An open photo.
pub struct Photo {
    /// Where it was loaded from. Photos from the camera have no file.
    pub path: Option<PathBuf>,
    /// All pixels.
    pub image: Arc<DynamicImage>,
    /// Whether it has colours.
    pub color_mode: ColorMode,
    /// Shows the photo and its artwork.
    pub canvas: Canvas,
    /// What is wrong with the file, if it is damaged.
    pub warning: Option<String>,
}

impl Photo {
    /// Prepares a photo for showing it. Transparent areas are shown on top of `background`.
    pub fn new(
        context: &Context,
        path: Option<PathBuf>,
        loaded: LoadedImage,
        background: [u8; 3],
    ) -> Self {
        let LoadedImage { image, warning } = loaded;
        let preview = photo_to_texture_image(&image, background);

        Self {
            path,
            color_mode: ColorMode::of(&image),
            canvas: Canvas::new(context, [image.width(), image.height()], preview),
            image: Arc::new(image),
            warning,
        }
    }

    /// The path, or a name that can take its place.
    pub fn path_or_name(&self) -> &Path {
        self.path.as_deref().unwrap_or(Path::new("Camera photo"))
    }
}
