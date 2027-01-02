//! Keeps the artwork in step with the settings, at once or on request.

use std::sync::Arc;

use eframe::{Storage, egui::ColorImage};
use image::DynamicImage;
use wordportrait_core::Error;

use crate::{
    settings::Settings,
    worker::{Finished, Job, Update, Worker},
};

const STORAGE_KEY: &str = "auto_render";

/// State of the most recent render.
#[derive(Default)]
pub enum RenderState {
    /// Nothing was rendered yet.
    #[default]
    Idle,
    /// Completed part, from 0 to 1.
    Running(f32),
    /// The render is complete.
    Finished(Arc<Finished>),
    /// The render could not run, for this reason.
    Failed(String),
}

impl RenderState {
    /// Says what to do about a render that could not run.
    pub fn failed(error: &Error) -> Self {
        Self::Failed(match error {
            // The panel shows the reason next to the words.
            Error::MissingGlyph(_)
            | Error::InvisibleWord(_)
            | Error::InvalidSetting { name: "text", .. } => {
                "The image is out of date. Check the words.".to_owned()
            }
            Error::ImageTooLarge { actual, limit } => too_large(*actual, *limit),
            error => error.to_string(),
        })
    }
}

/// Says what to do about a photo above the limit.
pub fn too_large(actual: f64, limit: f64) -> String {
    format!(
        "The photo has {actual:.0} megapixels, but the limit is {limit:.0}. \
         Raise the photo limit under Advanced."
    )
}

/// Starts renders and knows whether the last one still fits the settings.
pub struct Renderer {
    worker: Worker,
    state: RenderState,
    /// The settings of the most recent render of the open photo.
    rendered: Option<Settings>,
    /// Whether changed settings are rendered without being asked.
    pub is_automatic: bool,
}

impl Renderer {
    /// Creates a renderer. `notify` is called whenever there is news.
    pub fn new(notify: impl Fn() + Send + 'static) -> Self {
        Self {
            worker: Worker::new(notify),
            state: RenderState::Idle,
            rendered: None,
            is_automatic: true,
        }
    }

    /// Restores whether to render automatically.
    pub fn restore(&mut self, storage: Option<&dyn Storage>) {
        if let Some(is_automatic) =
            storage.and_then(|storage| eframe::get_value(storage, STORAGE_KEY))
        {
            self.is_automatic = is_automatic;
        }
    }

    /// Stores whether to render automatically.
    pub fn store(&self, storage: &mut dyn Storage) {
        eframe::set_value(storage, STORAGE_KEY, &self.is_automatic);
    }

    /// State of the most recent render.
    pub fn state(&self) -> &RenderState {
        &self.state
    }

    /// The artwork, if the most recent render is complete.
    pub fn finished(&self) -> Option<&Arc<Finished>> {
        match &self.state {
            RenderState::Finished(finished) => Some(finished),
            _ => None,
        }
    }

    /// Whether a render with `settings` would change the image.
    pub fn is_outdated(&self, settings: &Settings) -> bool {
        self.rendered.as_ref().is_none_or(|rendered| !settings.gives_same_result(rendered))
    }

    /// Renders `photo` and cancels the render that is running.
    pub fn start(&mut self, photo: &Arc<DynamicImage>, settings: &Settings) {
        self.state = RenderState::Running(0.0);
        self.rendered = Some(settings.clone());
        self.worker.start(Job {
            photo: Arc::clone(photo),
            config: settings.to_config(),
            font: Arc::clone(&settings.font.font),
        });
    }

    /// Forgets everything about the previous photo.
    pub fn reset(&mut self) {
        self.worker.cancel();
        self.state = RenderState::Idle;
        self.rendered = None;
    }

    /// Picks up news and returns the latest preview.
    pub fn update(&mut self) -> Option<ColorImage> {
        let mut latest = None;

        while let Some(update) = self.worker.poll() {
            self.state = match update {
                Update::Progress { preview, fraction } => {
                    latest = Some(preview);
                    RenderState::Running(fraction)
                }
                Update::Finished { preview, result } => {
                    latest = Some(preview);
                    RenderState::Finished(result)
                }
                Update::Failed(error) => RenderState::failed(&error),
            };
        }
        latest
    }
}
