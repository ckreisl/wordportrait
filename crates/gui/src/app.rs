//! The application: owns all state and connects the parts of the window.

use std::path::PathBuf;

use eframe::{
    Frame, Storage,
    egui::{CentralPanel, Context, Key, Panel, Ui, ViewportCommand},
    glow::Context as Context3d,
};

use wordportrait_files::OutputFormat;

use crate::{
    action::{Action, ActionState},
    canvas::Shown,
    dialog::{Decision, Dialog, Dialogs},
    files::{FileEvent, Files, Photo, STILL_SAVING},
    history::History,
    menu,
    notice::Notice,
    panel,
    picker::file_name,
    recent::RecentPhotos,
    renderer::Renderer,
    settings::Settings,
    status::Status,
    theme, toolbar, welcome,
};

/// The desktop application.
pub struct App {
    settings: Settings,
    history: History,
    renderer: Renderer,

    files: Files,
    photo: Option<Photo>,
    recent: RecentPhotos,

    is_panel_open: bool,
    dialogs: Dialogs,
    notice: Option<Notice>,
}

impl App {
    /// Creates the application and starts loading `photo`, if there is one.
    pub fn new(context: &Context, photo: Option<PathBuf>) -> Self {
        theme::apply(context);

        let notify = {
            let context = context.clone();
            move || context.request_repaint()
        };

        let mut app = Self {
            settings: Settings::default(),
            history: History::default(),
            renderer: Renderer::new(notify),
            files: Files::default(),
            photo: None,
            recent: RecentPhotos::default(),
            is_panel_open: true,
            dialogs: Dialogs::default(),
            notice: None,
        };

        if let Some(path) = photo {
            app.open_photo(context, path);
        }
        app
    }

    /// Restores what was remembered when the application was last closed.
    pub fn with_storage(mut self, storage: Option<&dyn Storage>) -> Self {
        self.recent = RecentPhotos::restore(storage);
        self.renderer.restore(storage);
        self
    }

    fn action_state(&self) -> ActionState {
        ActionState {
            can_save: self.renderer.finished().is_some() && !self.files.is_saving(),
            can_undo: self.history.can_undo(&self.settings),
            can_redo: self.history.can_redo(&self.settings),
            can_reset: self.settings != Settings::default(),
            can_render: self.can_render(),
            renders_automatically: self.renderer.is_automatic,
            has_photo: self.photo.is_some(),
            has_artwork: self.photo.as_ref().is_some_and(|photo| photo.canvas.has_artwork()),
            shown: self.photo.as_ref().map(|photo| photo.canvas.shown).unwrap_or_default(),
            is_panel_open: self.is_panel_open,
        }
    }

    fn perform(&mut self, context: &Context, action: Action) {
        match action {
            Action::OpenPhoto => self.files.ask_photo(),
            Action::OpenRecent(index) => {
                if let Some(path) = self.recent.paths().get(index).cloned() {
                    self.open_photo(context, path);
                }
            }
            Action::ClearRecent => self.recent.clear(),
            Action::SaveArtwork => self.ask_target(OutputFormat::Png),
            Action::ExportAnimation => self.dialogs.open(Dialog::Export),
            Action::CancelExport => self.files.cancel_export(),
            Action::Quit => context.send_viewport_cmd(ViewportCommand::Close),
            Action::Undo => self.history.undo(&mut self.settings),
            Action::Redo => self.history.redo(&mut self.settings),
            Action::Render => self.render(),
            Action::ToggleAutoRender => {
                self.renderer.is_automatic = !self.renderer.is_automatic;
            }
            Action::OpenFont => self.files.ask_font(),
            Action::ResetSettings => self.settings = Settings::default(),
            Action::TogglePanel => self.is_panel_open = !self.is_panel_open,
            Action::ShowShortcuts => self.dialogs.open(Dialog::Shortcuts),
            Action::ShowAbout => self.dialogs.open(Dialog::About),
            Action::ToggleCompare
            | Action::ToggleOriginal
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomToFit
            | Action::ZoomToActualSize => {
                if let Some(photo) = &mut self.photo {
                    photo.canvas.perform(context, action);
                }
            }
        }
    }

    fn open_photo(&mut self, context: &Context, path: PathBuf) {
        // It returns to the list once it is known to be readable.
        self.recent.forget(&path);
        self.files.open_photo(context, path, self.settings.config.background);
    }

