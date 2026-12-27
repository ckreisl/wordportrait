//! One-off work on a separate thread.

use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use anyhow::{Result, anyhow};
use eframe::egui::Context;

/// Work whose result can be picked up once it is done.
pub struct Task<T>(Receiver<Result<T>>);

impl<T: Send + 'static> Task<T> {
    /// Starts the work. The window is redrawn when it ends.
    pub fn spawn(context: &Context, work: impl FnOnce() -> Result<T> + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let context = context.clone();

        thread::spawn(move || {
            // Sending fails only if nobody waits for the result any more.
            let _ = sender.send(work());
            context.request_repaint();
        });

        Self(receiver)
    }

    /// Blocks until the work has ended.
    pub fn wait(self) {
        // The result is of no use any more, and an error means that the work has stopped.
        let _ = self.0.recv();
    }
}

/// Takes the result out of `slot` if the task in it has ended.
pub fn take_finished<T>(slot: &mut Option<Task<T>>) -> Option<Result<T>> {
    let result = match slot.as_ref()?.0.try_recv() {
        Ok(result) => result,
        Err(TryRecvError::Empty) => return None,
        Err(TryRecvError::Disconnected) => Err(anyhow!("a background task stopped unexpectedly")),
    };

    *slot = None;
    Some(result)
}
