//! Loads photos of every supported type.
#![allow(clippy::unwrap_used)]

use std::{fs, path::PathBuf};

use image::RgbImage;
use tempfile::TempDir;
use wordportrait_files::{PHOTO_EXTENSIONS, load_image};

/// A folder with the same photo in every supported type.
fn photos() -> (TempDir, RgbImage, Vec<PathBuf>) {
    let folder = tempfile::tempdir().unwrap();
    let photo =
        RgbImage::from_fn(90, 70, |x, y| image::Rgb([2 * x as u8, 3 * y as u8, (x + y) as u8]));
    let paths =
        PHOTO_EXTENSIONS.map(|extension| folder.path().join("photo").with_extension(extension));

    for path in &paths {
        photo.save(path).unwrap();
    }
    (folder, photo, paths.to_vec())
}

#[test]
fn every_supported_type_is_loaded() {
    let (_folder, photo, paths) = photos();

    for path in paths {
        let loaded = load_image(&path).unwrap();
        let pixels = loaded.image.to_rgb8();

        assert_eq!(loaded.warning, None, "{path:?}");
        assert_eq!(pixels.dimensions(), photo.dimensions(), "{path:?}");
        // JPEG changes colours slightly.
        let largest = pixels.iter().zip(photo.iter()).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        assert!(largest < 20, "{path:?} is off by {largest}");
    }
}

#[test]
fn no_type_hides_that_the_file_was_cut_off() {
    let (_folder, _, paths) = photos();

    for path in paths {
        let file = fs::read(&path).unwrap();

        for percent in [10, 50, 90] {
            fs::write(&path, &file[..file.len() * percent / 100]).unwrap();
            let is_noticed = load_image(&path).map_or(true, |loaded| loaded.warning.is_some());
            assert!(is_noticed, "{path:?} cut to {percent} %");
        }
    }
}
