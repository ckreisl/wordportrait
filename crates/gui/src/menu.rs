//! The menu bar.

use std::path::{Path, PathBuf};

use eframe::egui::{Button, MenuBar, ThemePreference, Ui};
use egui_phosphor::regular as icons;

use crate::{
    action::{Action, ActionState},
    buttons::{Look, action_button, name_button},
    picker::file_name,
};

const INTERFACE_SIZES: [u32; 6] = [80, 90, 100, 110, 125, 150];

/// Actions of a menu; `None` draws a line.
type Entries = [Option<Action>];

const EDIT: &Entries = &[
    Some(Action::Undo),
    Some(Action::Redo),
    None,
    Some(Action::Render),
    Some(Action::ToggleAutoRender),
    None,
    Some(Action::OpenFont),
    Some(Action::ResetSettings),
];
const VIEW: &Entries = &[
    Some(Action::ToggleCompare),
    Some(Action::ToggleOriginal),
    Some(Action::TogglePanel),
    None,
    Some(Action::ZoomIn),
    Some(Action::ZoomOut),
    Some(Action::ZoomToFit),
    Some(Action::ZoomToActualSize),
    None,
];
const HELP: &Entries = &[Some(Action::ShowShortcuts), Some(Action::ShowAbout)];

/// Draws the menu bar and returns the chosen action.
pub fn show(ui: &mut Ui, state: &ActionState, recent: &[PathBuf]) -> Option<Action> {
    let mut chosen = None;

    MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| chosen = chosen.or(show_file(ui, state, recent)));
        ui.menu_button("Edit", |ui| chosen = chosen.or(show_entries(ui, state, EDIT)));
        ui.menu_button("View", |ui| {
            chosen = chosen.or(show_entries(ui, state, VIEW));
            ui.menu_button((icons::PALETTE, "Theme"), show_themes);
            ui.menu_button((icons::TEXT_T, "Interface size"), show_sizes);
        });
        ui.menu_button("Help", |ui| chosen = chosen.or(show_entries(ui, state, HELP)));
    });

    chosen
}

/// Draws one button per photo and returns the action that opens the clicked one.
pub fn show_recent(ui: &mut Ui, recent: &[PathBuf]) -> Option<Action> {
    let is_clicked = |ui: &mut Ui, path: &Path| {
        let name = file_name(path);
        let response = ui.add(Button::new((icons::IMAGE, name.as_str())));
        name_button(&response, &name);

        response.on_hover_text(path.display().to_string()).clicked()
    };

    let mut chosen = None;
    for (index, path) in recent.iter().enumerate() {
        if is_clicked(ui, path) {
            chosen = Some(Action::OpenRecent(index));
        }
    }
    chosen
}

fn show_entries(ui: &mut Ui, state: &ActionState, entries: &Entries) -> Option<Action> {
    let mut chosen = None;

    for entry in entries {
        match entry {
            Some(action) => {
                chosen = chosen.or(action_button(ui, *action, state, Look::MenuEntry));
            }
            None => _ = ui.separator(),
        }
    }
    chosen
}

fn show_file(ui: &mut Ui, state: &ActionState, recent: &[PathBuf]) -> Option<Action> {
    let mut chosen = show_entries(ui, state, &[Some(Action::OpenPhoto), Some(Action::TakePhoto)]);

    ui.add_enabled_ui(!recent.is_empty(), |ui| {
        ui.menu_button((icons::CLOCK_COUNTER_CLOCKWISE, "Open recent"), |ui| {
            chosen = chosen.or(show_recent(ui, recent));
            ui.separator();
            chosen = chosen.or(action_button(ui, Action::ClearRecent, state, Look::MenuEntry));
        });
    });

    let rest =
        [None, Some(Action::SaveArtwork), Some(Action::ExportAnimation), None, Some(Action::Quit)];
    chosen.or(show_entries(ui, state, &rest))
}

fn show_themes(ui: &mut Ui) {
    let current = ui.ctx().options(|options| options.theme_preference);

    for (theme, icon, name) in [
        (ThemePreference::System, icons::DESKTOP, "Same as system"),
        (ThemePreference::Light, icons::SUN, "Light"),
        (ThemePreference::Dark, icons::MOON, "Dark"),
    ] {
        let response = ui.add(Button::selectable(theme == current, (icon, name)));
        name_button(&response, name);
        if response.clicked() {
            ui.ctx().set_theme(theme);
        }
    }
}

fn show_sizes(ui: &mut Ui) {
    let current = (ui.ctx().zoom_factor() * 100.0).round() as u32;

    for percent in INTERFACE_SIZES {
        if ui.selectable_label(percent == current, format!("{percent} %")).clicked() {
            ui.ctx().set_zoom_factor(percent as f32 / 100.0);
        }
    }
}
