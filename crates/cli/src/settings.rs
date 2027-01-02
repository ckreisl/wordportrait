//! Render settings that can come from the command line or a TOML file.

use std::{
    fs,
    path::{Path, PathBuf},
    str::FromStr,
};

use anyhow::{Context, Result};
use clap::ValueEnum;
use serde::Deserialize;
use wordportrait_core::{ColorMode, RenderConfig};

use crate::animation::AnimationSettings;

/// Declares every setting once, together with the code that merges them.
macro_rules! settings {
    ($group:ident { $($(#[$attribute:meta])* $name:ident: $type:ty,)* }) => {
        /// Settings as given by the user; `None` means "not given".
        #[derive(Debug, Default, clap::Args, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $group {
            $($(#[$attribute])* pub $name: Option<$type>,)*
        }

        impl $group {
            /// Fills settings that were not given with those of `fallback`.
            pub fn or(self, fallback: Self) -> Self {
                Self { $($name: self.$name.or(fallback.$name),)* }
            }
        }
    };
}
pub(crate) use settings;

settings! { Settings {
    /// Word or phrase; repeat the option to use several in rotation [default: Genius]
    #[arg(short, long)]
    text: Vec<String>,

    /// How often each word appears, in the order of the words, such as 70,30 [default: off, short words appear more often]
    #[arg(short, long, value_delimiter = ',')]
    weights: Vec<f32>,

    /// TTF or OTF font file [default: DejaVu Sans Bold]
    #[arg(short, long)]
    font: PathBuf,

    /// Draw in shades of grey or in color [default: color if the photo has any, else grey]
    #[arg(short, long)]
    mode: Mode,

    /// Color behind the words, as RRGGBB [default: 000000]
    #[arg(short, long)]
    background: HexColor,

    /// How finely the words follow the photo, 1 to 8; higher is sharper but slower, large photos may get less [default: 2]
    #[arg(short, long)]
    detail: u32,

    /// Font size of the largest words, as a fraction of the image height; higher makes them stand out [default: 0.03]
    #[arg(long)]
    start_size: f32,

    /// Font size of the smallest words, in pixels of the photo enlarged by the detail; lower fills smaller gaps [default: 4]
    #[arg(long)]
    min_size: f32,

    /// How much the words shrink from one size to the next, as a fraction; lower fills gaps better but is slower [default: 0.07]
    #[arg(long)]
    shrink: f32,

    /// How uneven the photo may be under the largest words, from 1 for plain areas to 10000 for almost any; higher places more of them, also across edges [default: 35]
    #[arg(long)]
    evenness_start: f32,

    /// The same for the smallest words; higher fills busy areas but softens edges [default: 550]
    #[arg(long)]
    evenness_end: f32,

    /// How much an area must differ from the background to get a word, 0 to 255; lower fills faint areas too [default: 13]
    #[arg(long)]
    min_contrast: u8,

    /// Make up for the gaps between letters with stronger colors, 0 to 1 [default: 0]
    #[arg(long)]
    brighten: f32,

    /// Image size as a multiple of the photo size, 1 to 8 and up to 400 megapixels [default: same as detail]
    #[arg(short, long)]
    scale: u32,

    /// Largest accepted input image in megapixels [default: 25]
    #[arg(long)]
    max_megapixels: f64,

    /// Use all processor cores; never changes the result [default: true]
    #[arg(short, long, value_name = "true|false")]
    parallel: bool,

    /// Settings for GIF and MP4 output.
    #[command(flatten)]
    animation: AnimationSettings,
} }

impl Settings {
    /// Reads a TOML file. A relative font path starts at the file's folder.
    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("could not read {}", path.display()))?;
        let mut settings: Self = toml::from_str(&text)
            .with_context(|| format!("invalid settings in {}", path.display()))?;

        if let (Some(font), Some(folder)) = (&mut settings.font, path.parent()) {
            *font = folder.join(&font);
        }

        Ok(settings)
    }

    /// Takes everything that was not given from the settings of a file.
    ///
    /// Weights belong to the words next to them, so new words leave those of the file behind.
    pub fn or_from_file(self, file: Self) -> Self {
        let weights = file.weights.filter(|_| self.text.is_none());
        let animation = match (self.animation, file.animation) {
            (Some(flags), Some(file)) => Some(flags.or(file)),
            (flags, file) => flags.or(file),
        };

        Self { animation, ..self }.or(Self { weights, animation: None, ..file })
    }

    /// Applies the settings on top of the defaults.
    pub fn into_config(self) -> RenderConfig {
        let default = RenderConfig::default();

        RenderConfig {
            words: self.text.unwrap_or(default.words),
            weights: self.weights.or(default.weights),
            color_mode: self.mode.map_or(default.color_mode, Into::into),
            background: self.background.map_or(default.background, |color| color.0),
            detail: self.detail.unwrap_or(default.detail),
            start_size: self.start_size.unwrap_or(default.start_size),
            min_size: self.min_size.unwrap_or(default.min_size),
            shrink: self.shrink.unwrap_or(default.shrink),
            evenness_start: self.evenness_start.unwrap_or(default.evenness_start),
            evenness_end: self.evenness_end.unwrap_or(default.evenness_end),
            min_contrast: self.min_contrast.unwrap_or(default.min_contrast),
            brighten: self.brighten.unwrap_or(default.brighten),
            scale: self.scale.or(default.scale),
            max_megapixels: self.max_megapixels.unwrap_or(default.max_megapixels),
            parallel: self.parallel.unwrap_or(default.parallel),
        }
    }
}

/// Color mode as written by the user.
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Grey,
    Color,
}

impl From<Mode> for ColorMode {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Grey => Self::Grey,
            Mode::Color => Self::Color,
        }
    }
}

