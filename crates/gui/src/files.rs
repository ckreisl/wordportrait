//! Opens and saves the user's files without blocking the window.

use std::{
    ops::ControlFlow,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
};

use anyhow::Error;
use eframe::egui::Context;
use image::DynamicImage;
use wordportrait_core::{AnimationConfig, Rendered};
use wordportrait_files::{LoadedImage, OutputFormat, load_font, load_image, save_artwork};

use crate::{
    canvas::Canvas,
    picker::{Picked, Picker, file_name},
    preview::photo_to_texture_image,
    settings::NamedFont,
    task::{Task, take_finished},
    worker::Finished,
};

/// Explains why [`Files::confirm_closing`] kept the window open.
pub const STILL_SAVING: &str =
    "The animation is not saved yet. Close the window again to quit without it.";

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

/// The animation that is being saved.
#[derive(Default)]
struct ExportProgress {
    percent: AtomicU32,
    is_cancelled: AtomicBool,
}

impl ExportProgress {
    fn report(&self, part: f32) -> ControlFlow<()> {
        self.percent.store((part * 100.0) as u32, Ordering::Relaxed);

        if self.is_cancelled.load(Ordering::Relaxed) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }
}

/// Lets the user choose files, and reads and writes them.
#[derive(Default)]
pub struct Files {
    picker: Picker,
    /// The artwork the user is choosing a file for, and how to animate it.
    to_save: Option<(Arc<Finished>, AnimationConfig)>,
    photo: Option<Task<Photo>>,
    font: Option<Task<NamedFont>>,
    saved: Option<Task<PathBuf>>,
    /// Set if the file that was saved last is an animation.
    export: Option<Arc<ExportProgress>>,
    has_warned_about_closing: bool,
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

    /// Asks where to save the `artwork` made from the photo at `photo`.
    pub fn ask_target(
        &mut self,
        artwork: &Arc<Finished>,
        photo: &Path,
        format: OutputFormat,
        animation: &AnimationConfig,
    ) {
        self.to_save = Some((Arc::clone(artwork), animation.clone()));
        self.picker.ask_target(photo, format);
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

    /// What is being loaded or saved, in words for the user.
    pub fn work(&self) -> Option<String> {
        if self.is_loading() {
            return Some("Loading photo…".to_owned());
        }
        self.is_saving().then(|| match &self.export {
            Some(export) => {
                format!("Saving animation… {} %", export.percent.load(Ordering::Relaxed))
            }
            None => "Saving…".to_owned(),
        })
    }

    /// Whether an animation is being saved, which [`Self::cancel_export`] can stop.
    pub fn is_exporting(&self) -> bool {
        self.is_saving() && self.export.is_some()
    }

    /// Stops saving an animation. No file is written then.
    pub fn cancel_export(&self) {
        if let Some(export) = &self.export {
            export.is_cancelled.store(true, Ordering::Relaxed);
        }
    }

    /// Whether the window may close. Animations take long, so the user has to ask twice, and
    /// then loses the one that is being saved.
    pub fn confirm_closing(&mut self) -> bool {
        if self.is_exporting() && !self.has_warned_about_closing {
            self.has_warned_about_closing = true;
            return false;
        }

        self.cancel_export();
        true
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
        let results = results.filter(|result| !is_cancelled(result));
        results.map(|result| result.unwrap_or_else(FileEvent::Failed)).collect()
    }

    fn open_font(&mut self, context: &Context, path: PathBuf) {
        self.font = Some(Task::spawn(context, move || {
            let font = Arc::new(load_font(&path)?);
            Ok(NamedFont { name: file_name(&path), font })
        }));
    }

    fn save(&mut self, context: &Context, path: PathBuf) {
        let Some((finished, mut animation)) = self.to_save.take() else {
            return;
        };

        animation.zoom &= can_zoom(&path);
        let export = Arc::<ExportProgress>::default();
        let is_animated = OutputFormat::from_path(&path).is_ok_and(OutputFormat::is_animated);
        self.export = is_animated.then(|| Arc::clone(&export));
        self.has_warned_about_closing = false;
        self.saved = Some(Task::spawn(context, move || {
            let Finished { artwork, job, .. } = &*finished;
            let rendered =
                Rendered { artwork, photo: &job.photo, config: &job.config, font: &job.font };

            save_artwork(&path, rendered, &animation, &|part| export.report(part))?;
            Ok(path)
        }));
    }
}

/// Whether the user stopped the work, who then needs no message about it.
fn is_cancelled(result: &anyhow::Result<FileEvent>) -> bool {
    let error = result.as_ref().err().and_then(|error| error.downcast_ref());
    error == Some(&wordportrait_core::Error::Cancelled)
}

/// With a moving camera, GIF files become far too large to share.
fn can_zoom(path: &Path) -> bool {
    OutputFormat::from_path(path).is_ok_and(|format| format != OutputFormat::Gif)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_videos_zoom() {
        assert!(can_zoom(Path::new("a.mp4")));
        assert!(!can_zoom(Path::new("a.GIF")));
    }
}
