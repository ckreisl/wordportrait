//! Decides which word gets the next free spot.

/// How many placements a word may be ahead of its share before it has to wait.
///
/// Some slack lets words alternate freely instead of leaving a gap at every turn.
const MAX_LEAD: f64 = 3.0;

/// The order in which words are tried.
///
/// Without weights, the words simply take turns. A word that does not fit loses its
/// turn, so short words appear more often. With weights, the word that is furthest
/// behind its share comes first, and words that are too far ahead wait.
pub struct Turns {
    count: usize,
    next: usize,
    balance: Option<Balance>,
}

impl Turns {
    /// Starts with the first word. `weights` has one entry per word.
    pub fn new(weights: Option<&[f32]>) -> Self {
        Self { count: 0, next: 0, balance: weights.map(Balance::new) }
    }

    /// Prepares for a scan of the image.
    ///
    /// `available` tells for every word whether it can be drawn at this size. The others
    /// hold nobody back. If `fills_gaps` is set, no word has to wait.
    pub fn start_scan(&mut self, available: &[bool], fills_gaps: bool) {
        self.count = available.len();

        if let Some(balance) = &mut self.balance {
            balance.max_lead = if fills_gaps { f64::INFINITY } else { MAX_LEAD };
            balance.available = available.to_vec();
            balance.rank(self.next);
        }
    }

    /// The words that may be placed now, in the order to try them.
    pub fn order(&self) -> impl Iterator<Item = usize> {
        let ranking = self.balance.as_ref().map(|balance| &balance.ranking);
        let count = ranking.map_or(self.count, Vec::len);

        (0..count).map(move |position| match ranking {
            Some(ranking) => ranking[position],
            None => (self.next + position) % self.count,
        })
    }

    /// Ends the turn of `word`, which was placed.
    pub fn placed(&mut self, word: usize) {
        self.next = (word + 1) % self.count;

        if let Some(balance) = &mut self.balance {
            balance.placed[word] += 1;
            balance.rank(self.next);
        }
    }
}

/// Compares how often words were placed with how often they should be.
struct Balance {
    weights: Vec<f64>,
    placed: Vec<u32>,
    available: Vec<bool>,
    max_lead: f64,
    ranking: Vec<usize>,
}

impl Balance {
    fn new(weights: &[f32]) -> Self {
        Self {
            weights: weights.iter().copied().map(f64::from).collect(),
            placed: vec![0; weights.len()],
            available: vec![],
            max_lead: MAX_LEAD,
            ranking: vec![],
        }
    }

    /// Sorts the words that may be placed. Of equal ones, the first from `next` on wins.
    ///
    /// At least one available word is always allowed, as not all can be ahead.
    fn rank(&mut self, next: usize) {
        let Self { weights, placed, available, max_lead, ranking } = self;
        let count = weights.len();
        let words =
            (0..count).map(|offset| (next + offset) % count).filter(|&word| available[word]);

        let total_weight: f64 = words.clone().map(|word| weights[word]).sum();
        let total_placed: f64 = words.clone().map(|word| f64::from(placed[word])).sum();
        let lead = |word: usize| {
            let target = weights[word] / total_weight * (total_placed + 1.0);
            f64::from(placed[word]) + 1.0 - target
        };

        ranking.clear();
        ranking.extend(words.filter(|&word| lead(word) <= *max_lead));
        ranking.sort_by(|&a, &b| lead(a).total_cmp(&lead(b)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(turns: &Turns) -> Vec<usize> {
        turns.order().collect()
    }

    #[test]
    fn without_weights_words_take_turns() {
        let mut turns = Turns::new(None);
        turns.start_scan(&[true; 3], false);
        assert_eq!(order(&turns), [0, 1, 2]);

        // Word 0 lost its turn and gets no compensation.
        turns.placed(1);
        assert_eq!(order(&turns), [2, 0, 1]);
    }

    #[test]
    fn placements_follow_the_weights() {
        for weights in [vec![7.0, 3.0], vec![1.0, 1.0], vec![5.0, 1.0, 4.0]] {
            let mut turns = Turns::new(Some(&weights));
            let mut placed = vec![0.0; weights.len()];
            turns.start_scan(&vec![true; weights.len()], false);

            for _ in 0..1000 {
                let word = turns.order().next().unwrap();
                turns.placed(word);
                placed[word] += 1.0;
            }

            let total: f32 = weights.iter().sum();
            for (weight, placed) in weights.iter().zip(placed) {
                assert!((placed - 1000.0 * weight / total).abs() <= 1.0, "{weights:?}: {placed}");
            }
        }
    }

    #[test]
    fn words_far_ahead_wait_unless_gaps_are_filled() {
        let mut turns = Turns::new(Some(&[1.0, 1.0]));
        turns.start_scan(&[true; 2], false);

        // Only word 1 ever fits.
        let placed = std::iter::from_fn(|| {
            let word = turns.order().find(|&word| word == 1)?;
            turns.placed(word);
            Some(word)
        });
        assert!((1..10).contains(&placed.take(100).count()));
        assert_eq!(order(&turns), [0]);

        turns.start_scan(&[true; 2], true);
        assert_eq!(order(&turns), [0, 1]);
    }

    #[test]
    fn words_that_are_too_large_hold_nobody_back() {
        let mut turns = Turns::new(Some(&[9.0, 1.0]));
        turns.start_scan(&[false, true], false);

        for _ in 0..100 {
            assert_eq!(order(&turns), [1]);
            turns.placed(1);
        }

        // Once it fits, it catches up.
        turns.start_scan(&[true, true], false);
        assert_eq!(order(&turns), [0]);
    }
}
