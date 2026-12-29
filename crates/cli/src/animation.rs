//! Animation settings that can come from the command line or a TOML file.

use clap::ValueEnum;
use serde::Deserialize;
use wordportrait_core::{AnimationConfig, FrameSize, Style};

use crate::settings::settings;

/// Groups the options in the help text.
const HEADING: &str = "Animation (.gif and .mp4)";

settings! { AnimationSettings {
    /// Order in which the words appear [default: scatter]
    #[arg(long, help_heading = HEADING)]
    style: StyleName,

    /// Shape of the animation, with the background around the artwork if needed [default: photo]
    #[arg(long, help_heading = HEADING)]
    frame_size: FrameSizeName,

    /// Seconds until all words are there, 0.1 to 60 [default: 6]
    #[arg(long, help_heading = HEADING)]
    duration: f32,

    /// Seconds for which the finished artwork stays, 0 to 60 [default: 2]
    #[arg(long, help_heading = HEADING)]
    hold: f32,

    /// Let the words disappear again, at double speed [default: false]
    #[arg(long, help_heading = HEADING, value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    boomerang: bool,

    /// Start close to a large word and pull back while the others appear; better as .mp4, since a .gif gets very large [default: false]
    #[arg(long, help_heading = HEADING, value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    zoom: bool,

    /// Start with the photo and fade it out while the words appear [default: false]
    #[arg(long, help_heading = HEADING, value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    reveal: bool,

    /// Play a .gif only once; players decide for .mp4 [default: false]
    #[arg(long, help_heading = HEADING, value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    no_loop: bool,
} }

impl AnimationSettings {
    /// Applies the settings on top of the defaults.
    pub fn into_config(self) -> AnimationConfig {
        let default = AnimationConfig::default();

        AnimationConfig {
            style: self.style.map_or(default.style, Into::into),
            frame_size: self.frame_size.map_or(default.frame_size, Into::into),
            duration: self.duration.unwrap_or(default.duration),
            hold: self.hold.unwrap_or(default.hold),
            boomerang: self.boomerang.unwrap_or(default.boomerang),
            zoom: self.zoom.unwrap_or(default.zoom),
            reveal: self.reveal.unwrap_or(default.reveal),
            repeat: self.no_loop.map_or(default.repeat, |no_loop| !no_loop),
        }
    }
}

/// Style as written by the user.
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StyleName {
    /// From large to small, all over the image
    Scatter,
    /// From top to bottom, whatever their size
    Sweep,
    /// From large to small, all words of a size at once
    Passes,
}

impl From<StyleName> for Style {
    fn from(style: StyleName) -> Self {
        match style {
            StyleName::Scatter => Self::Scatter,
            StyleName::Sweep => Self::Sweep,
            StyleName::Passes => Self::Passes,
        }
    }
}

/// Frame size as written by the user.
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameSizeName {
    /// Shaped like the photo, up to 800 pixels for .gif and 1080 for .mp4
    Photo,
    /// 1080 × 1920 pixels
    Phone,
    /// 1080 × 1350 pixels
    Portrait,
    /// 1080 × 1080 pixels
    Square,
}

impl From<FrameSizeName> for FrameSize {
    fn from(size: FrameSizeName) -> Self {
        match size {
            FrameSizeName::Photo => Self::Photo,
            FrameSizeName::Phone => Self::Phone,
            FrameSizeName::Portrait => Self::Portrait,
            FrameSizeName::Square => Self::Square,
        }
    }
}
