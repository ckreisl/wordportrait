//! Command line interface for wordportrait.

mod animation;
mod args;
mod progress;
mod settings;
mod summary;

use std::{
    io,
    ops::ControlFlow,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Instant,
};

use anyhow::{Result, bail, ensure};
use clap::Parser;
use wordportrait_core::{AnimationConfig, ColorMode, Font, Rendered, render};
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
    let has_mode = settings.mode.is_some();
    let mut config = settings.into_config();
    config.validate()?;

    let LoadedImage { image, warning } = files::load_image(&args.input, config.max_megapixels)?;
    if let Some(warning) = warning.filter(|_| !args.quiet) {
        eprintln!("warning: {warning}");
    }
    if !has_mode {
        config.color_mode = ColorMode::of(&image);
    }

    let mut progress = Progress::new(args.quiet, args.snapshots, args.force)?;

    let start = Instant::now();
    let result = render(&image, &config, &font, &mut progress);
    progress.finish()?;
    let artwork = result?;
    let elapsed = start.elapsed();

    let rendered = Rendered { artwork: &artwork, photo: &image, config: &config, font: &font };
    save_all(&outputs, rendered, &animation, args.force, args.quiet)?;

    if !args.quiet {
        summary::print(&outputs, &artwork, &config, elapsed);
    }

    Ok(())
}

fn save_all(
    outputs: &[PathBuf],
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    force: bool,
    quiet: bool,
) -> Result<()> {
    let save = if force { files::save_artwork } else { files::save_new_artwork };
    let bar = progress::saving_bar(quiet)?;
    let show = |part: f32| {
        bar.set_position((part * 100.0) as u64);
        ControlFlow::Continue(())
    };

    for output in outputs {
        let result = save(output, rendered, animation, &show);
        if let Err(error) = &result
            && let Some(cause) = error.downcast_ref::<io::Error>()
            && cause.kind() == io::ErrorKind::AlreadyExists
        {
            bail!(already_exists(output));
        }
        result?;
    }
    bar.finish_and_clear();
    Ok(())
}

fn already_exists(output: &Path) -> String {
    format!("{} already exists; use --force to replace it", output.display())
}

/// Finds problems with the output files before the work starts.
fn check_outputs(args: &Args, outputs: &[PathBuf]) -> Result<()> {
    let mut has_animation = false;

    for output in outputs {
        has_animation |= OutputFormat::from_path(output)?.is_animated();

        // A plain file name has an empty parent.
        let folder = output.parent().filter(|folder| !folder.as_os_str().is_empty());
        if let Some(folder) = folder {
            let will_create = args.snapshots.as_ref().is_some_and(|path| path.starts_with(folder));
            ensure!(
                folder.is_dir() || will_create,
                "the folder {} does not exist or is not a directory; choose an existing folder",
                folder.display()
            );
        }
        ensure!(args.force || !output.exists(), already_exists(output));
    }

    ensure!(
        has_animation || args.settings.animation.is_none(),
        "the animation options need an animated output file; add one such as -o portrait.gif"
    );
    Ok(())
}
