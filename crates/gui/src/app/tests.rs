//! Opens photos that no file contains.

use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use egui_kittest::{Harness, kittest::Queryable};
use image::{DynamicImage, Rgb, RgbImage};
use wordportrait_core::ColorMode;

use super::*;

#[test]
fn a_photo_from_the_camera_is_rendered_and_not_remembered() {
    let mut harness = Harness::builder()
        .with_size([1000.0, 700.0])
        .build_eframe(|context| App::new(&context.egui_ctx, None));
    let (sender, receiver) = mpsc::sync_channel(1);
    let picture = RgbImage::from_fn(200, 150, |x, _| Rgb([x as u8 + 50; 3]));
    sender.send(Ok(Some(DynamicImage::from(picture)))).unwrap();

    harness.state_mut().dialogs.open(Dialog::Camera(Camera::fake(receiver)));
    harness.run_steps(3);
    harness.get_by_label("Take photo").click();

    let deadline = Instant::now() + Duration::from_secs(30);
    while harness.query_all_by_label_contains("400 × 300 pixels").next().is_none() {
        assert!(Instant::now() < deadline, "the photo was not rendered");
        thread::sleep(Duration::from_millis(5));
        harness.step();
    }

    assert!(harness.state().action_state().can_save);
    assert!(harness.state().recent.paths().is_empty());
    assert!(!harness.state().dialogs.is_open());
}

#[test]
fn the_mode_follows_the_photo_until_the_user_chooses_one() {
    let mut harness = Harness::builder()
        .with_size([1000.0, 700.0])
        .build_eframe(|context| App::new(&context.egui_ctx, None));
    let (red, grey) = ([200, 20, 20], [90; 3]);

    assert_eq!(mode_after_opening(&mut harness, red), ColorMode::Color);
    assert!(!harness.state().action_state().can_reset, "it is the default of this photo");
    assert_eq!(mode_after_opening(&mut harness, grey), ColorMode::Grey);
    assert_eq!(mode_after_opening(&mut harness, red), ColorMode::Color);

    harness.get_by_label("Grey").click();
    harness.step();
    assert_eq!(mode_after_opening(&mut harness, red), ColorMode::Grey, "the user chose it");

    let context = harness.ctx.clone();
    harness.state_mut().perform(&context, Action::ResetSettings);
    assert_eq!(harness.state().settings.config.color_mode, ColorMode::Color);
}

fn mode_after_opening(harness: &mut Harness<'_, App>, color: [u8; 3]) -> ColorMode {
    let photo = DynamicImage::from(RgbImage::from_pixel(40, 30, Rgb(color)));
    let context = harness.ctx.clone();
    harness.state_mut().files.open_shot(&context, photo, [0; 3]);

    let deadline = Instant::now() + Duration::from_secs(10);
    while harness.state().files.is_loading() {
        assert!(Instant::now() < deadline, "the photo was not opened");
        thread::sleep(Duration::from_millis(1));
        harness.step();
    }
    harness.state().settings.config.color_mode
}
