//! The form that takes a photo with a camera.

use std::sync::mpsc::{Receiver, TryRecvError};

use anyhow::{Error, anyhow};
use cameras::Device;
use eframe::egui::{
    Align, Button, ColorImage, ComboBox, Context, Image, Layout, Rect, Spinner, TextureHandle,
    TextureOptions, Ui, pos2, vec2,
};
use image::DynamicImage;

use crate::{
    dialog::{Decision, MARGIN},
    task::{Task, take_finished},
    webcam,
};

/// Height of the buttons and the space above them.
const BUTTON_ROW: f32 = 40.0;

/// The cameras and what the chosen one sees. Dropping it switches the camera off.
pub struct Camera {
    search: Option<Task<Vec<Device>>>,
    devices: Vec<Device>,
    chosen: usize,
    pictures: Option<Receiver<webcam::Received>>,
    shown: Option<(DynamicImage, TextureHandle)>,
    error: Option<String>,
}

impl Camera {
    /// Starts looking for cameras, and uses the first one.
    pub fn new(context: &Context) -> Self {
        Self {
            search: Some(Task::spawn(context, webcam::find)),
            devices: Vec::new(),
            chosen: 0,
            pictures: None,
            shown: None,
            error: None,
        }
    }

    /// A camera that shows what the test sends.
    #[cfg(test)]
    pub fn fake(pictures: Receiver<webcam::Received>) -> Self {
        Self {
            search: None,
            devices: Vec::new(),
            chosen: 0,
            pictures: Some(pictures),
            shown: None,
            error: None,
        }
    }

    /// Draws the content of the dialog. Returns nothing until the user has decided.
    pub fn show(&mut self, ui: &mut Ui) -> Option<Decision> {
        self.update(ui.ctx());

        ui.heading("Take a photo");
        ui.add_space(8.0);
        self.show_devices(ui);
        ui.add_space(8.0);
        self.show_picture(ui);
        ui.add_space(12.0);
        self.show_buttons(ui)
    }

    fn update(&mut self, context: &Context) {
        match take_finished(&mut self.search) {
            Some(Ok(devices)) if devices.is_empty() => {
                self.error = Some("No camera found. Connect one and open this again.".to_owned());
            }
            Some(Ok(devices)) => {
                self.devices = devices;
                self.start(context, 0);
            }
            Some(Err(error)) => self.error = Some(webcam::explain(&error)),
            None => {}
        }

        let Some(pictures) = &self.pictures else { return };
        match pictures.try_recv() {
            Ok(Ok(Some(picture))) => self.set_picture(context, picture),
            Ok(Err(error)) => self.fail(&error),
            Ok(Ok(None)) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.fail(&anyhow!("it stopped unexpectedly")),
        }
    }

    /// Switches to the camera at this position of the list.
    fn start(&mut self, context: &Context, index: usize) {
        self.chosen = index;
        self.shown = None;
        self.error = None;
        self.pictures = Some(webcam::start(context, self.devices[index].clone()));
    }

    fn set_picture(&mut self, context: &Context, picture: DynamicImage) {
        let size = [picture.width() as usize, picture.height() as usize];
        let pixels = ColorImage::from_rgb(size, picture.as_bytes());

        let texture = match self.shown.take() {
            Some((_, mut texture)) => {
                texture.set(pixels, TextureOptions::LINEAR);
                texture
            }
            None => context.load_texture("camera", pixels, TextureOptions::LINEAR),
        };
        self.shown = Some((picture, texture));
    }

    fn fail(&mut self, error: &Error) {
        self.pictures = None;
        self.shown = None;
        self.error = Some(webcam::explain(error));
    }

    fn show_devices(&mut self, ui: &mut Ui) {
        let name = self.devices.get(self.chosen).map_or("", |device| &device.name);
        let list = ComboBox::from_label("Camera").selected_text(name).width(300.0);
        let mut clicked = None;

        list.show_ui(ui, |ui| {
            for (index, device) in self.devices.iter().enumerate() {
                if ui.selectable_label(index == self.chosen, &device.name).clicked() {
                    clicked = Some(index);
                }
            }
        });
        // Choosing the same camera again is for trying again.
        if let Some(index) = clicked.filter(|&index| index != self.chosen || self.error.is_some()) {
            self.start(ui.ctx(), index);
        }
    }

