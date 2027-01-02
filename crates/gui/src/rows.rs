//! Rows of the settings panel: a name, a control and a button to reset it.

use std::ops::RangeInclusive;

use eframe::egui::{
    Align, Button, CursorIcon, Label, Layout, Response, RichText, Role, Sense, Slider, Ui,
    WidgetInfo, emath::Numeric, vec2,
};
use egui_phosphor::regular as icons;

use crate::buttons::name_button;

/// Width of the names and info icons in front of the controls.
const NAME_WIDTH: f32 = 112.0;

/// Width kept free for the reset button.
const RESET_WIDTH: f32 = 20.0;

/// Width of the number behind a slider.
const VALUE_WIDTH: f32 = 56.0;

/// Width at which explanations are wrapped.
const HINT_WIDTH: f32 = 300.0;

/// The setting a row edits.
pub struct Row<'a, T> {
    /// Name shown in front of the control.
    pub name: &'a str,
    /// Explanation shown by the info icon.
    pub hint: &'a str,
    /// The current value.
    pub value: &'a mut T,
    /// The value after a reset.
    pub default: T,
}

impl<T: PartialEq> Row<'_, T> {
    /// Draws the row with any control.
    ///
    /// Screen readers use the name of the row for the returned response, so
    /// buttons with their own names must be returned as a group.
    pub fn show(self, ui: &mut Ui, control: impl FnOnce(&mut Ui, &mut T) -> Response) {
        ui.horizontal(|ui| {
            let size = vec2(NAME_WIDTH, ui.spacing().interact_size.y);
            let layout = Layout::left_to_right(Align::Center);
            let name = ui.allocate_ui_with_layout(size, layout, |ui| {
                ui.set_min_width(NAME_WIDTH);
                let explain = |ui: &mut Ui| show_hint(ui, self.name, self.hint);
                let label = ui.label(self.name).on_hover_ui(explain);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    info_icon(ui, self.name, self.hint);
                });
                label
            });

            control(ui, self.value).labelled_by(name.inner.id);

            if *self.value != self.default && show_reset(ui, self.name) {
                *self.value = self.default;
            }
        });
    }
}

impl<T: Numeric> Row<'_, T> {
    /// Draws the row with a slider, which `adjust` can change.
    pub fn show_slider(
        self,
        ui: &mut Ui,
        range: RangeInclusive<T>,
        adjust: impl FnOnce(Slider<'_>) -> Slider<'_>,
    ) {
        self.show(ui, |ui, value| {
            let slider_width = control_width(ui) - VALUE_WIDTH - ui.spacing().item_spacing.x;
            ui.spacing_mut().slider_width = slider_width.max(40.0);
            ui.spacing_mut().interact_size.x = VALUE_WIDTH;

            ui.add(adjust(Slider::new(value, range)))
        });
    }
}

/// Draws an icon that explains a setting as soon as the pointer is on it.
pub fn info_icon(ui: &mut Ui, name: &str, hint: &str) {
    let icon = Label::new(RichText::new(icons::INFO).weak()).sense(Sense::hover());
    let response = ui.add(icon).on_hover_cursor(CursorIcon::Help);

    // Screen readers have no pointer, so they read the explanation itself.
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{name}: {hint}")));
    if response.hovered() {
        response.show_tooltip_ui(|ui| show_hint(ui, name, hint));
    }
}

fn show_hint(ui: &mut Ui, name: &str, hint: &str) {
    ui.set_max_width(HINT_WIDTH);
    ui.label(RichText::new(name).strong());
    ui.label(hint);
}

/// Width of a control that leaves room for the reset button.
pub fn control_width(ui: &Ui) -> f32 {
    ui.available_width() - RESET_WIDTH - ui.spacing().item_spacing.x
}

/// Shows a fraction as a percentage.
pub fn percent(slider: Slider<'_>) -> Slider<'_> {
    slider.custom_formatter(|value, _| format!("{} %", short(value * 100.0))).custom_parser(
        |text| {
            let number: f64 = text.trim_end_matches('%').trim().parse().ok()?;
            Some(number / 100.0)
        },
    )
}

/// Writes a number with one decimal, or none if that is zero.
pub fn short(value: f64) -> String {
    let text = format!("{value:.1}");

    text.strip_suffix(".0").map_or(text.clone(), ToOwned::to_owned)
}

/// Draws the heading of a group of rows.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new(title).strong());
}

fn show_reset(ui: &mut Ui, name: &str) -> bool {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let response = ui.add(Button::new(icons::ARROW_COUNTER_CLOCKWISE).frame(false));
        name_button(&response, &format!("Reset {}", name.to_lowercase()));

        response.on_hover_text("Reset to default").clicked()
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_are_shown_only_when_they_matter() {
        assert_eq!(short(50.0), "50");
        assert_eq!(short(0.5), "0.5");
        assert_eq!(short(9.96), "10");
    }
}
