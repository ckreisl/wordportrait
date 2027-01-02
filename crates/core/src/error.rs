//! Errors reported by the library.

use thiserror::Error;

/// Shorthand for results of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong while preparing or running a render.
#[derive(Debug, Error, PartialEq)]
pub enum Error {
    /// A setting is outside its valid range.
    #[error("invalid setting `{name}`: {reason}")]
    InvalidSetting {
        /// Name of the setting.
        name: &'static str,
        /// What a valid value looks like.
        reason: &'static str,
    },

    /// The font data could not be parsed.
    #[error("the font file is not a valid TTF or OTF font")]
    InvalidFont,

    /// The font cannot draw one of the requested characters.
    #[error("the font has no glyph for {0:?}")]
    MissingGlyph(char),

    /// A word consists of characters that draw nothing, such as a zero-width space.
    #[error("the word {0:?} has no visible characters")]
    InvisibleWord(String),

    /// The image has no pixels.
    #[error("the image is empty")]
    EmptyImage,

    /// The image exceeds the configured limit.
    #[error("the image has {actual:.1} megapixels, but the limit is {limit}")]
    ImageTooLarge {
        /// Size of the image in megapixels.
        actual: f64,
        /// Configured limit in megapixels.
        limit: f64,
    },

    /// The enlarged artwork would take too much memory.
    #[error(
        "the artwork would have {actual:.0} megapixels, but the limit is {limit:.0}; \
         choose a smaller scale"
    )]
    OutputTooLarge {
        /// Size of the artwork in megapixels.
        actual: f64,
        /// Largest possible size in megapixels.
        limit: f64,
    },

    /// An image side is longer than the algorithm supports.
    #[error("image sides may be at most {0} pixels long")]
    SideTooLong(usize),

    /// The observer stopped the render.
    #[error("the render was cancelled")]
    Cancelled,
}