    fn show_picture(&self, ui: &mut Ui) {
        // Small windows must still show the buttons below.
        let other_rows = ui.min_size().y + BUTTON_ROW + 2.0 * MARGIN + 16.0;
        let free = ui.ctx().content_rect().height() - other_rows;
        let width = ui.available_width();
        let size = vec2(width, (width * 9.0 / 16.0).min(free).max(0.0));

        ui.allocate_ui_with_layout(
            size,
            Layout::centered_and_justified(ui.layout().main_dir()),
            |ui| {
                ui.set_min_size(size);
                if let Some(error) = &self.error {
                    ui.label(error);
                } else if let Some((_, texture)) = &self.shown {
                    // People expect to see themselves as in a mirror. The photo is not mirrored.
                    let mirrored = Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0));
                    ui.add(
                        Image::new(texture).max_size(size).uv(mirrored).alt_text("Camera preview"),
                    );
                } else {
                    ui.add(Spinner::new().size(40.0));
                }
            },
        );
    }

    fn show_buttons(&mut self, ui: &mut Ui) -> Option<Decision> {
        // This side is filled from right to left.
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let take = ui.add_enabled(self.shown.is_some(), Button::new("Take photo")).clicked();
            let cancel = ui.button("Cancel").clicked().then_some(Decision::Close);
            let shot = self.shown.take_if(|_| take).map(|(picture, _)| Decision::Photo(picture));

            shot.or(cancel)
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, SyncSender};

    use egui_kittest::{Harness, kittest::Queryable};
    use image::{Rgb, RgbImage};

    use super::*;
    use crate::dialog::{Dialog, Dialogs};

    type Form = Harness<'static, (Camera, Option<Decision>)>;

    /// The form with a camera that sends what the test does.
    fn form() -> (Form, SyncSender<webcam::Received>) {
        let (sender, receiver) = mpsc::sync_channel(1);
        let camera = Camera::fake(receiver);
        let show = |ui: &mut Ui, (camera, decision): &mut (Camera, Option<Decision>)| {
            if let Some(new) = camera.show(ui) {
                *decision = Some(new);
            }
        };

        (Harness::new_ui_state(show, (camera, None)), sender)
    }

    #[test]
    fn the_photo_is_what_the_camera_sent() {
        let (mut harness, sender) = form();
        harness.step();
        harness.get_by_label("Take photo").click();
        harness.step();
        assert!(harness.state().1.is_none(), "there is no picture yet");

        let picture = RgbImage::from_fn(4, 2, |x, y| Rgb([x as u8, y as u8, 7]));
        sender.send(Ok(Some(picture.clone().into()))).unwrap();
        harness.step();
        harness.get_by_label("Take photo").click();
        harness.step();

        assert!(harness.state().1 == Some(Decision::Photo(picture.into())));
    }

    #[test]
    fn a_failing_camera_is_reported() {
        let (mut harness, sender) = form();
        sender.send(Err(cameras::Error::PermissionDenied.into())).unwrap();
        harness.step();
        harness.step();
        assert!(harness.query_by_label_contains("was denied").is_some());

        let (mut harness, sender) = form();
        drop(sender);
        harness.step();
        harness.step();
        assert!(harness.query_by_label_contains("stopped unexpectedly").is_some());
    }

    #[test]
    fn a_computer_without_cameras_is_fine() {
        let (mut harness, _sender) = form();
        let search = Task::spawn(&harness.ctx, || Ok(Vec::new()));
        let camera = &mut harness.state_mut().0;
        camera.pictures = None;
        camera.search = Some(search);

        while harness.state().0.search.is_some() {
            harness.step();
        }
        harness.step();
        assert!(harness.query_by_label_contains("No camera found").is_some());
        harness.get_by_label("Cancel").click();
        harness.step();
        assert!(harness.state().1 == Some(Decision::Close));
    }

    #[test]
    fn the_buttons_fit_into_the_smallest_window() {
        for percent in [80, 90, 100, 110, 125, 150] {
            let size = vec2(760.0, 480.0) * 100.0 / percent as f32;
            let (sender, receiver) = mpsc::sync_channel(1);
            sender.send(Ok(Some(DynamicImage::new_rgb8(1280, 720)))).unwrap();
            let mut dialogs = Dialogs::default();
            dialogs.open(Dialog::Camera(Camera::fake(receiver)));
            let mut harness = Harness::builder().with_size(size).build_ui(move |ui| {
                dialogs.show(ui.ctx());
            });
            harness.run_steps(4);

            let window = Rect::from_min_size(pos2(0.0, 0.0), size);
            for name in ["Take photo", "Cancel", "Camera preview"] {
                let place = harness.get_by_label(name).rect();
                assert!(window.contains_rect(place), "{name} at {percent} %: {place:?}");
            }
        }
    }
}