/// An RGB color written as `RRGGBB`, optionally with a leading `#`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct HexColor([u8; 3]);

impl FromStr for HexColor {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let digits = text.strip_prefix('#').unwrap_or(text);
        let is_valid = digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit());

        match u32::from_str_radix(digits, 16) {
            Ok(value) if is_valid => {
                let [_, r, g, b] = value.to_be_bytes();
                Ok(Self([r, g, b]))
            }
            _ => Err(format!("{text:?} is not a color like ff8800")),
        }
    }
}

impl TryFrom<String> for HexColor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

#[cfg(test)]
mod tests {
    use wordportrait_core::AnimationConfig;

    use super::*;

    #[test]
    fn colors_are_parsed() {
        assert_eq!("#ff8001".parse(), Ok(HexColor([255, 128, 1])));
        assert_eq!("000010".parse(), Ok(HexColor([0, 0, 16])));

        for invalid in ["", "fff", "+12345", "ff80zz", "ff800000"] {
            assert!(invalid.parse::<HexColor>().is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn the_example_file_shows_the_defaults() {
        let example = include_str!("../../../examples/settings.toml");
        let mut settings: Settings = toml::from_str(example).unwrap();
        let animation = settings.animation.take().unwrap();

        assert_eq!(animation.into_config(), AnimationConfig::default());
        assert_eq!(settings.into_config(), RenderConfig::default());
    }

    #[test]
    fn weights_stay_with_their_words() {
        let file = || toml::from_str("text = ['a', 'b']\nweights = [70, 2.5]").unwrap();
        let weights = |flags: Settings| flags.or_from_file(file()).into_config().weights;

        let new_words = Settings { text: Some(vec!["c".into()]), ..Default::default() };
        let new_weights = Settings { weights: Some(vec![1.0, 9.0]), ..Default::default() };

        assert_eq!(weights(Settings::default()), Some(vec![70.0, 2.5]));
        assert_eq!(weights(new_words), None);
        assert_eq!(weights(new_weights), Some(vec![1.0, 9.0]));
    }

    #[test]
    fn animation_settings_are_merged_one_by_one() {
        let animation = AnimationSettings { hold: Some(1.0), ..Default::default() };
        let flags = Settings { animation: Some(animation), ..Default::default() };
        let file = toml::from_str("[animation]\nhold = 5.0\nboomerang = true").unwrap();
        let merged = flags.or_from_file(file).animation.unwrap().into_config();

        assert_eq!((merged.hold, merged.boomerang), (1.0, true));
    }

    #[test]
    fn earlier_settings_win() {
        let flags = Settings { scale: Some(2), ..Default::default() };
        let file = Settings { scale: Some(3), min_contrast: Some(20), ..Default::default() };
        let config = flags.or(file).into_config();

        assert_eq!((config.scale, config.min_contrast), (Some(2), 20));
        assert_eq!(config.shrink, RenderConfig::default().shrink);
    }
}
