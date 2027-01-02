//! The settings the user edits, in the form they are typed.

use std::sync::{Arc, LazyLock};

use wordportrait_core::{Error, Font, RenderConfig};

use crate::{photo::Photo, weights::WordWeights};

/// A font together with the name shown to the user.
#[derive(Clone)]
pub struct NamedFont {
    /// Name of the font or its file.
    pub name: String,
    /// The font.
    pub font: Arc<Font>,
}

/// The bundled font.
impl Default for NamedFont {
    fn default() -> Self {
        static BUNDLED: LazyLock<Arc<Font>> = LazyLock::new(|| Arc::new(Font::default()));

        Self { name: "DejaVu Sans Bold".to_owned(), font: Arc::clone(&BUNDLED) }
    }
}

/// Fonts are the same only if they were loaded together.
impl PartialEq for NamedFont {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.font, &other.font)
    }
}

/// Settings as shown in the panel.
#[derive(Clone, PartialEq)]
pub struct Settings {
    /// Words as typed, one per line.
    pub text: String,
    /// How often each word should appear.
    pub weights: WordWeights,
    /// All other settings. Its words and weights are not used.
    pub config: RenderConfig,
    /// The font of the words.
    pub font: NamedFont,
}

impl Default for Settings {
    fn default() -> Self {
        let config = RenderConfig::default();
        Self {
            text: config.words.join("\n"),
            weights: WordWeights::default(),
            config,
            font: NamedFont::default(),
        }
    }
}

impl Settings {
    /// The defaults for a photo, which is drawn in colour if it has any.
    pub fn default_for(photo: Option<&Photo>) -> Self {
        let mut settings = Self::default();
        if let Some(photo) = photo {
            settings.config.color_mode = photo.color_mode;
        }
        settings
    }

    /// The settings in the form the renderer needs.
    pub fn to_config(&self) -> RenderConfig {
        let words = self.text.lines().map(str::trim).filter(|word| !word.is_empty());
        let words: Vec<_> = words.map(str::to_owned).collect();

        RenderConfig { weights: self.weights.of(&words), words, ..self.config.clone() }
    }

    /// Whether both settings lead to the same artwork.
    pub fn gives_same_result(&self, other: &Self) -> bool {
        // The number of threads never changes the artwork.
        let config = |settings: &Self| RenderConfig { parallel: true, ..settings.to_config() };

        self.font == other.font && config(self) == config(other)
    }

    /// Why the words cannot be drawn, if there is a reason.
    pub fn word_problem(&self) -> Option<String> {
        let words = self.to_config().words;

        if words.is_empty() {
            return Some("Enter at least one word.".to_owned());
        }
        match words.iter().find_map(|word| self.font.font.check_support(word).err())? {
            Error::MissingGlyph(glyph) => Some(format!(
                "{} has no glyph for {glyph:?}. Remove it or choose another font.",
                self.font.name
            )),
            error => Some(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_lines_are_ignored() {
        let settings = Settings { text: " one \n\n two words\n".into(), ..Default::default() };

        assert_eq!(settings.to_config().words, ["one", "two words"]);
    }

    #[test]
    fn untouched_settings_are_the_defaults() {
        assert_eq!(Settings::default().to_config(), RenderConfig::default());
        assert!(Settings::default() == Settings::default());
    }

    #[test]
    fn only_settings_that_change_the_artwork_count() {
        let settings = Settings::default();
        let with = |change: fn(&mut Settings)| {
            let mut changed = settings.clone();
            change(&mut changed);
            changed
        };

        assert!(settings.gives_same_result(&with(|changed| changed.text.push('\n'))));
        assert!(settings.gives_same_result(&with(|changed| changed.config.parallel = false)));
        assert!(settings.gives_same_result(&with(|changed| changed.weights.is_on = true)));
        assert!(!settings.gives_same_result(&with(|changed| changed.config.detail = 3)));
    }

    #[test]
    fn word_problems_are_explained() {
        let problem = |text: &str| {
            Settings { text: text.into(), ..Default::default() }.word_problem().unwrap_or_default()
        };

        assert_eq!(problem("fine"), "");
        assert!(problem(" \n").contains("at least one word"));
        assert!(problem("ok\n🍕").contains("no glyph for '🍕'"));
    }
}
