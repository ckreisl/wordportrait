//! Decides when each word of an animation appears.

use crate::{
    animation_config::{AnimationConfig, Style},
    render::PlacedWord,
};

/// The build-up runs backwards this many times as fast.
const REWIND_SPEED: usize = 2;

/// The moment at which the photo is gone. By then, the words show the picture themselves.
const FADE_END: f32 = 0.7;

/// A part of the animation in which nothing changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// How many words are visible.
    pub words: usize,
    /// The position of the camera, from 0 (start) to 1 (whole photo).
    pub camera: f32,
    /// How much of the photo is visible, from 0 (nothing) to 1 (covers everything).
    pub photo: f32,
    /// How many frames it lasts.
    pub frames: u32,
}

/// When the words of an artwork are visible.
pub struct Timeline {
    /// Positions of the words in drawing order, sorted by the time they appear.
    pub order: Vec<usize>,
    /// The parts of the animation, one after the other.
    pub steps: Vec<Step>,
}

impl Timeline {
    /// Plans the whole animation for words in drawing order.
    ///
    /// If the camera moves, `opening` is the word it starts on, which is there from the start.
    pub fn new(
        words: &[PlacedWord],
        config: &AnimationConfig,
        frames_per_second: u32,
        opening: Option<usize>,
    ) -> Self {
        let frames = |seconds: f32| (seconds * frames_per_second as f32).round() as usize;
        let build_up = frames(config.duration).max(1);

        let first_frame = |moment: f64| ((moment * build_up as f64) as usize).min(build_up - 1);
        let mut appears: Vec<_> =
            moments(words, config.style).into_iter().map(first_frame).collect();
        if let Some(opening) = opening {
            appears[opening] = 0;
        }
        let mut order: Vec<_> = (0..words.len()).collect();
        order.sort_by_key(|&index| appears[index]);

        let progress = |number: usize| {
            if build_up == 1 { 1.0 } else { number as f32 / (build_up - 1) as f32 }
        };
        let frame = |number: usize| Step {
            words: order.partition_point(|&index| appears[index] <= number),
            camera: if opening.is_some() { progress(number) } else { 1.0 },
            photo: if config.reveal { fade_out(progress(number)) } else { 0.0 },
            frames: 1,
        };
        let build_up: Vec<_> = (0..build_up).map(frame).collect();
        let finished = Step { words: words.len(), camera: 1.0, photo: 0.0, frames: 1 };
        let hold = std::iter::repeat_n(finished, frames(config.hold));
        // Sample from the start so the rewind always reaches the opening frame.
        let rewind = build_up.iter().step_by(REWIND_SPEED).rev().copied();
        let rewind = rewind.filter(|_| config.boomerang);
        let frames: Vec<_> = build_up.iter().copied().chain(hold).chain(rewind).collect();

        Self { order, steps: merge_equal(&frames) }
    }
}

/// Visibility of the photo at a moment between 0 (start) and 1 (end of the build-up).
fn fade_out(moment: f32) -> f32 {
    let faded = (moment / FADE_END).min(1.0);
    1.0 - faded * faded * (3.0 - 2.0 * faded)
}

fn merge_equal(frames: &[Step]) -> Vec<Step> {
    let merge = |same: &[Step]| Step { frames: same.len() as u32, ..same[0] };
    frames.chunk_by(|a, b| a == b).map(merge).collect()
}

/// When each word appears, from 0 (start) to 1 (end of the build-up).
fn moments(words: &[PlacedWord], style: Style) -> Vec<f64> {
    match style {
        Style::Scatter | Style::Passes => by_pass(words, style),
        Style::Sweep => {
            let heights = || words.iter().map(|word| word.y);
            let top = heights().fold(f32::INFINITY, f32::min);
            let bottom = heights().fold(f32::NEG_INFINITY, f32::max);
            let distance = (bottom - top).max(f32::MIN_POSITIVE);

            heights().map(|y| f64::from((y - top) / distance)).collect()
        }
    }
}

/// Spreads passes evenly over the build-up, optionally scattering the words within each.
///
/// The few large words shape the picture, while the many small ones of later passes hardly
/// change it. Time by the number of words would therefore feel unbalanced.
fn by_pass(words: &[PlacedWord], style: Style) -> Vec<f64> {
    // Every pass has its own font size.
    let passes = || words.chunk_by(|a, b| a.font_size == b.font_size).enumerate();
    let count = passes().count() as f64;

    passes()
        .flat_map(|(number, pass)| std::iter::repeat_n(number, pass.len()))
        .enumerate()
        .map(|(index, number)| {
            if style == Style::Scatter {
                (number as f64 + scramble(index)) / count
            } else {
                // A whole pass appears at once. The last one completes the build-up.
                number as f64 / (count - 1.0).max(1.0)
            }
        })
        .collect()
}

