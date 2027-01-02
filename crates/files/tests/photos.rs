//! Loads photos of every supported type.
#![allow(clippy::unwrap_used)]

use std::{
    fs::{self, File},
    path::PathBuf,
};

use image::{ImageEncoder, RgbImage, codecs::png::PngEncoder};
use tempfile::TempDir;
use wordportrait_core::Error;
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
        let loaded = load_image(&path, 25.0).unwrap();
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
            let is_noticed =
                load_image(&path, 25.0).map_or(true, |loaded| loaded.warning.is_some());
            assert!(is_noticed, "{path:?} cut to {percent} %");
        }
    }
}

#[test]
fn photos_are_turned_as_the_camera_recorded() {
    // TIFF header, then a list with one entry: orientation (0x0112), a short, is 6 (turn right).
    let exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let photo = RgbImage::from_fn(2, 1, |x, _| image::Rgb([x as u8 * 200; 3]));
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("photo.png");
    let mut encoder = PngEncoder::new(File::create(&path).unwrap());
    encoder.set_exif_metadata(exif.to_vec()).unwrap();
    photo.write_with_encoder(encoder).unwrap();

    let loaded = load_image(&path, 25.0).unwrap().image.to_luma8();

    assert_eq!(loaded.dimensions(), (1, 2));
    assert_eq!(loaded.into_raw(), [0, 200], "the left side is now at the top");
}

#[test]
fn oversized_photos_are_refused_before_reading_their_pixels() {
    let (_folder, _, paths) = photos();
    let file = fs::read(&paths[0]).unwrap();
    // Reading the pixels would report the missing end instead.
    fs::write(&paths[0], &file[..file.len() / 2]).unwrap();

    let error = load_image(&paths[0], 0.001).unwrap_err();

    assert!(matches!(error.downcast_ref(), Some(Error::ImageTooLarge { .. })), "{error:#}");
}
