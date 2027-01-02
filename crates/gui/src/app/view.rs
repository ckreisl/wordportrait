//! Arranges the parts of the window.

use eframe::egui::{CentralPanel, Color32, Panel, Ui};

use super::App;
use crate::{
    action::{Action, ActionState},
    menu,
    notice::Notice,
    panel,
    status::Status,
    theme, toolbar, welcome,
};

impl App {
    /// Draws everything except dialogs and returns the chosen action.
    pub(super) fn show_window(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let bars = self.show_bars(ui, state);
        let panel = self.show_panel(ui, state);
        let image = CentralPanel::default()
            .frame(theme::canvas_frame(ui.visuals()))
            .show(ui, |ui| self.show_image(ui, state))
            .inner;

        bars.or(panel).or(image)
    }

    fn show_bars(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let frame = theme::bar_frame(ui.style());
        let status = Status {
            render: self.renderer.state(),
            file_work: self.files.work(),
            zoom_percent: self.photo.as_ref().map(|photo| photo.canvas.zoom_percent(ui.ctx())),
        };

        let menu = Panel::top("menu")
            .frame(frame)
            .show_separator_line(false)
            .show(ui, |ui| menu::show(ui, state, self.recent.paths()));
        let toolbar = Panel::top("toolbar").frame(frame).show(ui, |ui| toolbar::show(ui, state));
        let status = Panel::bottom("status").frame(frame).show(ui, |ui| status.show(ui, state));

        menu.inner.or(toolbar.inner).or(status.inner)
    }

    fn show_panel(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let size = self.photo.as_ref().map(|photo| photo.canvas.photo_size());
        let settings = &mut self.settings;
        let finished = self.renderer.finished().map(AsRef::as_ref);

        Panel::left("settings")
            .frame(theme::panel_frame(ui.style()))
            .default_size(360.0)
            .size_range(320.0..=520.0)
            .show_collapsible(ui, &mut self.is_panel_open, |ui| {
                panel::show(ui, settings, state, size, finished)
            })
            .and_then(|response| response.inner)
    }

    fn show_image(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let area = ui.available_rect_before_wrap();
        let mut action = None;

        match &mut self.photo {
            Some(photo) => {
                let [r, g, b] = self.settings.config.background;
                photo.canvas.show(ui, Color32::from_rgb(r, g, b));
            }
            None if self.files.is_loading() => welcome::show_loading(ui),
            None => action = welcome::show(ui, &mut self.example, state, self.recent.paths()),
        }

        welcome::show_drop_hint(ui.ctx(), area);
        Notice::show(&mut self.notice, ui.ctx(), area);
        action
    }
}
