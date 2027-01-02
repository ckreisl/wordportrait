//! Runs the finished program.
#![allow(clippy::unwrap_used)]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use image::{GrayImage, Luma};
use tempfile::TempDir;

/// A temporary folder that contains a small `photo.png`.
fn folder_with_photo() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let photo = GrayImage::from_fn(200, 150, |x, _| Luma([x as u8]));
    photo.save(folder.path().join("photo.png")).unwrap();
    folder
}

fn wordportrait(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wordportrait"))
        .current_dir(folder)
        .args(args)
        .output()
        .unwrap()
}

fn assert_fails_with(output: &Output, message: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains(message), "{stderr}");
}

#[test]
fn renders_to_the_default_path() {
    let folder = folder_with_photo();
    let output = wordportrait(folder.path(), &["photo.png"]);

    assert!(output.status.success(), "{output:?}");
    let artwork = image::open(folder.path().join("photo_words.png")).unwrap().to_luma8();
    assert_eq!(artwork.dimensions(), (400, 300));
    assert!(artwork.pixels().any(|pixel| pixel[0] > 100));
}

#[test]
fn existing_files_are_kept_unless_forced() {
    let folder = folder_with_photo();
    let target = folder.path().join("out.png");
    fs::write(&target, "precious").unwrap();

    let refused = wordportrait(folder.path(), &["photo.png", "-o", "out.png"]);
    assert_fails_with(&refused, "--force");
    assert_eq!(fs::read(&target).unwrap(), b"precious");

    let forced = wordportrait(folder.path(), &["photo.png", "-o", "out.png", "--force"]);
    assert!(forced.status.success());
    assert!(image::open(&target).is_ok());
}

#[test]
fn a_failed_save_keeps_the_existing_file() {
    let folder = tempfile::tempdir().unwrap();
    GrayImage::from_pixel(9000, 20, Luma([200])).save(folder.path().join("wide.png")).unwrap();
    let target = folder.path().join("out.jpg");
    fs::write(&target, "precious").unwrap();

    // JPEG allows 65535 pixels per side.
    let args = ["wide.png", "--scale", "8", "-o", "out.jpg", "--force"];
    assert_fails_with(&wordportrait(folder.path(), &args), "65535");
    assert_eq!(fs::read(&target).unwrap(), b"precious");
}

#[test]
fn flags_override_the_config_file() {
    let folder = folder_with_photo();
    fs::write(folder.path().join("a.toml"), "text = [\"a\", \"b\"]\nscale = 3\nmode = \"color\"")
        .unwrap();

    let args = ["photo.png", "-c", "a.toml", "--scale", "2", "--parallel", "false"];
    assert!(wordportrait(folder.path(), &args).status.success());

    let artwork = image::open(folder.path().join("photo_words.png")).unwrap();
    assert_eq!(artwork.width(), 400);
    assert_eq!(artwork.color(), image::ColorType::Rgb8);
}

#[test]
fn the_mode_follows_the_photo_unless_it_is_given() {
    let folder = folder_with_photo();
    let red = image::RgbImage::from_pixel(60, 40, image::Rgb([200, 30, 30]));
    red.save(folder.path().join("red.png")).unwrap();
    let color = |photo: &str, options: &[&str]| {
        let arguments = [&[photo, "-o", "mode.png", "--force"], options].concat();
        let output = wordportrait(folder.path(), &arguments);
        assert!(output.status.success(), "{output:?}");
        image::open(folder.path().join("mode.png")).unwrap().color()
    };

    assert_eq!(color("red.png", &[]), image::ColorType::Rgb8);
    assert_eq!(color("red.png", &["--mode", "grey"]), image::ColorType::L8);
    assert_eq!(color("photo.png", &[]), image::ColorType::L8);
}

#[test]
fn misspelled_settings_are_rejected() {
    let folder = folder_with_photo();
    fs::write(folder.path().join("a.toml"), "shrnk = 0.1").unwrap();

    let output = wordportrait(folder.path(), &["photo.png", "-c", "a.toml"]);
    assert_fails_with(&output, "shrnk");
}

#[test]
fn problems_are_explained() {
    let folder = folder_with_photo();
    let run = |args: &[&str]| wordportrait(folder.path(), args);

    assert_fails_with(&run(&["missing.png"]), "missing.png");
    assert_fails_with(&run(&["photo.png", "-o", "out.mov"]), "must end in");
    assert_fails_with(&run(&["photo.png", "-o", "no/a.mp4"]), "folder no does not exist");
    assert_fails_with(&run(&["photo.png", "--scale", "0"]), "scale");
    assert_fails_with(&run(&["photo.png", "--text", "漢"]), "no glyph");
    assert_fails_with(&run(&["photo.png", "--font", "photo.png"]), "font");
}

#[test]
fn vector_graphics_are_chosen_by_extension() {
    let folder = folder_with_photo();
    let output = wordportrait(folder.path(), &["photo.png", "-o", "out.svg"]);

    assert!(output.status.success(), "{output:?}");
    let svg = fs::read_to_string(folder.path().join("out.svg")).unwrap();
    assert!(svg.starts_with("<svg") && svg.contains("<use"));
}

