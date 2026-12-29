//! Shared by the tests: starts the application and finds its buttons.
#![allow(clippy::unwrap_used, dead_code, missing_docs)]

use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use eframe::egui::accesskit::{Role, Toggled};
use egui_kittest::{
    Harness, Node,
    kittest::{NodeT, Queryable},
};
use image::{GrayImage, Luma};
use tempfile::TempDir;
use wordportrait_gui::App;

/// The application with a photo that is 200 pixels wide.
pub fn app_with_photo() -> (Harness<'static, App>, TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("photo.png");
    GrayImage::from_fn(200, 150, |x, _| Luma([x as u8 + 50])).save(&path).unwrap();

    (app(Some(path)), folder)
}

pub fn app(photo: Option<PathBuf>) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1000.0, 700.0])
        .build_eframe(move |context| App::new(&context.egui_ctx, photo))
}

/// Lets the application run until a label contains `text`.
pub fn wait_for(harness: &mut Harness<'_, App>, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(30);

    while harness.query_all_by_label_contains(text).next().is_none() {
        assert!(Instant::now() < deadline, "{text:?} did not appear");
        thread::sleep(Duration::from_millis(5));
        harness.step();
    }
}

pub fn button<'a>(harness: &'a Harness<'_, App>, name: &'a str) -> Node<'a> {
    harness.get_by_role_and_label(Role::Button, name)
}

pub fn is_selected(harness: &Harness<'_, App>, name: &str) -> bool {
    button(harness, name).accesskit_node().toggled() == Some(Toggled::True)
}
