//! Rebuilds an image out of words.
//!
//! Words are placed from large to small. In every pass, [`search`] finds all
//! boxes that are still free and evenly coloured, [`layout`] picks from them in
//! reading order, and [`canvas`] draws the result.
//!
//! [`Animation`] shows afterwards how the image builds up.
//!
//! [`render()`] is the entry point; everything else is a building block.

pub mod animation;
pub mod animation_config;
mod backdrop;
pub mod bands;
pub mod bitmap;
mod camera;
pub mod canvas;
mod color_mode;
pub mod config;
mod engine;
pub mod error;
pub mod layout;
mod limits;
pub mod raster;
pub mod render;
mod scene;
pub mod search;
pub mod svg;
pub mod text;
mod timeline;
pub mod tone;
mod turns;
pub mod window;

pub use animation::{Animation, AnimationFrame, FrameFormat};
pub use animation_config::{AnimationConfig, FrameSize, Style};
pub use color_mode::ColorMode;
pub use config::{MAX_DETAIL, RenderConfig};
pub use error::{Error, Result};
pub use render::{Artwork, Frame, PassReport, PlacedWord, RenderObserver, Rendered, render};
pub use text::Font;
