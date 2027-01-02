//! Dialogs on top of the application.

use eframe::egui::{Align, Context, Frame, Grid, Id, Layout, Modal, RichText, Ui};

use image::DynamicImage;

use crate::{action::SHORTCUTS, camera::Camera, export::Export};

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
            let width: f32 = if matches!(self, Self::Camera(_)) { 560.0 } else { 380.0 };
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

    Grid::new("shortcuts").num_columns(2).striped(true).min_col_width(180.0).show(ui, |ui| {
        // Simple shortcuts are used more often than those with Shift.
        let (with_shift, simple): (Vec<_>, Vec<_>) =
            SHORTCUTS.iter().partition(|(shortcut, _)| shortcut.modifiers.shift);

        for (shortcut, action) in simple.into_iter().chain(with_shift) {
            let text = ui.ctx().format_shortcut(&shortcut);
            if action.shortcut_text(ui.ctx()).as_ref() == Some(&text) {
                show_entry(ui, action.label(), &text);
            }
        }
        for (name, gesture) in GESTURES {
            show_entry(ui, name, gesture);
        }
    });
}

fn show_entry(ui: &mut Ui, name: &str, input: &str) {
    ui.label(name);
    ui.label(RichText::new(input).strong());
    ui.end_row();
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
