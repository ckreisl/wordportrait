//! Animates whole artworks.
#![allow(clippy::unwrap_used)]

mod support;

use image::{
    RgbImage,
    imageops::{FilterType, resize},
};
use wordportrait_core::{
    Artwork, Font, RenderConfig,
    animation::{Animation, AnimationFrame, FrameFormat},
    render,
    timeline::AnimationConfig,
};

const FORMAT: FrameFormat = FrameFormat { longest_side: 300, frames_per_second: 10 };

fn animate(settings: &RenderConfig, config: &AnimationConfig) -> (Artwork, Vec<RgbImage>) {
    let font = Font::default();
    let artwork = render(&photo(), settings, &font, &mut ()).unwrap();
    let animation = Animation::new(&artwork, settings, &font, config, FORMAT).unwrap();
    assert_eq!(animation.size(), (225, 300));

    let images = animation.map(|AnimationFrame { image, .. }| image).collect();
    (artwork, images)
}

fn photo() -> image::DynamicImage {
    support::portrait(300, 400)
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

    assert_eq!(images.len(), 8 + 3, "the rewind starts with the finished artwork");
    assert_eq!(images[8], images[5]);
    assert_eq!(images[10], images[1]);
}
