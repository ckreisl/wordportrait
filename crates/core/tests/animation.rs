//! Animates whole artworks.
#![allow(clippy::unwrap_used)]

mod support;

use image::{
    RgbImage,
    imageops::{FilterType, resize},
};
use wordportrait_core::{
    AnimationConfig, Artwork, ColorMode, Font, FrameSize, RenderConfig, Rendered,
    animation::{Animation, AnimationFrame, FrameFormat},
    render,
};

const FORMAT: FrameFormat = FrameFormat { longest_side: 300, frames_per_second: 10 };

fn animate(settings: &RenderConfig, config: &AnimationConfig) -> (Artwork, Vec<RgbImage>) {
    let (photo, font) = (support::portrait(300, 400), Font::default());
    let artwork = render(&photo, settings, &font, &mut ()).unwrap();
    let rendered = Rendered { artwork: &artwork, photo: &photo, config: settings, font: &font };
    let animation = Animation::new(rendered, config, FORMAT).unwrap();

    let frame_count = animation.frame_count();
    let frames: Vec<AnimationFrame> = animation.collect();
    assert_eq!(frames.iter().map(|frame| frame.repeats).sum::<u32>(), frame_count);
    (artwork, frames.into_iter().map(|frame| frame.image).collect())
}

fn difference(a: &RgbImage, b: &RgbImage) -> f64 {
    let sum: f64 = a.iter().zip(b.iter()).map(|(&a, &b)| f64::from(a.abs_diff(b))).sum();
    sum / a.len() as f64
}

#[test]
fn the_build_up_ends_with_the_artwork() {
    let config = RenderConfig { background: [255; 3], ..Default::default() };
    let (artwork, images) = animate(&config, &AnimationConfig::default());

    // Letters differ between sizes, but areas are equally bright.
    let areas = |image: &RgbImage| resize(image, 15, 20, FilterType::Triangle);
    let expected = areas(&artwork.image.to_rgb8());
    let (first, last) = (areas(&images[0]), areas(images.last().unwrap()));

    assert!(difference(&last, &expected) < 4.0, "{}", difference(&last, &expected));
    assert!(difference(&first, &expected) > 20.0, "{}", difference(&first, &expected));
}

#[test]
fn rewinding_shows_the_same_images() {
    let config = AnimationConfig { duration: 0.8, boomerang: true, ..Default::default() };
    let (_, images) = animate(&RenderConfig::default(), &config);

    assert_eq!(images.len(), 8 + 4, "every other frame, back to the start");
    assert_eq!(images[8..], [6, 4, 2, 0].map(|index| images[index].clone()));
}

#[test]
fn other_shapes_leave_space_around_the_artwork() {
    let config = RenderConfig { background: [9, 8, 7], ..Default::default() };
    let phone =
        AnimationConfig { frame_size: FrameSize::Phone, duration: 0.1, ..Default::default() };
    let (_, images) = animate(&config, &phone);
    let last = images.last().unwrap();
    let is_empty = |rows: std::ops::Range<u32>| {
        rows.into_iter().all(|y| (0..1080).all(|x| last.get_pixel(x, y).0 == [8; 3]))
    };

    // The photo has a shape of 3:4 and becomes 1080 × 1440 pixels large.
    assert_eq!(last.dimensions(), (1080, 1920));
    assert!(is_empty(0..240) && is_empty(1680..1920));
    assert!(!is_empty(240..700) && !is_empty(1200..1680));
}

#[test]
fn a_moving_camera_ends_with_the_same_image() {
    let still = AnimationConfig { duration: 0.5, ..Default::default() };
    let zoom = AnimationConfig { zoom: true, ..still.clone() };
    let (_, still) = animate(&RenderConfig::default(), &still);
    let (_, zoomed) = animate(&RenderConfig::default(), &zoom);

    assert!(difference(still.last().unwrap(), zoomed.last().unwrap()) < 0.1);
    assert!(difference(&still[2], &zoomed[2]) > 1.0);
}

#[test]
fn a_reveal_starts_with_the_photo_and_ends_with_the_artwork() {
    let colors = RenderConfig { color_mode: ColorMode::Color, ..Default::default() };
    let plain = AnimationConfig { duration: 0.5, ..Default::default() };
    let photo = resize(&support::portrait(300, 400).to_rgb8(), 226, 300, FilterType::Triangle);

    for zoom in [false, true] {
        let reveal = AnimationConfig { reveal: true, zoom, ..plain.clone() };
        let ((_, plain), (_, revealed)) = (animate(&colors, &plain), animate(&colors, &reveal));

        assert!(difference(plain.last().unwrap(), revealed.last().unwrap()) < 0.1);
        assert_eq!(difference(&photo, &revealed[0]) < 2.0, !zoom, "a zoom shows only a part");
    }
}

#[test]
fn invalid_formats_are_rejected_before_planning_frames() {
    let (photo, font) = (support::portrait(40, 30), Font::default());
    let config = RenderConfig::default();
    let artwork = render(&photo, &config, &font, &mut ()).unwrap();
    let rendered = Rendered { artwork: &artwork, photo: &photo, config: &config, font: &font };
    for format in [
        FrameFormat { frames_per_second: 0, ..FORMAT },
        FrameFormat { longest_side: 0, ..FORMAT },
        FrameFormat { longest_side: 10000, ..FORMAT },
        FrameFormat { longest_side: u32::MAX, ..FORMAT },
        FrameFormat { frames_per_second: u32::MAX, ..FORMAT },
    ] {
        assert!(Animation::new(rendered, &AnimationConfig::default(), format).is_err());
    }
}

#[test]
fn mismatched_word_lists_are_reported() {
    let (photo, font) = (support::portrait(100, 100), Font::default());
    let mut config = RenderConfig::default();
    let artwork = render(&photo, &config, &font, &mut ()).unwrap();
    assert!(!artwork.words.is_empty());
    config.words.clear();
    let rendered = Rendered { artwork: &artwork, photo: &photo, config: &config, font: &font };
    assert!(Animation::new(rendered, &AnimationConfig::default(), FORMAT).is_err());
}
