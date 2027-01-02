//! The status bar: what the application is doing, and the zoom.

use eframe::egui::{Button, ProgressBar, RichText, Sides, Spinner, Ui, vec2};
use egui_phosphor::regular as icons;

use crate::{
    action::{Action, ActionState},
    buttons::{Look, action_button},
    files::FileWork,
    renderer::RenderState,
    theme::ACCENT,
    worker::Finished,
};

/// What the status bar shows.
pub struct Status<'a> {
    /// The most recent render.
    pub render: &'a RenderState,
    /// Work on a file, which is more important than the render.
    pub file_work: Option<FileWork>,
    /// Screen pixels per photo pixel in percent, if a photo is open.
    pub zoom_percent: Option<f32>,
}

impl Status<'_> {
    /// Draws the status bar and returns the chosen action.
    pub fn show(&self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let (cancel, action) = Sides::new().shrink_left().truncate().show(
            ui,
            |ui| self.show_work(ui, state),
            |ui| self.zoom_percent.and_then(|percent| show_zoom(ui, state, percent)),
        );

        cancel.or(action)
    }

    fn show_work(&self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        match &self.file_work {
            Some(FileWork::Loading) => show_file_work(ui, "Loading photo…"),
            Some(FileWork::Saving) => show_file_work(ui, "Saving…"),
            Some(FileWork::Exporting(percent)) => {
                show_file_work(ui, &format!("Saving animation… {percent} %"));
                return action_button(ui, Action::CancelExport, state, Look::Labelled);
            }
            None if state.can_render && !self.is_running() => show_request(ui, self.render),
            None => show_render(ui, self.render),
        }
        None
    }

    fn is_running(&self) -> bool {
        matches!(self.render, RenderState::Running(_))
    }
}

/// Says that the image does not show the current settings.
fn show_request(ui: &mut Ui, render: &RenderState) {
    ui.label(Action::Render.icon());
    ui.label(match render {
        RenderState::Idle => "Press Render to draw the photo with words",
        _ => "Settings changed. Press Render to update the image",
    });
}

fn show_file_work(ui: &mut Ui, work: &str) {
    ui.add(Spinner::new().size(14.0));
    ui.label(work);
}

fn show_render(ui: &mut Ui, render: &RenderState) {
    match render {
        RenderState::Idle => _ = ui.weak("No photo open"),
        RenderState::Running(fraction) => {
            ui.add(
                ProgressBar::new(*fraction).fill(ACCENT).desired_width(160.0).desired_height(8.0),
            );
            ui.label(format!("Drawing words… {:.0} %", fraction * 100.0));
        }
        RenderState::Finished(finished) => show_result(ui, finished),
        RenderState::Failed(reason) => {
            let color = ui.visuals().error_fg_color;
            ui.label(RichText::new(icons::WARNING_CIRCLE).color(color));
            ui.label(RichText::new(reason).color(color)).on_hover_text(reason);
        }
    }
}

fn show_result(ui: &mut Ui, finished: &Finished) {
    let Finished { artwork, elapsed, .. } = finished;

    let count = format!("{} words", grouped(artwork.words.len()));
    ui.label(RichText::new(count).strong());
    ui.weak(format!(
        "{} × {} pixels, {:.2} s",
        artwork.image.width(),
        artwork.image.height(),
        elapsed.as_secs_f32()
    ));
}

/// Writes a number with a comma between groups of three digits.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// Draws the zoom controls, from right to left.
fn show_zoom(ui: &mut Ui, state: &ActionState, percent: f32) -> Option<Action> {
    let fit = action_button(ui, Action::ZoomToFit, state, Look::Icon);
    let zoom_in = action_button(ui, Action::ZoomIn, state, Look::Icon);

    let text = Button::new(format!("{percent:.0} %")).frame(false).min_size(vec2(56.0, 0.0));
    let actual_size = ui
        .add(text)
        .on_hover_text(Action::ZoomToActualSize.label())
        .clicked()
        .then_some(Action::ZoomToActualSize);

    let zoom_out = action_button(ui, Action::ZoomOut, state, Look::Icon);

    fit.or(zoom_in).or(actual_size).or(zoom_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_numbers_are_grouped() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(26_502), "26,502");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }
}
