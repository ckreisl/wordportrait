//! Compares the fast search with the simple reference.

mod support;

use support::{find_candidates_simple, portrait};
use wordportrait_core::{
    bitmap::{Bitmap, next_set},
    raster::{Channels, Grey, Raster, Rgb},
    search::{Criteria, find_candidates},
};

/// Scattered blots, so that some areas are free and others are not.
fn blots(width: usize, height: usize) -> Bitmap {
    let mut occupied = Bitmap::new(width, height);
    for seed in 0..60 {
        let (left, top) = (seed * 7919 % width, seed * 104_729 % height);
        for y in top..(top + 3).min(height) {
            for x in left..(left + 9).min(width) {
                occupied.set(x, y);
            }
        }
    }
    occupied
}

fn assert_matches_reference<const C: usize>(source: &Raster<C>, background: [u8; C]) {
    let occupied = blots(source.width(), source.height());
    let boxes = [(1, 1), (5, 3), (30, 9), (64, 5), (70, 20), (190, 2), (3, 131), (500, 5)];
    let mut found = 0;

    for (width, height) in boxes {
        // The last two make most boxes suitable, and only very visible ones.
        for (max_variance, min_contrast) in [(35.0, 13.0), (550.0, 13.0), (5e4, 0.0), (5e4, 90.0)] {
            let criteria = Criteria { width, height, max_variance, background, min_contrast };
            let actual = find_candidates(source, &occupied, &criteria);

            assert!(actual == find_candidates_simple(source, &occupied, &criteria), "{criteria:?}");
            found += (0..actual.height()).filter(|&y| next_set(actual.row(y), 0).is_some()).count();
        }
    }

    assert!(found > 0, "the comparison must cover real candidates");
}

#[test]
fn grey_search_matches_the_reference() {
    let source = Grey::read(&portrait(190, 131), [0; 3]);

    // Boxes can be darker and brighter than the second background.
    assert_matches_reference(&source, [0]);
    assert_matches_reference(&source, [90]);
}

/// Large enough to be split into several bands.
#[test]
fn split_search_matches_the_reference() {
    let source = Grey::read(&portrait(1100, 900), [0; 3]);
    let occupied = blots(1100, 900);
    let criteria =
        Criteria { width: 11, height: 5, max_variance: 99.0, background: [0], min_contrast: 13.0 };

    let actual = find_candidates(&source, &occupied, &criteria);
    assert!(actual == find_candidates_simple(&source, &occupied, &criteria));
}

#[test]
fn color_search_matches_the_reference() {
    assert_matches_reference(&Rgb::read(&portrait(190, 131), [0; 3]), [255; 3]);
}
