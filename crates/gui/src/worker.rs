//! Renders on a background thread and reports progress.

use std::{
    ops::ControlFlow,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use eframe::egui::ColorImage;
use image::DynamicImage;
use wordportrait_core::{
    Artwork, Error, Font, Frame, PassReport, RenderConfig, RenderObserver, Rendered, render,
};

use crate::preview::{FINAL_SIDE, to_texture_image};

/// Longest side of the preview while rendering. Small enough to stay fluid.
const LIVE_SIDE: usize = 1024;

/// Shortest time between two previews.
const FRAME_INTERVAL: Duration = Duration::from_millis(33);

/// The render continues for this many times as long as the last preview took.
/// Previews of large images would otherwise take longer than the render itself.
const RENDER_SHARE: u32 = 4;

/// Everything needed for a render.
#[derive(Clone)]
pub struct Job {
    /// The photo.
    pub photo: Arc<DynamicImage>,
    /// The settings.
    pub config: RenderConfig,
    /// The font.
    pub font: Arc<Font>,
}

/// A finished render, together with what it was made from.
pub struct Finished {
    /// The artwork.
    pub artwork: Artwork,
    /// The job it belongs to.
    pub job: Job,
    /// How long it took.
    pub elapsed: Duration,
}

impl Finished {
    /// Borrows the artwork with the exact settings, font and photo used for this render.
    pub fn rendered(&self) -> Rendered<'_> {
        let Job { photo, config, font } = &self.job;
        Rendered { artwork: &self.artwork, photo, config, font }
    }
}

/// News about the current render.
pub enum Update {
    /// Some passes are done.
    Progress {
        /// The image so far.
        preview: ColorImage,
        /// Completed part, from 0 to 1.
        fraction: f32,
    },
    /// The render is complete.
    Finished {
        /// The final image.
        preview: ColorImage,
        /// The result.
        result: Arc<Finished>,
    },
    /// The render could not run.
    Failed(Error),
}

/// Runs one render at a time. Starting a new one cancels the previous one.
pub struct Worker {
    jobs: Sender<(u64, Job)>,
    updates: Receiver<(u64, Update)>,
    current: Arc<AtomicU64>,
}

impl Worker {
    /// Starts the thread. `notify` is called whenever there is an update.
    pub fn new(notify: impl Fn() + Send + 'static) -> Self {
        let (jobs, job_receiver) = mpsc::channel();
        let (update_sender, updates) = mpsc::channel();
        let current = Arc::new(AtomicU64::new(0));

        let reporter = Reporter {
            id: 0,
            current: Arc::clone(&current),
            updates: update_sender,
            notify: Box::new(notify),
            next_frame: Instant::now() + FRAME_INTERVAL,
        };
        thread::spawn(move || run(&job_receiver, reporter));

        Self { jobs, updates, current }
    }

    /// Starts a render and cancels the one that is running.
    pub fn start(&self, job: Job) {
        let id = self.current.fetch_add(1, Ordering::Relaxed) + 1;
        self.jobs.send((id, job)).expect("the worker runs as long as it can receive jobs");
    }

    /// Cancels the render that is running. Nothing more is reported about it.
    pub fn cancel(&self) {
        self.current.fetch_add(1, Ordering::Relaxed);
    }

    /// Next update of the most recent render, if there is one.
    pub fn poll(&self) -> Option<Update> {
        let current = self.current.load(Ordering::Relaxed);

        self.updates.try_iter().find(|&(id, _)| id == current).map(|(_, update)| update)
    }
}

/// Cancels the render, so that closing the window ends the thread soon.
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn run(jobs: &Receiver<(u64, Job)>, mut reporter: Reporter) {
    while let Ok(next) = jobs.recv() {
        // Only the newest job matters.
        let (id, job) = jobs.try_iter().last().unwrap_or(next);
        reporter.id = id;

        let start = Instant::now();
        match render(&job.photo, &job.config, &job.font, &mut reporter) {
            Ok(artwork) => {
                let preview = final_preview(&artwork, &job.config);
                let result = Arc::new(Finished { artwork, job, elapsed: start.elapsed() });
                reporter.send(Update::Finished { preview, result });
            }
            Err(Error::Cancelled) => {}
            Err(error) => reporter.send(Update::Failed(error)),
        }
    }
}

fn final_preview(artwork: &Artwork, config: &RenderConfig) -> ColorImage {
    let frame = Frame {
        width: artwork.image.width() as usize,
        height: artwork.image.height() as usize,
        color_mode: config.color_mode,
        bytes: artwork.image.as_bytes(),
    };

    to_texture_image(&frame, FINAL_SIDE)
}

/// Forwards the progress of one render.
struct Reporter {
    id: u64,
    current: Arc<AtomicU64>,
    updates: Sender<(u64, Update)>,
    notify: Box<dyn Fn() + Send>,
    next_frame: Instant,
}

impl Reporter {
    fn send(&self, update: Update) {
        // Sending fails only while the application closes.
        let _ = self.updates.send((self.id, update));
        (self.notify)();
    }
}

impl RenderObserver for Reporter {
    fn pass_finished(&mut self, report: &PassReport<'_>) -> ControlFlow<()> {
        if self.current.load(Ordering::Relaxed) != self.id {
            return ControlFlow::Break(());
        }

        let start = Instant::now();
        if start >= self.next_frame {
            self.send(Update::Progress {
                preview: to_texture_image(&report.frame, LIVE_SIDE),
                fraction: (report.index + 1) as f32 / report.total as f32,
            });
            self.next_frame = Instant::now() + FRAME_INTERVAL.max(start.elapsed() * RENDER_SHARE);
        }

        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use image::GrayImage;

    use super::*;

    fn job(word: &str) -> Job {
        Job {
            photo: Arc::new(GrayImage::from_pixel(400, 300, image::Luma([180])).into()),
            config: RenderConfig { words: vec![word.to_owned()], ..Default::default() },
            font: Arc::new(Font::default()),
        }
    }

    fn wait_for_end(worker: &Worker) -> Update {
        let deadline = Instant::now() + Duration::from_secs(30);

        while Instant::now() < deadline {
            match worker.poll() {
                Some(Update::Progress { .. }) => {}
                Some(update) => return update,
                None => thread::sleep(Duration::from_millis(2)),
            }
        }
        panic!("the render did not end");
    }

    #[test]
    fn only_the_newest_job_is_reported() {
        let worker = Worker::new(|| {});
        for word in ["one", "two", "three"] {
            worker.start(job(word));
        }

        let Update::Finished { result, preview } = wait_for_end(&worker) else {
            panic!("the render should succeed");
        };
        assert_eq!(result.job.config.words, ["three"]);
        assert_eq!(preview.resolution(), [800, 600]);

        thread::sleep(Duration::from_millis(50));
        assert!(worker.poll().is_none(), "older jobs stay silent");
    }

    #[test]
    fn cancelled_jobs_stay_silent() {
        let worker = Worker::new(|| {});
        worker.start(job("one"));
        worker.cancel();

        thread::sleep(Duration::from_millis(100));
        assert!(worker.poll().is_none());
    }

    #[test]
    fn problems_are_reported() {
        let worker = Worker::new(|| {});
        worker.start(job(" "));

        assert!(matches!(wait_for_end(&worker), Update::Failed(Error::InvalidSetting { .. })));
    }
}
