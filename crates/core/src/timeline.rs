//! Decides when each word of an animation appears.

use crate::{
    error::{Error, Result},
    render::PlacedWord,
};

/// Longest build-up and hold, in seconds.
const MAX_SECONDS: f32 = 60.0;

/// The build-up runs backwards this many times as fast.
const REWIND_SPEED: usize = 2;

/// The order in which the words of a pass appear. Passes always follow each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// All over the image.
    #[default]
    Scatter,
    /// From top to bottom.
    Sweep,
    /// All at once.
    Passes,
}

/// All settings of an animation.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationConfig {
    /// The order in which words appear.
    pub style: Style,
    /// Seconds until all words are there.
    pub duration: f32,
    /// Seconds for which the finished artwork stays.
    pub hold: f32,
    /// Whether the words disappear again afterwards.
    pub boomerang: bool,
    /// Whether the animation starts again at its end.
    pub repeat: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self { style: Style::Scatter, duration: 6.0, hold: 2.0, boomerang: false, repeat: true }
    }
}

impl AnimationConfig {
    /// Checks that every setting is within its valid range.
    pub fn validate(&self) -> Result<()> {
        let invalid = |name, reason| Err(Error::InvalidSetting { name, reason });

        if !(0.1..=MAX_SECONDS).contains(&self.duration) {
            invalid("duration", "must be from 0.1 to 60 seconds")
        } else if !(0.0..=MAX_SECONDS).contains(&self.hold) {
            invalid("hold", "must be from 0 to 60 seconds")
        } else {
            Ok(())
        }
    }
}

/// A part of the animation in which nothing changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// How many words are visible.
    pub words: usize,
    /// How many frames it lasts.
    pub frames: u32,
}

/// Sorts words, given in drawing order, by the time they appear.
pub fn arrange(words: &mut [PlacedWord], style: Style) {
    if style != Style::Scatter {
        return;
    }

    for pass in words.chunk_by_mut(is_same_pass) {
        let mut shuffled: Vec<_> = pass.iter().copied().enumerate().collect();
        shuffled.sort_by_key(|&(index, _)| scramble(index as u64));

        for (word, (_, next)) in pass.iter_mut().zip(shuffled) {
            *word = next;
        }
    }
}

/// Plans the whole animation for words in drawing order.
pub fn plan(words: &[PlacedWord], config: &AnimationConfig, frames_per_second: u32) -> Vec<Step> {
    let frames = |seconds: f32| (seconds * frames_per_second as f32).round() as usize;
    let build_up = visible_words(words, config.style, frames(config.duration).max(1));

    let hold = std::iter::repeat_n(words.len(), frames(config.hold));
    let rewind = build_up.iter().rev().copied().step_by(REWIND_SPEED);
    let rewind = rewind.take(if config.boomerang { usize::MAX } else { 0 });
    let counts: Vec<_> = build_up.iter().copied().chain(hold).chain(rewind).collect();

    counts
        .chunk_by(|a, b| a == b)
        .map(|same| Step { words: same[0], frames: same.len() as u32 })
        .collect()
}

/// Number of visible words in each frame of the build-up.
///
/// Every pass takes the same time. The few large words shape the picture, while the many
/// small ones of later passes hardly change it.
fn visible_words(words: &[PlacedWord], style: Style, frames: usize) -> Vec<usize> {
    let passes = words.chunk_by(is_same_pass).count();
    let mut counts = vec![0; frames];

    for (number, pass) in words.chunk_by(is_same_pass).enumerate() {
        for index in 0..pass.len() {
            let progress = if style == Style::Passes { 0 } else { index };
            let moment = number * pass.len() + progress;
            counts[moment * frames / (passes * pass.len())] += 1;
        }
    }

    let add = |sum: &mut usize, count| {
        *sum += count;
        Some(*sum)
    };
    counts.into_iter().scan(0, add).collect()
}

/// Every pass has its own font size.
pub fn is_same_pass(a: &PlacedWord, b: &PlacedWord) -> bool {
    a.font_size == b.font_size
}

/// Turns consecutive numbers into unrelated ones, always the same (SplitMix64).
fn scramble(index: u64) -> u64 {
    let mixed = index.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two passes with 4 and 100 words.
    fn words() -> Vec<PlacedWord> {
        let word = |index: usize| PlacedWord {
            word: 0,
            x: index as f32,
            y: 0.0,
            font_size: if index < 4 { 20.0 } else { 10.0 },
            color: [255; 3],
        };
        (0..104).map(word).collect()
    }

    fn length(steps: &[Step]) -> u32 {
        steps.iter().map(|step| step.frames).sum()
    }

    #[test]
    fn invalid_settings_are_named() {
        let default = AnimationConfig::default;
        assert_eq!(default().validate(), Ok(()));

        let cases = [
            ("duration", AnimationConfig { duration: 0.0, ..default() }),
            ("duration", AnimationConfig { duration: f32::NAN, ..default() }),
            ("hold", AnimationConfig { hold: 61.0, ..default() }),
        ];
        for (expected, config) in cases {
            let result = config.validate();
            assert!(matches!(result, Err(Error::InvalidSetting { name, .. }) if name == expected));
        }
    }

    #[test]
    fn animations_last_as_long_as_requested() {
        for style in [Style::Scatter, Style::Sweep, Style::Passes] {
            let config = AnimationConfig { style, ..Default::default() };
            let steps = plan(&words(), &config, 20);

            assert_eq!(length(&steps), 160);
            assert!(steps.is_sorted_by(|a, b| a.words < b.words));
            assert_eq!(steps.last().unwrap().words, 104);
        }
    }

    #[test]
    fn a_boomerang_returns_at_double_speed() {
        let config = AnimationConfig { boomerang: true, ..Default::default() };
        let steps = plan(&words(), &config, 20);

        assert_eq!(length(&steps), 120 + 40 + 60);
        assert!(steps.last().unwrap().words < 5);
    }

    #[test]
    fn passes_take_the_same_time() {
        let steps = plan(&words(), &AnimationConfig::default(), 20);
        let large_only: Vec<_> = steps.into_iter().filter(|step| step.words <= 4).collect();

        assert_eq!(length(&large_only), 60);
    }

    #[test]
    fn whole_passes_appear_at_once() {
        let config = AnimationConfig { style: Style::Passes, ..Default::default() };
        let counts: Vec<_> = plan(&words(), &config, 20).iter().map(|step| step.words).collect();

        assert_eq!(counts, [4, 104]);
    }

    #[test]
    fn scattering_keeps_words_in_their_pass() {
        let mut scattered = words();
        arrange(&mut scattered, Style::Scatter);

        assert_ne!(scattered, words());
        assert!(scattered[..4].iter().all(|word| word.font_size == 20.0));
        scattered.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(scattered, words());
    }

    #[test]
    fn artworks_without_words_stay_empty() {
        let steps = plan(&[], &AnimationConfig::default(), 20);

        assert_eq!(steps, [Step { words: 0, frames: 160 }]);
    }
}
