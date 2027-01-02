//! Tells the user how to begin.

use std::path::PathBuf;

use eframe::egui::{
    Align2, Color32, Context, FontId, Id, LayerId, Order, Rect, RichText, Spinner, Stroke,
    StrokeKind, Ui, vec2,
};
use egui_phosphor::regular as icons;

use crate::{
    action::{Action, ActionState},
    buttons::{Look, action_button},
    menu::show_recent,
};

/// About half the height of the welcome text, to centre it.
const HALF_HEIGHT: f32 = 145.0;

/// Fills the image area while there is no photo. Returns the chosen action.
pub fn show(ui: &mut Ui, state: &ActionState, recent: &[PathBuf]) -> Option<Action> {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.5 - HALF_HEIGHT).max(16.0));
        ui.label(RichText::new(icons::IMAGE).size(72.0).weak());
        ui.heading("Turn a photo into words");
        ui.label("Open a photo or drop one here");
        ui.add_space(8.0);
        let open = action_button(ui, Action::OpenPhoto, state, Look::Primary);
        let open = open.or(action_button(ui, Action::TakePhoto, state, Look::Labelled));

        if recent.is_empty() {
            return open;
        }
        ui.add_space(20.0);
        ui.weak("Recent photos");
        open.or(show_recent(ui, recent))
    })
    .inner
}

/// Fills the image area while the first photo is loading.
pub fn show_loading(ui: &mut Ui) {
    ui.centered_and_justified(|ui| ui.add(Spinner::new().size(40.0)));
}

/// Shows that files can be dropped, while the user drags them over the window.
pub fn show_drop_hint(context: &Context, area: Rect) {
    if context.input(|input| input.raw.hovered_files.is_empty()) {
        return;
    }

    let painter = context.layer_painter(LayerId::new(Order::Foreground, Id::unique("drop hint")));
    let accent = Stroke::new(3.0, context.global_style().visuals.selection.bg_fill);
    let target = area.shrink(16.0);

    painter.rect_filled(area, 0.0, Color32::from_black_alpha(180));
    painter.rect_stroke(target, 12.0, accent, StrokeKind::Inside);
    for (offset, text, size) in
        [(-28.0, icons::DOWNLOAD_SIMPLE, 48.0), (24.0, "Drop a photo or a font", 18.0)]
    {
        painter.text(
            target.center() + vec2(0.0, offset),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(size),
            Color32::WHITE,
        );
    }
}
