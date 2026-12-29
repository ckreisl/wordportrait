//! Saves animations and reads them again.
#![allow(clippy::unwrap_used)]

use std::{fs::File, io::BufReader};

use image::{AnimationDecoder, Rgb, RgbImage, codecs::gif::GifDecoder};
use wordportrait_core::{AnimationConfig, ColorMode, Font, RenderConfig, render};
use wordportrait_files::save_artwork;

/// Saves a GIF of an orange photo and returns its frames with their delays in milliseconds.
fn saved_frames(color_mode: ColorMode, background: [u8; 3]) -> Vec<(RgbImage, u32)> {
    let photo = RgbImage::from_pixel(200, 100, Rgb([250, 120, 10])).into();
    let config = RenderConfig { color_mode, background, ..Default::default() };
    let animation = AnimationConfig { duration: 1.0, hold: 3.0, ..Default::default() };
    let font = Font::default();

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.gif");
    let artwork = render(&photo, &config, &font, &mut ()).unwrap();
    save_artwork(&path, &artwork, &config, &font, &animation).unwrap();

    let decoder = GifDecoder::new(BufReader::new(File::open(&path).unwrap())).unwrap();
    let frames = decoder.into_frames().collect_frames().unwrap();
    let read = |frame: image::Frame| {
        let delay = frame.delay().numer_denom_ms().0;
        (image::DynamicImage::from(frame.into_buffer()).to_rgb8(), delay)
    };
    frames.into_iter().map(read).collect()
}

#[test]
fn gifs_last_as_long_as_requested() {
    let frames = saved_frames(ColorMode::Grey, [0; 3]);

    assert_eq!(frames.iter().map(|(_, delay)| delay).sum::<u32>(), 4000);
    assert!(frames.last().unwrap().1 >= 3000);
    assert_eq!(frames[0].0.dimensions(), (800, 400));
}

#[test]
fn gifs_keep_the_colors() {
    let background = [20, 40, 60];
    let frames = saved_frames(ColorMode::Color, background);
    let last = &frames.last().unwrap().0;

    let is_orange = |pixel: &&Rgb<u8>| {
        pixel.0.iter().zip([250, 120, 10]).all(|(&value, expected)| value.abs_diff(expected) < 8)
    };
    assert!(last.pixels().filter(is_orange).count() > 1000);
    assert!(last.pixels().filter(|pixel| pixel.0 == background).count() > 1000);
}
