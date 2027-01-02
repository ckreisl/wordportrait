//! Dialogs on top of the application.

use eframe::egui::{Align, Context, Frame, Id, Layout, Margin, Modal, RichText, Ui};
use image::DynamicImage;

use crate::{action::Action, camera::Camera, export::Export};

/// Actions with shortcuts, by topic.
const FILE: (&str, &[Action]) =
    ("File", &[Action::OpenPhoto, Action::SaveArtwork, Action::ExportAnimation, Action::Quit]);
const EDIT: (&str, &[Action]) = ("Edit", &[Action::Undo, Action::Redo, Action::Render]);
const HELP: (&str, &[Action]) = ("Help", &[Action::ShowShortcuts]);
const VIEW: (&str, &[Action]) = (
    "View",
    &[
        Action::ToggleCompare,
        Action::ToggleOriginal,
        Action::TogglePanel,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ZoomToFit,
        Action::ZoomToActualSize,
    ],
);

/// Mouse and touch gestures that work on the image.
const GESTURES: [(&str, &str); 3] =
    [("Zoom", "Scroll or pinch"), ("Move the image", "Drag"), ("Fit to window", "Double-click")];

/// Space between the border of a dialog and its content.
pub const MARGIN: f32 = 16.0;

/// A dialog on top of the application.
pub enum Dialog {
    /// Lists all shortcuts.
    Shortcuts,
    /// Describes the application.
    About,
    /// Sets up an animation.
    Export,
    /// Takes a photo.
    Camera(Camera),
}

/// How the user ended a dialog.
#[derive(Debug, PartialEq)]
pub enum Decision {
    /// Nothing more to do.
    Close,
    /// Save the animation.
    Export,
    /// Use this photo.
    Photo(DynamicImage),
}

/// The dialog that is open, if any, and what the user entered.
#[derive(Default)]
pub struct Dialogs {
    current: Option<Dialog>,
    /// The settings of the next animation.
    pub export: Export,
}

impl Dialogs {
    /// Opens a dialog.
    pub fn open(&mut self, dialog: Dialog) {
        self.current = Some(dialog);
    }

    /// Whether a dialog covers the application.
    pub fn is_open(&self) -> bool {
        self.current.is_some()
    }

    /// Draws the dialog and returns the decision that closed it.
    pub fn show(&mut self, context: &Context) -> Option<Decision> {
        let decision = self.current.as_mut()?.show(context, &mut self.export);
        if decision.is_some() {
            self.current = None;
        }
        decision
    }
}

impl Dialog {
    /// Returns nothing while the dialog stays open.
    fn show(&mut self, context: &Context, export: &mut Export) -> Option<Decision> {
        let modal = Modal::new(Id::unique("dialog"));
        let frame = Frame::popup(&context.global_style()).inner_margin(MARGIN);
        let response = modal.frame(frame).show(context, |ui| {
            let is_wide = matches!(self, Self::Shortcuts | Self::Camera(_));
            let width: f32 = if is_wide { 560.0 } else { 380.0 };
            ui.set_width(width.min(context.content_rect().width() - 2.0 * MARGIN - 16.0));
            match self {
                Self::Shortcuts => show_shortcuts(ui),
                Self::About => show_about(ui),
                Self::Export => return export.show(ui),
                Self::Camera(camera) => return camera.show(ui),
            }
            ui.add_space(12.0);
            show_close(ui)
        });

        let is_closed = response.should_close();
        response.inner.or(is_closed.then_some(Decision::Close))
    }
}

fn show_close(ui: &mut Ui) -> Option<Decision> {
    let layout = Layout::right_to_left(Align::Min);
    let is_clicked = ui.with_layout(layout, |ui| ui.button("Close").clicked()).inner;

    is_clicked.then_some(Decision::Close)
}

fn show_shortcuts(ui: &mut Ui) {
    ui.heading("Keyboard shortcuts");
    ui.add_space(8.0);

    ui.spacing_mut().item_spacing.x = 32.0;
    ui.columns_const(|[left, right]| {
        for topic in [FILE, EDIT, HELP] {
            show_topic(left, topic);
        }
        show_topic(right, VIEW);

        show_title(right, "Mouse and touch");
        for (name, gesture) in GESTURES {
            show_entry(right, name, |ui| _ = ui.weak(gesture));
        }
    });
}

fn show_topic(ui: &mut Ui, (title, actions): (&str, &[Action])) {
    show_title(ui, title);
    for action in actions {
        let keys = action.shortcut_text(ui.ctx()).unwrap_or_default();
        show_entry(ui, action.label(), |ui| show_keys(ui, &keys));
    }
}

fn show_title(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong());
}

/// Draws a name on the left and what to press on the right, which is filled from right to left.
fn show_entry(ui: &mut Ui, name: &str, show_input: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), show_input);
    });
}

/// Draws every key of a shortcut as a small keycap.
fn show_keys(ui: &mut Ui, keys: &str) {
    ui.spacing_mut().item_spacing.x = 4.0;

    for key in keys.rsplit('+') {
        Frame::new()
            .fill(ui.visuals().widgets.inactive.weak_bg_fill)
            .corner_radius(4)
            .inner_margin(Margin::symmetric(6, 2))
            .show(ui, |ui| ui.small(key));
    }
}

fn show_about(ui: &mut Ui) {
    ui.heading("Word Portrait");
    ui.weak(concat!("Version ", env!("CARGO_PKG_VERSION")));
    ui.add_space(8.0);
    ui.label("Rebuilds an image out of words.");
    ui.add_space(8.0);
    ui.label(
        "By Christoph Schaan. The original algorithm was developed together with Fiete Botschen.",
    );
    ui.hyperlink_to(
        "Based on an idea by Jeff Clark",
        "http://www.neoformix.com/2008/EinsteinWordPortrait.html",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::SHORTCUTS;

    #[test]
    fn every_shortcut_is_listed() {
        let listed = [FILE, EDIT, HELP, VIEW].map(|(_, actions)| actions).concat();

        assert!(SHORTCUTS.iter().all(|(_, action)| listed.contains(action)));
    }
}
