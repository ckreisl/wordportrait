//! Animation settings.

use std::ops::RangeInclusive;

use crate::error::{Error, Result};

/// Longest build-up and hold, in seconds.
const MAX_SECONDS: f32 = 60.0;

/// The order in which words appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// From large to small, all over the image.
    #[default]
    Scatter,
    /// From top to bottom, whatever their size.
    Sweep,
    /// From large to small, all words of a size at once.
    Passes,
}

/// The shape of the frames. Space that the artwork leaves shows its background.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrameSize {
    /// Shaped like the photo, in a size that suits the file format.
    #[default]
    Photo,
    /// 1080 × 1920 pixels, fills the screen of a phone.
    Phone,
    /// 1080 × 1350 pixels.
    Portrait,
    /// 1080 × 1080 pixels.
    Square,
}

impl FrameSize {
    /// Width and height in pixels, unless they depend on the photo.
    pub fn pixels(self) -> Option<(u32, u32)> {
        match self {
            Self::Photo => None,
            Self::Phone => Some((1080, 1920)),
            Self::Portrait => Some((1080, 1350)),
            Self::Square => Some((1080, 1080)),
        }
    }
}

/// All settings of an animation.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationConfig {
    /// The order in which words appear.
    pub style: Style,
    /// The shape of the frames.
    pub frame_size: FrameSize,
    /// Seconds until all words are there.
    pub duration: f32,
    /// Seconds for which the finished artwork stays.
    pub hold: f32,
    /// Whether the words disappear again afterwards.
    pub boomerang: bool,
    /// Whether the camera starts close to a word and pulls back during the build-up.
    pub zoom: bool,
    /// Whether the photo is shown at the start and fades out during the build-up.
    pub reveal: bool,
    /// Whether the animation starts again at its end.
    pub repeat: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            style: Style::default(),
            frame_size: FrameSize::default(),
            duration: 6.0,
            hold: 2.0,
            boomerang: false,
            zoom: false,
            reveal: false,
            repeat: true,
        }
    }
}

impl AnimationConfig {
    /// Valid build-up times, in seconds.
    pub const DURATION: RangeInclusive<f32> = 0.1..=MAX_SECONDS;
    /// Valid hold times, in seconds.
    pub const HOLD: RangeInclusive<f32> = 0.0..=MAX_SECONDS;

    /// Checks that every setting is within its valid range.
    pub fn validate(&self) -> Result<()> {
        let invalid = |name, reason| Err(Error::InvalidSetting { name, reason });

        if !Self::DURATION.contains(&self.duration) {
            invalid("duration", "must be from 0.1 to 60 seconds")
        } else if !Self::HOLD.contains(&self.hold) {
            invalid("hold", "must be from 0 to 60 seconds")
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
