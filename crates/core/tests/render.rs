//! Checks complete renders.
#![allow(clippy::unwrap_used)]

mod support;

use std::{collections::BTreeSet, ops::ControlFlow};

use support::{find_candidates_simple, portrait};
use wordportrait_core::{
    Artwork, ColorMode, Error, Font, PassReport, PlacedWord, RenderConfig, RenderObserver,
    layout::{Layout, Offer},
    raster::{Channels, Grey},
    render,
    search::{Criteria, find_candidates},
    text::SizedWord,
};

fn run(config: &RenderConfig) -> Artwork {
    render(&portrait(300, 240), config, &Font::default(), &mut ()).unwrap()
}

#[test]
fn threading_never_changes_the_result() {
    for color_mode in [ColorMode::Grey, ColorMode::Color] {
        let words = vec!["Genius".into(), "of".into(), "light".into()];
        let config = RenderConfig { words, color_mode, detail: 1, ..Default::default() };

        // Large enough to be split into several bands.
        let image = portrait(1200, 900);
        let run =
            |config: &RenderConfig| render(&image, config, &Font::default(), &mut ()).unwrap();

        let parallel = run(&config);
        let sequential = run(&RenderConfig { parallel: false, ..config });

        assert!(parallel.words.len() > 100);
        assert_eq!(parallel.words.len(), sequential.words.len());
        assert!(parallel.image == sequential.image);
    }
}

#[test]
fn placed_words_never_overlap() {
    let source = Grey::read(&portrait(300, 240), [0; 3]);
    let mut layout = Layout::new(300, 240);
    let mut covered = vec![false; 300 * 240];
    let mut placed = [0; 2];

    for size in [24.0, 17.0, 11.0, 7.0, 4.0] {
        let words = ["Genius", "by"].map(|word| SizedWord::new(&Font::default(), word, size));
        let candidates = words.each_ref().map(|word| {
            let criteria = Criteria {
                width: word.box_width(),
                height: word.box_height(),
                max_variance: 300.0,
                background: [0],
                min_contrast: 13.0,
            };
            let found = find_candidates(&source, layout.occupied(), &criteria);
            assert!(found == find_candidates_simple(&source, layout.occupied(), &criteria));
            found
        });

        let offers: Vec<_> = words
            .iter()
            .zip(&candidates)
            .map(|(word, candidates)| Some(Offer { word, candidates }))
            .collect();

        for placement in layout.place_pass(&source, &offers) {
            placed[placement.word] += 1;
            let mask = &words[placement.word].mask;

            for y in 0..mask.height {
                for x in (0..mask.width).filter(|&x| mask.row(y)[x] > 0) {
                    let x = usize::try_from(placement.x + mask.left).unwrap() + x;
                    let y = usize::try_from(placement.y + mask.top).unwrap() + y;
                    assert!(x < 300 && y < 240);
                    assert!(!std::mem::replace(&mut covered[y * 300 + x], true));
                }
            }
        }
    }

    assert!(placed.iter().all(|&count| count > 0), "both words are used: {placed:?}");
}

#[test]
fn artwork_resembles_the_input() {
    let config = RenderConfig { scale: Some(1), ..Default::default() };
    let artwork = run(&config).image.to_luma8();
    let mean = |x0: u32, y0: u32| {
        let pixels = (y0..y0 + 60).flat_map(|y| (x0..x0 + 60).map(move |x| (x, y)));
        pixels.map(|(x, y)| u32::from(artwork.get_pixel(x, y)[0])).sum::<u32>() / 3600
    };

    // Letters cover roughly a third of the area, so the mean is well below the input.
    assert!(mean(120, 90) > 20, "the centre is bright");
    assert_eq!(mean(0, 0), 0, "the corner stays empty");
}

#[test]
fn scale_enlarges_only_the_output() {
    let normal = run(&RenderConfig { scale: Some(1), ..Default::default() });
    let large = run(&RenderConfig { scale: Some(3), ..Default::default() });

    assert_eq!((large.image.width(), large.image.height()), (900, 720));
    assert_eq!((normal.image.width(), normal.image.height()), (300, 240));
    assert_eq!(large.words.len(), normal.words.len());
}

