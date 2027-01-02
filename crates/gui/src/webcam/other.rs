//! Reads cameras on Windows and macOS.

use std::{sync::mpsc, thread, time::Duration};

use cameras::{Device, Error, PixelFormat, Resolution, StreamConfig};
use image::{DynamicImage, RgbImage};

/// How long switching a camera off may take.
const PATIENCE_TO_CLOSE: Duration = Duration::from_secs(1);

/// A camera that is switched on. Dropping it switches the camera off.
pub struct Stream(Option<cameras::Camera>);

impl Stream {
    /// Switches the camera on.
    pub fn open(device: &Device, resolution: Resolution) -> Result<Self, Error> {
        let config = StreamConfig { resolution, framerate: 30, pixel_format: PixelFormat::Bgra8 };

        cameras::open(device, config).map(|camera| Self(Some(camera)))
    }

    /// Waits for the next picture, but not for long.
    pub fn next_picture(&mut self) -> Result<DynamicImage, Error> {
        let camera = self.0.as_ref().ok_or(Error::StreamEnded)?;
        let frame = cameras::next_frame(camera, cameras::DEFAULT_FRAME_TIMEOUT)?;
        let pixels = cameras::to_rgb8(&frame)?;

        RgbImage::from_raw(frame.width, frame.height, pixels)
            .map(DynamicImage::ImageRgb8)
            .ok_or_else(|| Error::MjpegDecode("the picture is incomplete".to_owned()))
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        drop_in_time(self.0.take(), PATIENCE_TO_CLOSE);
    }
}

/// Drops `value`, but leaves that to another thread if it takes too long.
///
/// shortcut: on Windows, a camera that sends nothing stays occupied until it does or the program
/// ends. Only `cameras` can interrupt it.
fn drop_in_time<T: Send + 'static>(value: T, patience: Duration) {
    let (sender, receiver) = mpsc::channel::<()>();

    thread::spawn(move || {
        drop(value);
        drop(sender);
    });
    // Ends with an error either way, as nothing is sent.
    let _ = receiver.recv_timeout(patience);
}

/// Fails on systems without the camera functions that `cameras` needs, see `build.rs`.
#[cfg(target_os = "macos")]
pub fn check_system() -> anyhow::Result<()> {
    let output = std::process::Command::new("/usr/bin/sw_vers").arg("-productVersion").output()?;
    let version = String::from_utf8_lossy(&output.stdout);
    let major = version.split('.').next().and_then(|major| major.trim().parse::<u32>().ok());

    anyhow::ensure!(
        major.is_some_and(|major| major >= 14),
        "this needs macOS 14 or newer. You can still open a photo from a file."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    struct Stuck;

    impl Drop for Stuck {
        fn drop(&mut self) {
            thread::sleep(Duration::from_secs(5));
        }
    }

    #[test]
    fn a_stuck_camera_does_not_block() {
        let start = Instant::now();
        drop_in_time(Stuck, Duration::from_millis(50));

        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
