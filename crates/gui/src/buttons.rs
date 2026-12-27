//! Draws actions as buttons and menu entries.

use eframe::egui::{Button, Checkbox, Response, Role, Ui, WidgetInfo};

use crate::action::{Action, ActionState};

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Icon, name and shortcut, for menus.
    MenuEntry,
    /// Icon and name.
    Labelled,
    /// Icon and name in a strong colour, for the next step.
    Primary,
    /// Only the icon. The name appears as a tooltip.
    Icon,
}

/// Draws a button for `action` and returns the action when it is clicked.
pub fn action_button(
    ui: &mut Ui,
    action: Action,
    state: &ActionState,
    look: Look,
) -> Option<Action> {
    let is_on = state.is_on(action);
    let is_enabled = state.is_enabled(action);
    let shortcut = action.shortcut_text(ui.ctx());

    let mut button = match look {
        Look::Icon => Button::new(action.icon()),
        _ => Button::new((action.icon(), action.label())),
    };
    if let Some(is_on) = is_on {
        button = button.selected(is_on);
    }
    if look == Look::MenuEntry
        && let Some(shortcut) = &shortcut
    {
        button = button.shortcut_text(shortcut);
    }

    let response = ui
        .scope(|ui| {
            if look == Look::Primary && is_enabled {
                let selection = ui.visuals().selection;
                ui.visuals_mut().override_text_color = Some(selection.stroke.color);
                button = button.fill(selection.bg_fill);
            }
            ui.add_enabled(is_enabled, button)
        })
        .inner;
    describe(&response, action.label(), is_on);

    let is_clicked = response.clicked();
    if let Some(text) = tooltip(action, look, shortcut) {
        response.on_hover_text(text);
    }
    is_clicked.then_some(action)
}

/// Draws a checkbox for an `action` that is a switch, explained by `hint`.
pub fn action_checkbox(
    ui: &mut Ui,
    action: Action,
    state: &ActionState,
    hint: &str,
) -> Option<Action> {
    let mut is_on = state.is_on(action).unwrap_or_default();
    let response =
        ui.add_enabled(state.is_enabled(action), Checkbox::new(&mut is_on, action.label()));

    response.on_hover_text(hint).clicked().then_some(action)
}

/// Gives a button a name for screen readers, which cannot read icons.
pub fn name_button(response: &Response, name: &str) {
    describe(response, name, None);
}

fn describe(response: &Response, name: &str, is_on: Option<bool>) {
    let is_enabled = response.enabled();

    response.widget_info(|| match is_on {
        Some(is_on) => WidgetInfo::selected(Role::Button, is_enabled, is_on, name),
        None => WidgetInfo::labeled(Role::Button, is_enabled, name),
    });
}

/// What the button itself does not show.
fn tooltip(action: Action, look: Look, shortcut: Option<String>) -> Option<String> {
    match (look, shortcut) {
        (Look::MenuEntry, _) => None,
        (Look::Icon, Some(shortcut)) => Some(format!("{} ({shortcut})", action.label())),
        (Look::Icon, None) => Some(action.label().to_owned()),
        (_, shortcut) => shortcut,
    }
}
