//! Progress bar and snapshots.

use std::{fs, ops::ControlFlow, path::PathBuf};

use anyhow::{Context, Result, ensure};
use indicatif::{ProgressBar, ProgressStyle};
use wordportrait_core::{PassReport, RenderObserver};

/// Shows the progress of a render and optionally saves every pass.
pub struct Progress {
    bar: ProgressBar,
    snapshots: Option<PathBuf>,
    error: Option<anyhow::Error>,
}

impl Progress {
    /// Prepares the bar and the snapshot folder.
    pub fn new(quiet: bool, snapshots: Option<PathBuf>, force: bool) -> Result<Self> {
        if let Some(folder) = &snapshots {
            let context = || format!("could not use snapshot folder {}", folder.display());
            fs::create_dir_all(folder).with_context(context)?;
            let is_empty = fs::read_dir(folder).with_context(context)?.next().is_none();
            ensure!(
                force || is_empty,
                "snapshot folder {} is not empty; use --force to write into it anyway",
                folder.display()
            );
        }

        let bar = if quiet { ProgressBar::hidden() } else { ProgressBar::new(0) };
        let style = ProgressStyle::with_template("{bar:30} pass {pos}/{len}  {msg}")?;

        Ok(Self { bar: bar.with_style(style), snapshots, error: None })
    }

    /// Removes the bar and reports a snapshot that could not be saved.
    pub fn finish(&mut self) -> Result<()> {
        self.bar.finish_and_clear();
        self.error.take().map_or(Ok(()), Err)
    }

    fn save_snapshot(&self, report: &PassReport<'_>) -> Result<()> {
        let Some(folder) = &self.snapshots else {
            return Ok(());
        };

        let path = |pass: usize| folder.join(format!("pass_{pass:03}.png"));
        let target = path(report.index + 1);
        report
            .frame
            .to_image()
            .save(&target)
            .with_context(|| format!("could not write {}", target.display()))?;

        if report.index + 1 == report.total {
            // An earlier run with more passes left these behind.
            for old in (report.total + 1..).map(path).take_while(|old| old.is_file()) {
                fs::remove_file(&old)
                    .with_context(|| format!("could not remove {}", old.display()))?;
            }
        }
        Ok(())
    }
}

/// Shows how much of an animation is saved, in percent. Invisible until it is moved.
pub fn saving_bar(quiet: bool) -> Result<ProgressBar> {
    let bar = if quiet { ProgressBar::hidden() } else { ProgressBar::new(100) };
    let style = ProgressStyle::with_template("{bar:30} saving animation, {pos} %")?;

    Ok(bar.with_style(style))
}

impl RenderObserver for Progress {
    fn pass_finished(&mut self, report: &PassReport<'_>) -> ControlFlow<()> {
        self.bar.set_length(report.total as u64);
        self.bar.set_message(format!("{:.1} px, {} words", report.font_size, report.placed));
        self.bar.set_position(report.index as u64 + 1);

        match self.save_snapshot(report) {
            Ok(()) => ControlFlow::Continue(()),
            Err(error) => {
                self.error = Some(error);
                ControlFlow::Break(())
            }
        }
    }
}
