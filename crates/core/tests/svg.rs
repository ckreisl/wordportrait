//! Checks vector graphics by drawing them with an independent renderer.
#![allow(clippy::unwrap_used)]

mod support;

use resvg::{tiny_skia, usvg};
use support::portrait;
use wordportrait_core::{ColorMode, Font, RenderConfig, render, svg};

#[test]
fn vector_graphics_look_like_the_image() {
    let config = RenderConfig {
        words: vec!["Genius".into(), "E=mc²".into()],
        color_mode: ColorMode::Color,
        background: [255, 250, 240],
        ..Default::default()
    };
    let artwork = render(&portrait(300, 240), &config, &Font::default(), &mut ()).unwrap();

    let mut file = Vec::new();
    svg::write(&mut file, &artwork, &config, &Font::default()).unwrap();

    let tree = usvg::Tree::from_data(&file, &Default::default()).unwrap();
    let mut drawn = tiny_skia::Pixmap::new(600, 480).unwrap();
    resvg::render(&tree, tiny_skia::Transform::from_scale(2.0, 2.0), &mut drawn.as_mut());

    let expected = artwork.image.to_rgba8();
    let difference: u64 =
        drawn.data().iter().zip(expected.as_raw()).map(|(&a, &b)| u64::from(a.abs_diff(b))).sum();
    let mean_difference = difference as f64 / expected.as_raw().len() as f64;

    assert!(mean_difference < 3.0, "mean difference is {mean_difference}");
}
