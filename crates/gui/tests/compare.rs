//! Compares photo and artwork with the movable line.
#![allow(clippy::unwrap_used)]

mod support;

use eframe::egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, TouchPhase, accesskit::Role,
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use wordportrait_gui::App;

use support::{app, app_with_photo, button, is_selected, wait_for};

const LINE: &str = "Comparison line";

fn comparing_app() -> (Harness<'static, App>, tempfile::TempDir) {
    let (mut harness, folder) = app_with_photo();
    wait_for(&mut harness, "400 × 300 pixels");
    button(&harness, "Compare").click();
    harness.run_steps(3);

    (harness, folder)
}

fn line(harness: &Harness<'_, App>) -> Pos2 {
    harness.get_by_role_and_label(Role::Slider, LINE).rect().center()
}

/// Position of the line within the visible image, from 0 to 1.
fn share(harness: &Harness<'_, App>) -> f64 {
    harness.get_by_role_and_label(Role::Slider, LINE).accesskit_node().numeric_value().unwrap()
}

fn drag(harness: &mut Harness<'_, App>, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.drag_at(from);
    harness.step();
    harness.hover_at(to);
    harness.step();
    harness.drop_at(to);
    harness.run_steps(3);
}

fn double_click(harness: &mut Harness<'_, App>, position: Pos2) {
    // The harness lets a quarter of a second pass per event.
    harness.ctx.options_mut(|options| options.input_options.max_double_click_delay = 2.0);

    harness.hover_at(position);
    for _ in 0..2 {
        harness.drag_at(position);
        harness.drop_at(position);
    }
    harness.run_steps(3);
}

#[test]
fn comparing_needs_an_artwork() {
    let mut harness = app(None);
    harness.step();

    assert!(button(&harness, "Compare").accesskit_node().is_disabled());
}

#[test]
fn one_view_replaces_the_other() {
    let (mut harness, _folder) = comparing_app();
    assert!(is_selected(&harness, "Compare"));

    button(&harness, "Show original").click();
    harness.run_steps(2);
    assert!(is_selected(&harness, "Show original"));
    assert!(!is_selected(&harness, "Compare"));

    harness.key_press_modifiers(Modifiers::COMMAND, Key::D);
    harness.run_steps(2);
    assert!(is_selected(&harness, "Compare"));
    assert!(!is_selected(&harness, "Show original"));

    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!is_selected(&harness, "Compare"));
    assert!(harness.query_by_label(LINE).is_none());
}

#[test]
fn the_line_follows_the_pointer_and_stays_on_the_image() {
    let (mut harness, _folder) = comparing_app();
    let start = line(&harness);
    assert!((share(&harness) - 0.5).abs() < 0.01);

    drag(&mut harness, start, start + vec2(-100.0, 30.0));
    let moved = line(&harness);
    assert!((moved.x - (start.x - 100.0)).abs() < 1.0, "{start} became {moved}");
    // The image would have taken the line along.
    assert!((moved.y - start.y).abs() < 1.0, "{start} became {moved}");

    drag(&mut harness, moved, moved + vec2(-2000.0, 0.0));
    assert!(share(&harness) < 0.001);

    let edge = line(&harness);
    double_click(&mut harness, edge);
    assert!((share(&harness) - 0.5).abs() < 0.01);
}

#[test]
fn the_line_keeps_its_place_in_the_window() {
    let (mut harness, _folder) = comparing_app();
    let start = line(&harness);
    drag(&mut harness, start, start + vec2(-60.0, 0.0));
    let (before, share_before) = (line(&harness), share(&harness));

    // Moves the image instead of the line.
    let beside = before + vec2(80.0, 0.0);
    drag(&mut harness, beside, beside + vec2(40.0, 0.0));
    assert!((line(&harness).x - before.x).abs() < 1.0);
    assert!((share(&harness) - share_before).abs() > 0.01);

    for _ in 0..2 {
        button(&harness, "Compare").click();
        harness.run_steps(2);
    }
    assert!((line(&harness).x - before.x).abs() < 1.0, "it returns to the same place");
}

#[test]
fn arrow_keys_move_the_focused_line() {
    let (mut harness, _folder) = comparing_app();
    let start = line(&harness);

    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert!((line(&harness).x - start.x).abs() < 0.5, "it has no focus yet");

    harness.get_by_role_and_label(Role::Slider, LINE).focus();
    harness.run_steps(2);
    for _ in 0..2 {
        harness.key_press(Key::ArrowRight);
        harness.run_steps(2);
    }
    assert!(line(&harness).x > start.x + 15.0);
}

#[test]
fn scrolling_above_the_line_zooms() {
    let (mut harness, _folder) = comparing_app();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
    harness.run_steps(3);
    button(&harness, "100 %");

    harness.hover_at(line(&harness));
    harness.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, 50.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(8);
    assert!(harness.query_by_label("100 %").is_none());
}
