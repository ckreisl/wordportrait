//! Encodes an artwork and publishes the completed file in one step.

use std::{
    fs,
    io::{BufWriter, ErrorKind, Seek, Write},
    ops::ControlFlow,
    path::Path,
};

use anyhow::{Context, Result, ensure};
use image::{DynamicImage, ImageFormat};
use wordportrait_core::{Animation, AnimationConfig, Error, Rendered, render::with_cores, svg};

use crate::{OutputFormat, gif, mp4};

/// Receives the finished part of an animation, from 0 to 1. Returning [`ControlFlow::Break`]
/// cancels it with [`wordportrait_core::Error::Cancelled`], and no file is written.
pub type Progress<'a> = dyn Fn(f32) -> ControlFlow<()> + Sync + 'a;

/// Saves an artwork in the format given by the file extension.
///
/// `animation` matters only for animated formats. Only they take long enough to use `progress`.
/// Replaces a regular file only once its replacement is complete. Saving needs write
/// access to the parent folder. Symbolic links are rejected to avoid replacing the link.
pub fn save_artwork(
    path: &Path,
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    progress: &Progress<'_>,
) -> Result<()> {
    save(path, rendered, animation, progress, true)
}

/// Like [`save_artwork`], but fails if the destination exists, even if it appeared during encoding.
pub fn save_new_artwork(
    path: &Path,
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    progress: &Progress<'_>,
) -> Result<()> {
    save(path, rendered, animation, progress, false)
}

fn save(
    path: &Path,
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    progress: &Progress<'_>,
    replace: bool,
) -> Result<()> {
    let format = OutputFormat::from_path(path)?;
    let write = || -> Result<()> {
        if format.is_animated() {
            report(progress, 0.0)?;
        }

        // A sibling file avoids buffering a second copy and allows an atomic rename.
        let mut file = temporary_file(path)?;
        {
            let mut output = BufWriter::new(file.as_file_mut());
            encode(&mut output, format, rendered, animation, progress)?;
            output.flush()?;
        }

        // A cancellation during muxing or flushing must also leave the destination alone.
        if format.is_animated() {
            report(progress, 1.0)?;
        }
        if replace {
            file.persist(path)?;
        } else {
            file.persist_noclobber(path).map_err(|error| error.error)?;
        }
        Ok(())
    };
    write().with_context(|| format!("could not write {}", path.display()))
}

fn temporary_file(path: &Path) -> Result<tempfile::NamedTempFile> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Apply the usual umask to new files, just like File::create.
        builder.permissions(fs::Permissions::from_mode(0o666));
    }
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(meta.is_file(), "choose a regular file as the destination");
            ensure!(!meta.permissions().readonly(), "the file is read-only; choose another file");
            builder.permissions(meta.permissions());
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(builder.tempfile_in(path.parent().unwrap_or(Path::new(".")))?)
}

fn encode(
    output: &mut (impl Write + Seek + Send),
    format: OutputFormat,
    rendered: Rendered<'_>,
    animation: &AnimationConfig,
    progress: &Progress<'_>,
) -> Result<()> {
    let Rendered { artwork, config, font, .. } = rendered;
    let animate = |format| Animation::new(rendered, animation, format);

    match format {
        OutputFormat::Png => artwork.image.write_to(output, ImageFormat::Png)?,
        OutputFormat::Jpeg => {
            check_jpeg_size(&artwork.image)?;
            artwork.image.write_to(output, ImageFormat::Jpeg)?;
        }
        OutputFormat::Svg => svg::write(output, artwork, config, font)?,
        OutputFormat::Gif => with_cores(config.parallel, || {
            gif::write(output, animate(gif::FORMAT)?, config.color_mode, animation.repeat, progress)
        })?,
        OutputFormat::Mp4 => {
            with_cores(config.parallel, || mp4::write(output, animate(mp4::FORMAT)?, progress))?
        }
    }

    Ok(())
}

fn report(progress: &Progress<'_>, fraction: f32) -> Result<()> {
    if progress(fraction).is_break() {
        return Err(Error::Cancelled.into());
    }
    Ok(())
}

/// Tracks frames including repeats. Completion is reported after the file is flushed.
pub(super) struct Frames<'a> {
    progress: &'a Progress<'a>,
    count: u32,
    written: u32,
}

impl<'a> Frames<'a> {
    /// Starts counting the frames that will be written.
    pub fn new(animation: &Animation<'_>, progress: &'a Progress<'a>) -> Self {
        Self { progress, count: animation.frame_count(), written: 0 }
    }

    /// Position of the next frame, starting at zero.
    pub fn written(&self) -> u32 {
        self.written
    }

    /// Records written frames and checks for cancellation.
    pub fn advance(&mut self, frames: u32) -> Result<()> {
        self.written += frames;
        if self.written < self.count {
            report(self.progress, self.written as f32 / self.count as f32)?;
        }
        Ok(())
    }
}

fn check_jpeg_size(image: &DynamicImage) -> Result<()> {
    let longest = image.width().max(image.height());

    ensure!(
        longest <= u32::from(u16::MAX),
        "JPEG images can be at most {} pixels wide and high, but this one has {longest}; \
         save it as PNG or SVG, or choose a smaller image size",
        u16::MAX
    );
    Ok(())
}
