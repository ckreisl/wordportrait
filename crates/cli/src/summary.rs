//! Compares how often words appear with how often they should.

use wordportrait_core::{Artwork, RenderConfig};

/// Prints the share of every word, if the words were balanced.
pub fn print_balance(artwork: &Artwork, config: &RenderConfig) {
    let Some(weights) = config.balancing_weights() else {
        return;
    };

    let total: f64 = weights.iter().copied().map(f64::from).sum();
    let shares = artwork.word_shares(config.words.len());

    for ((word, weight), share) in config.words.iter().zip(weights).zip(shares) {
        let target = f64::from(*weight) / total * 100.0;
        println!("  {word}: {:.0} % of the words, target {target:.0} %", share * 100.0);
    }
}
