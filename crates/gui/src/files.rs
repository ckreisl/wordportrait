//! Opens and saves the user's files without blocking the window.

use std::{path::PathBuf, sync::Arc};

use anyhow::Error;
use eframe::egui::Context;
use image::DynamicImage;
use wordportrait_core::AnimationConfig;
use wordportrait_files::{LoadedImage, load_font, load_image, save_artwork};

use crate::{
    canvas::Canvas,
    picker::{Picked, Picker, file_name},
    preview::photo_to_texture_image,
    settings::NamedFont,
    task::{Task, take_finished},
    worker::Finished,
};

/// An open photo.
pub struct Photo {
    /// Where it was loaded from.
    pub path: PathBuf,
    /// All pixels.
    pub image: Arc<DynamicImage>,
    /// Shows the photo and its artwork.
    pub canvas: Canvas,
    /// What is wrong with the file, if it is damaged.
    pub warning: Option<String>,
}

/// Something that was completed in the background.
pub enum FileEvent {
    /// A photo was loaded.
    Photo(Photo),
    /// A font was loaded.
    Font(NamedFont),
    /// The artwork was saved to this file.
    Saved(PathBuf),
    /// A file could not be read or written.
    Failed(Error),
}

/// Lets the user choose files, and reads and writes them.
#[derive(Default)]
pub struct Files {
    picker: Picker,
    /// The artwork the user is choosing a file for.
    to_save: Option<Arc<Finished>>,
    photo: Option<Task<Photo>>,
    font: Option<Task<NamedFont>>,
    saved: Option<Task<PathBuf>>,
}

impl Files {
    /// Asks for a photo.
    pub fn ask_photo(&mut self) {
        self.picker.ask_photo();
    }

    /// Asks for a font.
    pub fn ask_font(&mut self) {
        self.picker.ask_font();
    }

    /// Asks where to save the `artwork` made from `photo`.
    pub fn ask_target(&mut self, artwork: &Arc<Finished>, photo: &Photo) {
        self.to_save = Some(Arc::clone(artwork));
        self.picker.ask_target(&photo.path);
    }

    /// Whether the file dialog covers the application.
    pub fn is_asking(&self) -> bool {
        self.picker.is_open()
    }

    /// Whether a photo is being loaded.
    pub fn is_loading(&self) -> bool {
        self.photo.is_some()
    }

    /// Whether an artwork is being saved.
    pub fn is_saving(&self) -> bool {
        self.saved.is_some()
    }

    /// Blocks until an artwork that is being saved is complete.
    pub fn finish_saving(&mut self) {
        if let Some(task) = self.saved.take() {
            task.wait();
        }
    }

    /// Starts loading a photo. Transparent areas are shown on top of `background`.
    pub fn open_photo(&mut self, context: &Context, path: PathBuf, background: [u8; 3]) {
        let canvas_context = context.clone();

        self.photo = Some(Task::spawn(context, move || {
            let LoadedImage { image, warning } = load_image(&path)?;
            let preview = photo_to_texture_image(&image, background);
            let canvas = Canvas::new(&canvas_context, [image.width(), image.height()], preview);

            Ok(Photo { path, image: Arc::new(image), canvas, warning })
        }));
    }

    /// Draws the file dialog, starts work on chosen files and returns what is done.
    pub fn update(&mut self, context: &Context, background: [u8; 3]) -> Vec<FileEvent> {
        match self.picker.update(context) {
            Some(Picked::Photo(path)) => self.open_photo(context, path, background),
            Some(Picked::Font(path)) => self.open_font(context, path),
            Some(Picked::Target(path)) => self.save(context, path),
            None => {}
        }
        if !self.picker.is_open() {
            // The user cancelled, so do not keep a large artwork in memory.
            self.to_save = None;
        }

        let photo = take_finished(&mut self.photo).map(|result| result.map(FileEvent::Photo));
        let font = take_finished(&mut self.font).map(|result| result.map(FileEvent::Font));
        let saved = take_finished(&mut self.saved).map(|result| result.map(FileEvent::Saved));

        let results = [photo, font, saved].into_iter().flatten();
        results.map(|result| result.unwrap_or_else(FileEvent::Failed)).collect()
    }

    fn open_font(&mut self, context: &Context, path: PathBuf) {
        self.font = Some(Task::spawn(context, move || {
            let font = Arc::new(load_font(&path)?);
            Ok(NamedFont { name: file_name(&path), font })
        }));
    }

    fn save(&mut self, context: &Context, path: PathBuf) {
        let Some(finished) = self.to_save.take() else {
            return;
        };

        self.saved = Some(Task::spawn(context, move || {
            let Finished { artwork, job, .. } = &*finished;
            save_artwork(&path, artwork, &job.config, &job.font, &AnimationConfig::default())?;
            Ok(path)
        }));
    }
}
