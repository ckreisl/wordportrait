//! Dialogs with information about the application.

use eframe::egui::{Align, Context, Frame, Grid, Id, Layout, Modal, RichText, Ui};

use crate::action::SHORTCUTS;

/// Mouse and touch gestures that work on the image.
const GESTURES: [(&str, &str); 3] =
    [("Zoom", "Scroll or pinch"), ("Move the image", "Drag"), ("Fit to window", "Double-click")];

/// A dialog on top of the application.
#[derive(Debug, Clone, Copy)]
pub enum Dialog {
    /// Lists all shortcuts.
    Shortcuts,
    /// Describes the application.
    About,
}

impl Dialog {
    /// Draws the dialog and returns whether the user wants to close it.
    pub fn show(self, context: &Context) -> bool {
        let modal = Modal::new(Id::unique("dialog"));
        let frame = Frame::popup(&context.global_style()).inner_margin(16.0);
        let response = modal.frame(frame).show(context, |ui| {
            ui.set_width(380.0);
            match self {
                Self::Shortcuts => show_shortcuts(ui),
                Self::About => show_about(ui),
            }
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| ui.button("Close").clicked())
                .inner
        });

        response.inner || response.should_close()
    }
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
