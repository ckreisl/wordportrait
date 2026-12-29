//! Exports animations without a window.
#![allow(clippy::unwrap_used)]

mod support;

use std::fs;

use eframe::egui::{Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;

use support::{app_with_photo, button, wait_for};

#[test]
fn an_animation_is_exported_with_the_chosen_settings() {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    harness.key_press_modifiers(Modifiers::COMMAND, Key::E);
    harness.run_steps(3);
    button(&harness, "GIF image").click();
    harness.get_by_role_and_label(Role::ComboBox, "Shape").click();
    harness.run_steps(3);
    harness.get_by_label("Square, 1080 × 1080").click();
    harness.run_steps(3);
    button(&harness, "Choose file…").click();
    harness.run_steps(8);
    button(&harness, "Save").click();
    wait_for(&mut harness, "Saved ");

    let saved = fs::read(folder.path().join("photo_words.gif")).unwrap();
    let side = |at: usize| u16::from_le_bytes([saved[at], saved[at + 1]]);
    assert!(saved.starts_with(b"GIF89a"));
    assert_eq!((side(6), side(8)), (1080, 1080));
}

#[test]
fn cancelling_an_export_saves_nothing() {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    button(&harness, "Export animation…").click();
    harness.run_steps(3);
    button(&harness, "Cancel").click();
    harness.run_steps(3);

    assert!(harness.query_by_label("Choose file…").is_none());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_running_export_can_be_cancelled() {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    button(&harness, "Export animation…").click();
    harness.run_steps(3);
    button(&harness, "Choose file…").click();
    harness.run_steps(8);
    button(&harness, "Save").click();
    wait_for(&mut harness, "Cancel export");
    button(&harness, "Cancel export").click();
    wait_for(&mut harness, "400 × 300 pixels");

    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}