    fn ask_target(&mut self, format: OutputFormat) {
        if let (Some(finished), Some(photo)) = (self.renderer.finished(), &self.photo) {
            self.files.ask_target(finished, &photo.path, format, &self.dialogs.export.config);
        }
    }

    fn render(&mut self) {
        if let Some(photo) = &self.photo {
            self.renderer.start(&photo.image, &self.settings);
        }
    }

    fn collect_files(&mut self, context: &Context) {
        for event in self.files.update(context, self.settings.config.background) {
            match event {
                FileEvent::Photo(photo) => self.show_photo(context, photo),
                FileEvent::Font(font) => self.settings.font = font,
                FileEvent::Saved(path) => {
                    self.notice = Some(Notice::success(format!("Saved {}", path.display())));
                }
                FileEvent::Failed(error) => self.notice = Some(Notice::error(&error)),
            }
        }
    }

    fn collect_preview(&mut self, context: &Context) {
        if let (Some(preview), Some(photo)) = (self.renderer.update(), &mut self.photo) {
            photo.canvas.set_artwork(context, preview);
        }
    }

    fn show_photo(&mut self, context: &Context, mut photo: Photo) {
        let title = format!("{} – Word Portrait", file_name(&photo.path));
        context.send_viewport_cmd(ViewportCommand::Title(title));

        self.recent.add(&photo.path);
        self.notice = photo.warning.take().map(Notice::warning);
        self.photo = Some(photo);
        self.renderer.reset();
    }

    fn handle_shortcuts(&mut self, context: &Context) {
        if self.dialogs.is_open() || self.files.is_asking() {
            return;
        }

        if let Some(action) = Action::pressed(context, &self.action_state()) {
            self.perform(context, action);
        }
        if let Some(photo) = &mut self.photo
            && context.input(|input| input.key_pressed(Key::Escape))
        {
            photo.canvas.shown = Shown::Artwork;
        }
    }

    /// Whether the image does not show the current settings yet.
    fn can_render(&self) -> bool {
        self.photo.is_some() && self.renderer.is_outdated(&self.settings)
    }

    /// Records changes of the settings and renders with them if wanted.
    fn follow_settings(&mut self, context: &Context) {
        self.history.record(context, &self.settings);
        if self.renderer.is_automatic && self.can_render() {
            self.render();
        }
    }

    fn show_bars(&mut self, ui: &mut Ui, state: &ActionState) -> Option<Action> {
        let frame = theme::bar_frame(ui.style());
        let status = Status {
            render: self.renderer.state(),
            file_work: self.files.work(),
            can_cancel: self.files.is_exporting(),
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
            Some(photo) => photo.canvas.show(ui),
            None if self.files.is_loading() => welcome::show_loading(ui),
            None => action = welcome::show(ui, state, self.recent.paths()),
        }

        welcome::show_drop_hint(ui.ctx(), area);
        Notice::show(&mut self.notice, ui.ctx(), area);
        action
    }
}

impl eframe::App for App {
    fn logic(&mut self, context: &Context, _: &mut Frame) {
        if context.input(|input| input.viewport().close_requested())
            && !self.files.confirm_closing()
        {
            context.send_viewport_cmd(ViewportCommand::CancelClose);
            self.notice = Some(Notice::warning(STILL_SAVING.to_owned()));
        }
        self.handle_shortcuts(context);
        self.collect_files(context);
        self.collect_preview(context);
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut Frame) {
        let state = self.action_state();

        let bars = self.show_bars(ui, &state);
        let panel = self.show_panel(ui, &state);
        let image = CentralPanel::default()
            .frame(theme::canvas_frame(ui.visuals()))
            .show(ui, |ui| self.show_image(ui, &state))
            .inner;
        if self.dialogs.show(ui.ctx()) == Some(Decision::Export) {
            self.ask_target(self.dialogs.export.format);
        }

        if let Some(action) = bars.or(panel).or(image) {
            self.perform(ui.ctx(), action);
        }
        self.follow_settings(ui.ctx());
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        self.recent.store(storage);
        self.renderer.store(storage);
    }

    /// Ending the program would cut off a file that is being written.
    fn on_exit(&mut self, _: Option<&Context3d>) {
        self.files.finish_saving();
    }
}
