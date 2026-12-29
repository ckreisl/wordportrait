//! Animation settings that can come from the command line or a TOML file.

use clap::ValueEnum;
use serde::Deserialize;
use wordportrait_core::{AnimationConfig, Style};

use crate::settings::settings;

settings! { AnimationSettings {
    /// Order in which the words of a size appear in an animation [default: scatter]
    #[arg(long, help_heading = "Animation (.gif)")]
    style: StyleName,

    /// Seconds until all words are there, 0.1 to 60 [default: 6]
    #[arg(long, help_heading = "Animation (.gif)")]
    duration: f32,

    /// Seconds for which the finished artwork stays, 0 to 60 [default: 2]
    #[arg(long, help_heading = "Animation (.gif)")]
    hold: f32,

    /// Let the words disappear again, at double speed [default: false]
    #[arg(long, help_heading = "Animation (.gif)", value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    boomerang: bool,

    /// Play the animation only once [default: false]
    #[arg(long, help_heading = "Animation (.gif)", value_name = "true|false", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    no_loop: bool,
} }

impl AnimationSettings {
    /// Applies the settings on top of the defaults.
    pub fn into_config(self) -> AnimationConfig {
        let default = AnimationConfig::default();

        AnimationConfig {
            style: self.style.map_or(default.style, Into::into),
            duration: self.duration.unwrap_or(default.duration),
            hold: self.hold.unwrap_or(default.hold),
            boomerang: self.boomerang.unwrap_or(default.boomerang),
            repeat: self.no_loop.map_or(default.repeat, |no_loop| !no_loop),
        }
    }
}

/// Style as written by the user.
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StyleName {
    /// All over the image
    Scatter,
    /// From top to bottom
    Sweep,
    /// All at once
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