#[test]
fn one_render_can_be_saved_in_several_formats() {
    let folder = folder_with_photo();
    let args = ["photo.png", "-o", "a.png", "-o", "a.gif", "--duration", "0.5", "--boomerang"];
    let output = wordportrait(folder.path(), &args);

    assert!(output.status.success(), "{output:?}");
    assert!(image::open(folder.path().join("a.png")).is_ok());
    assert!(fs::read(folder.path().join("a.gif")).unwrap().starts_with(b"GIF89a"));
}

#[test]
fn animation_options_need_an_animation() {
    let folder = folder_with_photo();
    let run = |args: &[&str]| wordportrait(folder.path(), args);

    assert_fails_with(&run(&["photo.png", "--hold", "1"]), "-o portrait.gif");
    assert_fails_with(&run(&["photo.png", "-o", "a.gif", "--duration", "0"]), "duration");
}

#[test]
fn snapshots_show_every_pass() {
    let folder = folder_with_photo();
    let output = wordportrait(folder.path(), &["photo.png", "--snapshots", "passes"]);

    assert!(output.status.success());
    let count = fs::read_dir(folder.path().join("passes")).unwrap().count();
    assert!(count > 5);
}

#[test]
fn snapshots_of_a_longer_run_are_removed() {
    let folder = folder_with_photo();
    let passes = folder.path().join("passes");
    let count = || fs::read_dir(&passes).unwrap().count();
    let args = ["photo.png", "--snapshots", "passes", "--force"];
    assert!(wordportrait(folder.path(), &args).status.success());
    fs::write(passes.join("notes.txt"), "mine").unwrap();
    assert!(count() > 6);

    let short = [&args[..], &["--min-size", "40"]].concat();
    assert!(wordportrait(folder.path(), &short).status.success());

    assert_eq!(count(), 2, "one pass and the file of the user");
}

#[test]
fn balanced_words_are_reported() {
    let folder = folder_with_photo();
    let words = ["photo.png", "--text", "light", "--text", "of", "--force"];
    let run = |more: &[&str]| wordportrait(folder.path(), &[&words, more].concat());
    let text = |output: Output| String::from_utf8(output.stdout).unwrap();

    let balanced = text(run(&["--weights", "70,30"]));
    assert!(balanced.contains("light: ") && balanced.contains("target 70 %"), "{balanced}");
    assert!(balanced.contains("target 30 %"), "{balanced}");

    assert!(!text(run(&[])).contains("target"));
    assert_eq!(text(run(&["--weights", "70,30", "--quiet"])), "");
}

#[test]
fn weights_must_match_the_words() {
    let folder = folder_with_photo();
    let run = |weights: &str| {
        let args = ["photo.png", "--text", "a", "--text", "b", "--weights", weights];
        wordportrait(folder.path(), &args)
    };

    assert_fails_with(&run("1"), "weights");
    assert_fails_with(&run("1,0"), "above 0");
    assert_fails_with(&run("1,much"), "much");
}

#[test]
fn damaged_photos_are_reported() {
    let folder = folder_with_photo();
    let run = |args: &[&str]| wordportrait(folder.path(), args);
    let warning = |output: &Output| String::from_utf8_lossy(&output.stderr).contains("warning");
    let cut = |name: &str| {
        let bytes = fs::read(folder.path().join(name)).unwrap();
        fs::write(folder.path().join(name), &bytes[..bytes.len() * 2 / 3]).unwrap();
    };

    assert!(run(&["photo.png", "-o", "photo.jpg"]).status.success());
    let complete = run(&["photo.jpg", "-o", "a.png"]);
    assert!(complete.status.success() && !warning(&complete), "{complete:?}");

    // What is left of a JPEG is still drawn.
    cut("photo.jpg");
    let damaged = run(&["photo.jpg", "-o", "b.png"]);
    assert!(damaged.status.success() && warning(&damaged), "{damaged:?}");
    assert!(folder.path().join("b.png").exists());

    cut("photo.png");
    assert_fails_with(&run(&["photo.png", "-o", "c.png"]), "could not load image photo.png");
}

#[test]
fn the_output_can_go_in_a_new_snapshot_folder() {
    let folder = folder_with_photo();
    let args = ["photo.png", "--snapshots", "passes", "-o", "passes/final.png"];
    let result = wordportrait(folder.path(), &args);

    assert!(result.status.success(), "{result:?}");
    assert!(image::open(folder.path().join("passes/final.png")).is_ok());
}

#[test]
fn a_snapshot_cannot_be_overwritten_by_the_final_image_without_force() {
    let folder = folder_with_photo();
    fs::create_dir(folder.path().join("passes")).unwrap();
    let args = ["photo.png", "--snapshots", "passes", "-o", "passes/pass_001.png"];
    assert_fails_with(&wordportrait(folder.path(), &args), "--force");
}
