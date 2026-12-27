//! Takes back and repeats changes of the settings.

use eframe::egui::{Context, util::undoer::Undoer};

use crate::settings::Settings;

/// Past versions of the settings.
#[derive(Default)]
pub struct History(Undoer<Settings>);

impl History {
    /// Notices changes. Must be called in every frame.
    pub fn record(&mut self, context: &Context, current: &Settings) {
        self.0.feed_state(context.input(|input| input.time), current);

        if self.0.is_in_flux() {
            // A change is recorded once the settings have not moved for a while.
            context.request_repaint_after_secs(1.0);
        }
    }

    /// Whether [`Self::undo`] has an effect.
    pub fn can_undo(&self, current: &Settings) -> bool {
        self.0.has_undo(current)
    }

    /// Whether [`Self::redo`] has an effect.
    pub fn can_redo(&self, current: &Settings) -> bool {
        self.0.has_redo(current)
    }

    /// Returns to the version before the last change.
    pub fn undo(&mut self, current: &mut Settings) {
        if let Some(settings) = self.0.undo(current) {
            *current = settings.clone();
        }
    }

    /// Repeats the change that was taken back last.
    pub fn redo(&mut self, current: &mut Settings) {
        if let Some(settings) = self.0.redo(current) {
            *current = settings.clone();
        }
    }
}
