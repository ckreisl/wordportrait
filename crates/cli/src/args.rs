//! Command line arguments.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use crate::settings::Settings;

/// Rebuild an image out of words.
#[derive(Debug, Parser)]
#[command(name = "wordportrait", version)]
pub struct Args {
    /// Input image (PNG, JPEG, WebP, TIFF or BMP)
    pub input: PathBuf,

    /// Output file: .png, .jpg, .svg for a vector graphic or .gif and .mp4 for an animation; repeat the option to save several [default: <input name>_words.png in the current folder]
    #[arg(short, long)]
    pub output: Vec<PathBuf>,

    /// TOML file with settings; command line options take precedence
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Save the image after every pass into this folder
    #[arg(long, value_name = "FOLDER")]
    pub snapshots: Option<PathBuf>,

    /// Replace existing files and remove snapshots left over from a longer run
    #[arg(long)]
    pub force: bool,

    /// Print errors only
    #[arg(short, long)]
    pub quiet: bool,

    #[command(flatten)]
    pub settings: Settings,
}

impl Args {
    /// The requested output paths, or one derived from the input name.
    pub fn output_paths(&self) -> Result<Vec<PathBuf>> {
        if !self.output.is_empty() {
            return Ok(self.output.clone());
        }

        let stem = self.input.file_stem().context("the input path has no file name")?;
        let mut name = stem.to_os_string();
        name.push("_words.png");
        Ok(vec![name.into()])
    }
}
