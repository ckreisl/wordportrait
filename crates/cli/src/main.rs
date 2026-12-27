//! Command line interface for wordportrait.

mod args;
mod progress;
mod settings;
mod summary;

use std::{process::ExitCode, time::Instant};

use anyhow::{Result, ensure};
use clap::Parser;
use wordportrait_core::{Font, render};
use wordportrait_files::{self as files, LoadedImage, OutputFormat};

use crate::{args::Args, progress::Progress, settings::Settings};

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<()> {
    let output = args.output_path()?;
    OutputFormat::from_path(&output)?;
    ensure!(
        args.force || !output.exists(),
        "{} already exists; use --force to replace it",
        output.display()
    );

    let from_file = args.config.as_deref().map(Settings::load).transpose()?.unwrap_or_default();
    let settings = args.settings.or_from_file(from_file);

    let font = match &settings.font {
        Some(path) => files::load_font(path)?,
        None => Font::default(),
    };
    let config = settings.into_config();
    config.validate()?;

    let LoadedImage { image, warning } = files::load_image(&args.input)?;
    if let Some(warning) = warning.filter(|_| !args.quiet) {
        eprintln!("warning: {warning}");
    }

    let mut progress = Progress::new(args.quiet, args.snapshots, args.force)?;

    let start = Instant::now();
    let result = render(&image, &config, &font, &mut progress);
    progress.finish()?;
    let artwork = result?;
    let elapsed = start.elapsed();

    files::save_artwork(&output, &artwork, &config, &font)?;

    if !args.quiet {
        if artwork.detail < config.detail {
            println!("note: detail reduced to {} because the photo is large", artwork.detail);
        }
        println!(
            "{}: {} words in {:.2} s",
            output.display(),
            artwork.words.len(),
            elapsed.as_secs_f64()
        );
        summary::print_balance(&artwork, &config);
    }

    Ok(())
}
