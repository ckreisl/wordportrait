//! Remembers how often each word should appear.

use std::collections::BTreeMap;

/// Weight of a word that was not changed.
pub const DEFAULT_WEIGHT: f32 = 1.0;

/// Weights that belong to the words themselves, so that editing the list moves none of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WordWeights {
    /// Whether the weights are used.
    pub is_on: bool,
    /// Weights that differ from the default. Words that left the list are kept, in case
    /// they return.
    changed: BTreeMap<String, f32>,
}

impl WordWeights {
    /// The weight of `word`.
    pub fn get(&self, word: &str) -> f32 {
        self.changed.get(word).copied().unwrap_or(DEFAULT_WEIGHT)
    }

    /// Changes the weight of `word`.
    pub fn set(&mut self, word: &str, weight: f32) {
        if weight == DEFAULT_WEIGHT {
            self.changed.remove(word);
        } else {
            self.changed.insert(word.to_owned(), weight);
        }
    }

    /// The weights of a word list, or `None` if there is nothing to balance.
    pub fn of(&self, words: &[String]) -> Option<Vec<f32>> {
        let is_used = self.is_on && words.len() > 1;

        is_used.then(|| words.iter().map(|word| self.get(word)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|&word| word.to_owned()).collect()
    }

    #[test]
    fn weights_follow_their_words() {
        let mut weights = WordWeights { is_on: true, ..Default::default() };
        weights.set("sun", 7.0);

        assert_eq!(weights.of(&words(&["sun", "moon"])), Some(vec![7.0, 1.0]));
        assert_eq!(weights.of(&words(&["star", "moon", "sun"])), Some(vec![1.0, 1.0, 7.0]));
    }

    #[test]
    fn nothing_is_balanced_unless_it_is_on_and_there_are_several_words() {
        let mut weights = WordWeights::default();
        assert_eq!(weights.of(&words(&["sun", "moon"])), None);

        weights.is_on = true;
        assert_eq!(weights.of(&words(&["sun"])), None);
        assert_eq!(weights.of(&words(&["sun", "moon"])), Some(vec![1.0, 1.0]));
    }

    #[test]
    fn returning_to_the_default_leaves_no_trace() {
        let mut weights = WordWeights::default();
        weights.set("sun", 7.0);
        weights.set("sun", DEFAULT_WEIGHT);

        assert_eq!(weights, WordWeights::default());
    }
}
