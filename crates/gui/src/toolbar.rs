//! The most important actions as buttons.

use eframe::egui::{Sides, Ui};

use crate::{
    action::{Action, ActionState},
    buttons::{Look, action_button, action_checkbox},
    hints,
};

/// Width in points below which the buttons on the right lose their names.
const WIDTH_FOR_NAMES: f32 = 820.0;

/// Draws the toolbar and returns the chosen action.
pub fn show(ui: &mut Ui, state: &ActionState) -> Option<Action> {
    let has_space = ui.available_width() >= WIDTH_FOR_NAMES;
    let view_look = if has_space { Look::Labelled } else { Look::Icon };

    let (left, right) = Sides::new().show(
        ui,
        |ui| {
            let open = action_button(ui, Action::OpenPhoto, state, Look::Labelled);
            let take = action_button(ui, Action::TakePhoto, state, Look::Icon);
            // Only the next step stands out.
            let save_look = if state.can_render { Look::Labelled } else { Look::Primary };
            let save = action_button(ui, Action::SaveArtwork, state, save_look);
            let export = action_button(ui, Action::ExportAnimation, state, Look::Icon);
            ui.separator();
            let undo = action_button(ui, Action::Undo, state, Look::Icon);
            let redo = action_button(ui, Action::Redo, state, Look::Icon);

            ui.separator();
            let render = action_button(ui, Action::Render, state, Look::Primary);
            let automatic =
                action_checkbox(ui, Action::ToggleAutoRender, state, hints::AUTO_RENDER);

            open.or(take).or(save).or(export).or(undo).or(redo).or(render).or(automatic)
        },
        // This side is filled from right to left.
        |ui| {
            let panel = action_button(ui, Action::TogglePanel, state, Look::Icon);
            let original = action_button(ui, Action::ToggleOriginal, state, view_look);
            let compare = action_button(ui, Action::ToggleCompare, state, view_look);

            panel.or(original).or(compare)
        },
    );

    left.or(right)
}
