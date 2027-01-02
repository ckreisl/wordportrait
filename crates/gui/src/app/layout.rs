//! Draws the parts of the window in their places.

use eframe::egui::{Panel, Ui};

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
    pub(super) fn show_bars(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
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

    pub(super) fn show_panel(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let photo = self.photo.as_ref();
        let settings = &mut self.settings;
        let finished = self.renderer.finished().map(AsRef::as_ref);

        Panel::left("settings")
            .default_size(360.0)
            .size_range(320.0..=520.0)
            .show_collapsible(ui, &mut self.is_panel_open, |ui| {
                panel::show(ui, settings, state, photo, finished)
            })
            .and_then(|response| response.inner)
    }

    pub(super) fn show_image(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let area = ui.available_rect_before_wrap();
        let mut action = None;

        match &mut self.photo {
            Some(photo) => photo.canvas.show(ui),
            None if self.files.is_loading() => welcome::show_loading(ui),
            None => action = welcome::show(ui, state, self.recent.paths()),
        }

        welcome::show_drop_hint(ui.ctx(), area);
        Notice::show(&mut self.notice, ui.ctx(), area);
        action
    }
}
