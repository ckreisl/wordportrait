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
use wordportrait_core::AnimationConfig;
use wordportrait_files::{LoadedImage, OutputFormat, load_font, load_image, save_artwork};

use crate::{
    photo::Photo,
    picker::{Picked, Picker, file_name},
    settings::NamedFont,
    task::{Task, take_finished},
    worker::Finished,
};

/// Explains why [`Files::confirm_closing`] kept the window open.
pub const STILL_SAVING: &str =
    "The animation is not saved yet. Close the window again to quit without it.";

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

/// The active file operation shown in the status bar.
pub enum FileWork {
    /// A photo is being opened.
    Loading,
    /// An artwork is being saved.
    Saving,
    /// An animation can be cancelled. The number is the percentage completed.
    Exporting(u32),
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
    /// Present only while an animation is being saved.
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

    /// Keep a cancellable export visible even when the user opens a new photo.
    pub fn work(&self) -> Option<FileWork> {
        if let Some(export) = &self.export {
            let percent = export.percent.load(Ordering::Relaxed);
            if percent < 100 && !export.is_cancelled.load(Ordering::Relaxed) {
                return Some(FileWork::Exporting(percent));
            }
        }
        if self.is_saving() {
            Some(FileWork::Saving)
        } else {
            self.is_loading().then_some(FileWork::Loading)
        }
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
        if matches!(self.work(), Some(FileWork::Exporting(_))) && !self.has_warned_about_closing {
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
        self.prepare(context, Some(path.clone()), background, move || load_image(&path));
    }

    /// Opens a photo from the camera. It is kept in memory only.
    pub fn open_shot(&mut self, context: &Context, image: DynamicImage, background: [u8; 3]) {
        self.prepare(context, None, background, || Ok(LoadedImage { image, warning: None }));
    }

    fn prepare(
        &mut self,
        context: &Context,
        path: Option<PathBuf>,
        background: [u8; 3],
        load: impl FnOnce() -> anyhow::Result<LoadedImage> + Send + 'static,
    ) {
        let canvas_context = context.clone();

        self.photo = Some(Task::spawn(context, move || {
            Ok(Photo::new(&canvas_context, path, load()?, background))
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

        if saved.is_some() {
            self.export = None;
        }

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

        let format = OutputFormat::from_path(&path).ok();
        animation.zoom &= format.is_some_and(crate::export::can_zoom);
        let export = Arc::<ExportProgress>::default();
        let is_animated = format.is_some_and(OutputFormat::is_animated);
        self.export = is_animated.then(|| Arc::clone(&export));
        self.has_warned_about_closing = false;
        self.saved = Some(Task::spawn(context, move || {
            save_artwork(&path, finished.rendered(), &animation, &|part| export.report(part))?;
            Ok(path)
        }));
    }
}

/// Whether the user stopped the work, who then needs no message about it.
fn is_cancelled(result: &anyhow::Result<FileEvent>) -> bool {
    let error = result.as_ref().err().and_then(|error| error.downcast_ref());
    error == Some(&wordportrait_core::Error::Cancelled)
}

#[cfg(test)]
mod tests {
    use std::{
        thread,
        time::{Duration, Instant},
    };

    use super::*;

    #[test]
    fn a_shot_has_no_file() {
        let context = Context::default();
        let mut files = Files::default();
        files.open_shot(&context, DynamicImage::new_rgb8(4, 2), [255; 3]);

        let deadline = Instant::now() + Duration::from_secs(10);
        let photo = loop {
            if let Some(result) = take_finished(&mut files.photo) {
                break result.unwrap();
            }
            assert!(Instant::now() < deadline, "the photo was not prepared");
            thread::sleep(Duration::from_millis(1));
        };

        assert_eq!(photo.path, None, "it must not appear in the list of recent photos");
        assert_eq!(file_name(photo.path_or_name()), "Camera photo");
        assert_eq!(photo.canvas.photo_size(), [4, 2]);
    }
}
