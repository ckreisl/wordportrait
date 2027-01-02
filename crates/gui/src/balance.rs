//! The part of the settings panel that sets how often each word appears.

use eframe::egui::{DragValue, Grid, Label, Ui};

use crate::{
    hints,
    rows::{info_icon, short},
    settings::Settings,
    worker::Finished,
};

/// Width at which long phrases are cut off.
const WORD_WIDTH: f32 = 100.0;

/// Draws a switch, and a weight for every word if it is on.
///
/// Draws nothing if there is only one word.
pub fn show(ui: &mut Ui, settings: &mut Settings, finished: Option<&Finished>) {
    let list = settings.to_config().words;
    let mut words: Vec<&str> = Vec::new();
    for word in &list {
        if !words.contains(&word.as_str()) {
            words.push(word);
        }
    }
    if words.len() < 2 {
        return;
    }

    ui.horizontal(|ui| {
        ui.checkbox(&mut settings.weights.is_on, "Balance words");
        info_icon(ui, "Balance words", hints::BALANCE);
    });
    if !settings.weights.is_on {
        return;
    }

    let targets = Shares::wanted(&list, settings);
    let reached = finished.map(Shares::reached);

    Grid::new("balance").num_columns(3).show(ui, |ui| {
        for word in words {
            let reached = reached.as_ref().and_then(|shares| shares.of(word));
            show_word(ui, settings, word, (targets.of(word).unwrap_or(0.0), reached));
            ui.end_row();
        }
    });
}

/// Draws one row. `shares` are the wanted one and the one in the finished image.
fn show_word(
    ui: &mut Ui,
    settings: &mut Settings,
    word: &str,
    (target, reached): (f64, Option<f64>),
) {
    let label = ui
        .scope(|ui| {
            ui.set_max_width(WORD_WIDTH);
            ui.add(Label::new(word).truncate())
        })
        .inner;

    let mut weight = settings.weights.get(word);
    let control = DragValue::new(&mut weight)
        .range(0.1..=1000.0)
        .speed(0.1)
        .max_decimals(1)
        .custom_formatter(|value, _| short(value));
    if ui.add(control).labelled_by(label.id).changed() {
        settings.weights.set(word, weight);
    }

    let target = format!("{:.0} %", target * 100.0);
    ui.label(match reached {
        Some(reached) => format!("{target}, reached {:.0} %", reached * 100.0),
        None => target,
    });
}

/// Fraction of the image's words per entry of a word list.
struct Shares<'a> {
    words: &'a [String],
    fractions: Vec<f64>,
}

impl<'a> Shares<'a> {
    /// What the weights ask for.
    fn wanted(words: &'a [String], settings: &Settings) -> Self {
        let weights = words.iter().map(|word| f64::from(settings.weights.get(word)));
        let total: f64 = weights.clone().sum();

        Self { words, fractions: weights.map(|weight| weight / total).collect() }
    }

    /// What the image contains.
    fn reached(finished: &'a Finished) -> Self {
        let words = &finished.job.config.words;

        Self { words, fractions: finished.artwork.word_shares(words.len()) }
    }

    /// The share of `word`, which can be listed several times.
    fn of(&self, word: &str) -> Option<f64> {
        let entries = self.words.iter().zip(&self.fractions).filter(|(entry, _)| *entry == word);

        entries.map(|(_, &fraction)| fraction).reduce(|sum, fraction| sum + fraction)
    }
}
