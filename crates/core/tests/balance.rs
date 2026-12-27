//! Checks how often words appear in complete renders.
#![allow(clippy::unwrap_used)]

mod support;

use support::portrait;
use wordportrait_core::{Artwork, Font, RenderConfig, render};

const LONG: &str = "Relativity";
const SHORT: &str = "Art";

fn run(words: &[&str], weights: Option<&[f32]>, parallel: bool) -> Artwork {
    let config = RenderConfig {
        words: words.iter().map(|&word| word.to_owned()).collect(),
        weights: weights.map(<[f32]>::to_vec),
        parallel,
        detail: 1,
        ..Default::default()
    };

    // Large enough to be split into several bands.
    render(&portrait(1200, 900), &config, &Font::default(), &mut ()).unwrap()
}

/// Share of the first word among those that are larger than the gap fillers.
fn share_of_first(artwork: &Artwork) -> f64 {
    let smallest = artwork.words.last().unwrap().font_size;
    let large: Vec<_> = artwork.words.iter().filter(|word| word.font_size > smallest).collect();

    large.iter().filter(|placed| placed.word == 0).count() as f64 / large.len() as f64
}

#[test]
fn weights_decide_how_often_words_appear() {
    for (weights, expected) in [([1.0, 1.0], 0.5), ([70.0, 30.0], 0.7), ([3.0, 7.0], 0.3)] {
        let share = share_of_first(&run(&[LONG, SHORT], Some(&weights), true));

        assert!((share - expected).abs() < 0.02, "{weights:?} gave {share:.3}");
    }
}

#[test]
fn without_weights_short_words_dominate() {
    assert!(share_of_first(&run(&[LONG, SHORT], None, true)) < 0.2);
}

#[test]
fn only_the_ratio_of_weights_matters() {
    let small = run(&[LONG, SHORT], Some(&[1.0, 3.0]), true);
    let large = run(&[LONG, SHORT], Some(&[25.0, 75.0]), true);

    assert_eq!(small.words, large.words);
}

#[test]
fn threading_never_changes_a_balanced_result() {
    let words = [LONG, SHORT, "light"];
    let run = |parallel| run(&words, Some(&[5.0, 3.0, 2.0]), parallel);

    assert_eq!(run(true).words, run(false).words);
}

#[test]
fn gaps_are_filled_even_if_a_word_never_fits() {
    let huge = "x".repeat(2000);
    let balanced = run(&[&huge, SHORT], Some(&[1.0, 1.0]), true);
    let alone = run(&[SHORT], None, true);

    assert!(balanced.words.len() >= alone.words.len());
    assert_eq!(balanced.word_shares(2), [0.0, 1.0]);
}

#[test]
fn a_single_word_ignores_its_weight() {
    assert_eq!(run(&[LONG], Some(&[5.0]), true).words, run(&[LONG], None, true).words);
}

#[test]
fn shares_count_every_placed_word() {
    let artwork = run(&[LONG, SHORT], Some(&[1.0, 1.0]), true);
    let first = artwork.words.iter().filter(|placed| placed.word == 0).count();
    let shares = artwork.word_shares(2);

    assert_eq!(shares[0], first as f64 / artwork.words.len() as f64);
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
}
