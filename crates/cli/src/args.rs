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

    /// Output file: .png, .jpg or .svg for a vector graphic [default: <input name>_words.png in the current folder]
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// TOML file with settings; command line options take precedence
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Save the image after every pass into this folder
    #[arg(long, value_name = "FOLDER")]
    pub snapshots: Option<PathBuf>,

    /// Replace existing files
    #[arg(long)]
    pub force: bool,

    /// Print errors only
    #[arg(short, long)]
    pub quiet: bool,

    #[command(flatten)]
    pub settings: Settings,
}

impl Args {
    /// The requested output path, or one derived from the input name.
    pub fn output_path(&self) -> Result<PathBuf> {
        if let Some(path) = &self.output {
            return Ok(path.clone());
        }

        let stem = self.input.file_stem().context("the input path has no file name")?;
        let mut name = stem.to_os_string();
        name.push("_words.png");
        Ok(name.into())
    }
}
