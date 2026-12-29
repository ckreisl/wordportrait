//! Tells the user about a finished render.

use std::{path::PathBuf, time::Duration};

use wordportrait_core::{Artwork, RenderConfig};

/// Prints what was saved and how the render went.
pub fn print(outputs: &[PathBuf], artwork: &Artwork, config: &RenderConfig, elapsed: Duration) {
    if artwork.detail < config.detail {
        println!("note: detail reduced to {} because the photo is large", artwork.detail);
    }

    let names: Vec<_> = outputs.iter().map(|path| path.display().to_string()).collect();
    println!(
        "{}: {} words in {:.2} s",
        names.join(", "),
        artwork.words.len(),
        elapsed.as_secs_f64()
    );
    print_balance(artwork, config);
}

/// Prints the share of every word, if the words were balanced.
fn print_balance(artwork: &Artwork, config: &RenderConfig) {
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