#[test]
fn detail_adds_words_and_output_pixels() {
    let coarse = run(&RenderConfig { detail: 1, ..Default::default() });
    let fine = run(&RenderConfig { detail: 3, ..Default::default() });

    assert!(fine.words.len() > 2 * coarse.words.len());
    assert_eq!(fine.image.width(), 900);
    assert_eq!(fine.photo_size, (300, 240));
}

#[test]
fn brighten_keeps_the_layout() {
    let plain = run(&RenderConfig::default());
    let bright = run(&RenderConfig { brighten: 1.0, ..Default::default() });
    let brightness =
        |artwork: &Artwork| artwork.words.iter().map(|word| u32::from(word.color[0])).sum::<u32>();

    assert_eq!(plain.words.len(), bright.words.len());
    assert!(brightness(&bright) > brightness(&plain) * 5 / 4);
}

#[test]
fn oversized_words_are_skipped() {
    let config = RenderConfig { words: vec!["x".repeat(500)], ..Default::default() };

    assert_eq!(run(&config).words.len(), 0);
}

/// Without a pixel to keep free, they would fit everywhere, over and over again.
#[test]
fn invisible_words_are_rejected() {
    for word in ["\u{200b}", "\u{200d}\u{200b}", "\u{2800}"] {
        let words = vec!["fine".to_owned(), word.to_owned()];
        let config = RenderConfig { words, ..Default::default() };
        let result = render(&portrait(60, 40), &config, &Font::default(), &mut ());

        assert_eq!(result.err(), Some(Error::InvisibleWord(word.to_owned())));
    }
}

#[test]
fn oversized_images_are_rejected() {
    let config = RenderConfig { max_megapixels: 0.01, ..Default::default() };
    let result = render(&portrait(300, 240), &config, &Font::default(), &mut ());

    assert!(matches!(result, Err(Error::ImageTooLarge { .. })));
}

#[test]
fn oversized_artworks_are_rejected() {
    let photo = image::DynamicImage::new_luma8(3000, 2000);
    let config = RenderConfig { scale: Some(8), max_megapixels: 6.0, ..Default::default() };
    assert_eq!(render(&photo, &config, &Font::default(), &mut ()).err(), None);

    let photo = image::DynamicImage::new_luma8(3200, 2000);
    let config = RenderConfig { max_megapixels: 7.0, ..config };
    let result = render(&photo, &config, &Font::default(), &mut ());
    assert!(matches!(result, Err(Error::OutputTooLarge { .. })));
}

#[test]
fn long_word_lists_are_spread_over_the_passes() {
    // Each word is wider than the one before.
    let words: Vec<_> = (1..=40).map(|length| "i".repeat(length)).collect();
    let config = RenderConfig { words, ..Default::default() };
    // Evenly coloured, so that wide words fit as well.
    let photo = image::GrayImage::from_pixel(600, 480, image::Luma([200])).into();
    let artwork = render(&photo, &config, &Font::default(), &mut ()).unwrap();

    let words_of = |pass: &[PlacedWord]| pass.iter().map(|word| word.word).collect::<BTreeSet<_>>();
    let passes: Vec<_> = artwork.words.chunk_by(|a, b| a.font_size == b.font_size).collect();
    // The last pass may try more words to fill the gaps.
    let (_, passes) = passes.split_last().unwrap();
    assert!(passes.iter().all(|pass| words_of(pass).len() <= 16));
    assert!(words_of(&passes.concat()).len() > 16, "later passes try other words");
}

struct StopAfter {
    limit: usize,
    seen: Vec<usize>,
}

impl RenderObserver for StopAfter {
    fn pass_finished(&mut self, report: &PassReport<'_>) -> ControlFlow<()> {
        self.seen.push(report.index);
        if self.seen.len() == self.limit {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }
}

#[test]
fn observers_can_cancel() {
    let mut observer = StopAfter { limit: 3, seen: vec![] };
    let config = RenderConfig::default();
    let result = render(&portrait(300, 240), &config, &Font::default(), &mut observer);

    assert_eq!(result.err(), Some(Error::Cancelled));
    assert_eq!(observer.seen, [0, 1, 2]);
}