/// Turns consecutive numbers into unrelated ones from 0 to 1, always the same (SplitMix64).
fn scramble(index: usize) -> f64 {
    let mixed = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

    (mixed ^ (mixed >> 31)) as f64 / u64::MAX as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two passes with 4 and 100 words.
    fn words() -> Vec<PlacedWord> {
        let word = |index: usize| PlacedWord {
            word: 0,
            x: index as f32,
            y: (index % 10) as f32,
            font_size: if index < 4 { 20.0 } else { 10.0 },
            color: [255; 3],
        };
        (0..104).map(word).collect()
    }

    fn plan(words: &[PlacedWord], config: &AnimationConfig) -> Vec<Step> {
        Timeline::new(words, config, 20, None).steps
    }

    fn length(steps: &[Step]) -> u32 {
        steps.iter().map(|step| step.frames).sum()
    }

    #[test]
    fn animations_last_as_long_as_requested() {
        for style in [Style::Scatter, Style::Sweep, Style::Passes] {
            let config = AnimationConfig { style, ..Default::default() };
            let steps = plan(&words(), &config);

            assert_eq!(length(&steps), 160);
            assert!(steps.is_sorted_by(|a, b| a.words < b.words));
            assert_eq!(steps.last().unwrap().words, 104);
        }
    }

    #[test]
    fn a_boomerang_returns_at_double_speed() {
        let config = AnimationConfig { boomerang: true, ..Default::default() };
        let steps = plan(&words(), &config);

        assert_eq!(length(&steps), 120 + 40 + 60);
        assert!(steps.last().unwrap().words < 5);
    }

    #[test]
    fn passes_take_the_same_time() {
        let steps = plan(&words(), &AnimationConfig::default());
        let large_only: Vec<_> = steps.into_iter().filter(|step| step.words <= 4).collect();

        assert_eq!(length(&large_only), 60);
    }

    #[test]
    fn whole_passes_appear_at_once() {
        let config = AnimationConfig { style: Style::Passes, ..Default::default() };
        let counts: Vec<_> = plan(&words(), &config).iter().map(|step| step.words).collect();

        assert_eq!(counts, [4, 104]);
    }

    #[test]
    fn scattering_keeps_words_in_their_pass() {
        let order = Timeline::new(&words(), &AnimationConfig::default(), 20, None).order;

        assert!(order[..4].iter().all(|&index| index < 4));
        assert!(!order.is_sorted());
    }

    #[test]
    fn a_sweep_goes_down_once_through_all_sizes() {
        let config = AnimationConfig { style: Style::Sweep, ..Default::default() };
        let order = Timeline::new(&words(), &config, 20, None).order;

        assert!(order.is_sorted_by_key(|&index| words()[index].y));
    }

    #[test]
    fn a_moving_camera_starts_with_its_word() {
        let config = AnimationConfig { style: Style::Sweep, ..Default::default() };
        let Timeline { order, steps } = Timeline::new(&words(), &config, 20, Some(3));

        assert!(order[..steps[0].words].contains(&3));
        assert_eq!((steps[0].camera, steps.last().unwrap().camera), (0.0, 1.0));
        assert_eq!(length(&steps), 160);
    }

    #[test]
    fn the_photo_fades_out_during_the_build_up() {
        let config = AnimationConfig { reveal: true, ..Default::default() };
        let steps = plan(&words(), &config);

        assert_eq!((steps[0].photo, steps.last().unwrap().photo), (1.0, 0.0));
        assert!(steps.is_sorted_by(|a, b| a.photo >= b.photo));
    }

    #[test]
    fn artworks_without_words_stay_empty() {
        let steps = plan(&[], &AnimationConfig::default());

        assert_eq!(steps, [Step { words: 0, camera: 1.0, photo: 0.0, frames: 160 }]);
    }

    #[test]
    fn even_the_shortest_gif_rewinds_to_its_opening_frame() {
        let config =
            AnimationConfig { duration: 0.1, boomerang: true, reveal: true, ..Default::default() };
        let steps = plan(&words(), &config);
        assert_eq!(length(&steps), 43);
        assert_eq!(steps.last().unwrap().photo, 1.0);
    }

    #[test]
    fn the_last_pass_arrives_at_the_end_of_the_build_up() {
        let config = AnimationConfig { style: Style::Passes, ..Default::default() };
        let steps = plan(&words(), &config);
        assert_eq!(steps.last().unwrap().frames, 41);
    }
}
