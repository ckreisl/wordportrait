//! Operates the application without a window.
#![allow(clippy::unwrap_used)]

mod support;

use std::{thread, time::Duration};

use eframe::{
    App as _,
    egui::{Key, Modifiers, accesskit::Role},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use image::{GrayImage, Luma};
use wordportrait_gui::App;

use support::{app, app_with_photo, button, is_selected, wait_for};

#[test]
fn a_photo_is_rendered_and_updated() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    // Settings take effect without pressing a button.
    harness.get_by_label("Words, one per line").focus();
    harness.step();
    harness.get_by_label("Words, one per line").type_text(" 🍕");
    wait_for(&mut harness, "no glyph");
}

#[test]
fn words_can_be_balanced() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    harness.get_by_label("Advanced").click();
    harness.run_steps(8);
    assert!(harness.query_by_label("Balance words").is_none(), "there is only one word");

    harness.get_by_label("Words, one per line").focus();
    harness.step();
    harness.get_by_label("Words, one per line").type_text("\nof");
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("50 %").is_none(), "it is off by default");

    harness.get_by_label("Balance words").click();
    wait_for(&mut harness, "50 %, reached");

    // One arrow key press changes the weight of the first word.
    harness.get_by_role_and_label(Role::SpinButton, "of").focus();
    harness.key_press(Key::ArrowUp);
    wait_for(&mut harness, "52 %, reached");
}

#[test]
fn changes_can_be_taken_back_with_the_keyboard() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    assert!(button(&harness, "Undo").accesskit_node().is_disabled());

    button(&harness, "White").click();
    // A change is recorded after the settings have been still for a second.
    harness.run_steps(8);
    assert!(is_selected(&harness, "White"));

    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run_steps(2);
    assert!(is_selected(&harness, "Black"));

    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    harness.run_steps(2);
    assert!(is_selected(&harness, "White"));
}

#[test]
fn unavailable_shortcuts_do_nothing() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    button(&harness, "White").click();
    harness.run_steps(8);
    assert!(!button(&harness, "Undo").accesskit_node().is_disabled());

    // Nothing can be repeated yet, and the similar shortcut for undo must not step in.
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    harness.run_steps(2);
    assert!(is_selected(&harness, "White"));
}

#[test]
fn without_auto_render_the_image_changes_on_request() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    assert!(button(&harness, "Render").accesskit_node().is_disabled());

    harness.get_by_role_and_label(Role::CheckBox, "Auto render").click();
    harness.step();
    harness.get_by_role_and_label(Role::Slider, "Detail").focus();
    harness.key_press(Key::ArrowRight);
    wait_for(&mut harness, "Press Render to update");
    thread::sleep(Duration::from_millis(200));
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("600 × 450 pixels").is_none());

    button(&harness, "Render").click();
    wait_for(&mut harness, "600 × 450 pixels");
    assert!(button(&harness, "Render").accesskit_node().is_disabled());
}

#[test]
fn without_auto_render_a_new_photo_waits_too() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    harness.get_by_role_and_label(Role::CheckBox, "Auto render").click();
    harness.step();

    for name in ["File", "Open recent", "photo.png"] {
        harness.get_by_label_contains(name).click();
        harness.run_steps(3);
    }
    wait_for(&mut harness, "Press Render to draw");
    assert!(button(&harness, "Save as…").accesskit_node().is_disabled());

    // Switching it on again catches up.
    harness.get_by_role_and_label(Role::CheckBox, "Auto render").click();
    wait_for(&mut harness, "400 × 300 pixels");
}

#[test]
fn a_changed_setting_can_be_reset() {
    let mut harness = app(None);
    harness.step();
    assert!(harness.query_by_label("Reset background").is_none());

    button(&harness, "White").click();
    harness.run_steps(2);
    harness.get_by_label("Reset background").click();
    harness.run_steps(2);

    assert!(is_selected(&harness, "Black"));
}

#[test]
fn the_original_can_be_compared() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    button(&harness, "Show original").click();
    harness.run_steps(2);
    assert!(is_selected(&harness, "Show original"));

    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!is_selected(&harness, "Show original"));
}

#[test]
fn the_view_can_be_zoomed() {
    let (mut harness, _folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    for (key, zoom) in [(Key::Num1, "100 %"), (Key::Plus, "125 %"), (Key::Minus, "100 %")] {
        harness.key_press_modifiers(Modifiers::COMMAND, key);
        harness.run_steps(3);
        button(&harness, zoom);
    }

    // The photo is much smaller than the window.
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Num0);
    harness.run_steps(3);
    assert!(harness.query_by_label("100 %").is_none());
}

#[test]
fn settings_are_explained_by_their_info_icon() {
    let mut harness = app(None);
    harness.step();
    // The icon itself carries the text for screen readers.
    let count = |harness: &Harness<'_, App>| {
        harness.query_all_by_label_contains("How finely the words follow").count()
    };
    assert_eq!(count(&harness), 1);

    harness.get_by_label_contains("Detail: How finely").hover();
    harness.run_steps(3);
    assert_eq!(count(&harness), 2);
}

#[test]
fn an_artwork_is_saved_next_to_the_photo() {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(8);
    button(&harness, "Save").click();
    wait_for(&mut harness, "Saved ");

    let saved = image::open(folder.path().join("photo_words.png")).unwrap();
    assert_eq!((saved.width(), saved.height()), (400, 300));
}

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

    let saved = std::fs::read(folder.path().join("photo_words.gif")).unwrap();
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
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn quitting_waits_for_a_file_that_is_being_saved() {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");

    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(8);
    button(&harness, "Save").click();
    harness.step();
    harness.state_mut().on_exit(None);

    assert!(image::open(folder.path().join("photo_words.png")).is_ok());
}

#[test]
fn buttons_have_names_instead_of_icons() {
    let mut harness = app(None);
    harness.step();

    for name in ["Grey", "Color", "Undo", "Settings panel", "Choose font, now DejaVu Sans Bold"] {
        button(&harness, name);
    }
}

#[test]
fn nothing_can_be_saved_without_an_artwork() {
    let mut harness = app(None);
    harness.step();

    assert!(harness.query_by_label("Open a photo or drop one here").is_some());
    assert!(harness.get_by_label("Save as…").accesskit_node().is_disabled());
}

#[test]
fn unreadable_photos_are_reported() {
    let mut harness = app(Some("missing.png".into()));

    wait_for(&mut harness, "could not load image missing.png");
}

#[test]
fn damaged_photos_are_reported() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("photo.jpg");
    GrayImage::from_fn(200, 150, |x, y| Luma([(x * y) as u8])).save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();

    let mut harness = app(Some(path));
    wait_for(&mut harness, "400 × 300 pixels");
    wait_for(&mut harness, "photo.jpg is incomplete");
}
