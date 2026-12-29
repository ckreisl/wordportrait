//! Command line interface for wordportrait.

mod animation;
mod args;
mod progress;
mod settings;
mod summary;

use std::{path::PathBuf, process::ExitCode, time::Instant};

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
    let outputs = args.output_paths()?;
    check_outputs(&args, &outputs)?;

    let from_file = args.config.as_deref().map(Settings::load).transpose()?.unwrap_or_default();
    let mut settings = args.settings.or_from_file(from_file);
    let animation = settings.animation.take().unwrap_or_default().into_config();
    animation.validate()?;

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

    for output in &outputs {
        files::save_artwork(output, &artwork, &config, &font, &animation)?;
    }

    if !args.quiet {
        if artwork.detail < config.detail {
            println!("note: detail reduced to {} because the photo is large", artwork.detail);
        }
        println!(
            "{}: {} words in {:.2} s",
            outputs.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", "),
            artwork.words.len(),
            elapsed.as_secs_f64()
        );
        summary::print_balance(&artwork, &config);
    }

    Ok(())
}

/// Finds problems with the output files before the work starts.
fn check_outputs(args: &Args, outputs: &[PathBuf]) -> Result<()> {
    let mut has_animation = false;

    for output in outputs {
        has_animation |= OutputFormat::from_path(output)?.is_animated();
        ensure!(
            args.force || !output.exists(),
            "{} already exists; use --force to replace it",
            output.display()
        );
    }

    ensure!(
        has_animation || args.settings.animation.is_none(),
        "the animation options need an animated output file; add one such as -o portrait.gif"
    );
    Ok(())
}
