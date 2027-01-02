//! Reads pictures from the cameras of the computer.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod other;

use std::{
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Error, Result, anyhow};
use cameras::{Device, Resolution};
use eframe::egui::Context;
use image::DynamicImage;

#[cfg(target_os = "linux")]
use self::linux::Stream;
#[cfg(not(target_os = "linux"))]
use self::other::Stream;

/// What a camera sent, or nothing if it only took its time.
pub type Received = Result<Option<DynamicImage>>;

/// What cameras are asked for. They choose the closest size they have. The second one is for
/// connections that are too slow for the first, which loses or damages the pictures.
const SIZES: [Resolution; 2] =
    [Resolution { width: 1280, height: 720 }, Resolution { width: 640, height: 480 }];

/// How long a camera may send nothing.
const PATIENCE: Duration = Duration::from_secs(5);

/// How long to wait for a camera that is just being closed.
const PATIENCE_IF_BUSY: Duration = Duration::from_secs(3);

/// How many damaged pictures are accepted, which are two seconds if there are no others.
const MAX_DAMAGED: u32 = 60;

/// How many damaged pictures a good one makes up for.
const GOOD_PICTURE: u32 = 10;

/// Lists the connected cameras. macOS asks the user for permission here.
pub fn find() -> Result<Vec<Device>> {
    #[cfg(target_os = "macos")]
    other::check_system()?;

    let devices = cameras::devices()?;

    // Linux lists them in any order.
    #[cfg(target_os = "linux")]
    let devices = {
        let mut devices = devices;
        devices.retain(linux::is_readable);
        devices.sort_by(|a, b| a.id.0.cmp(&b.id.0));
        devices
    };
    Ok(devices)
}

/// Switches a camera on and returns what it sees, until the receiver is dropped.
pub fn start(context: &Context, device: Device) -> Receiver<Received> {
    // One picture is enough, as older ones are of no use.
    let (sender, receiver) = mpsc::sync_channel(1);
    let context = context.clone();

    thread::spawn(move || {
        if let Err(error) = at_best_size(|size| stream(&device, size, &sender, &context)) {
            // Sending fails only if nobody waits for pictures any more.
            let _ = sender.send(Err(error));
        }
        drop(sender);
        context.request_repaint();
    });

    receiver
}

/// Tries the next size if hardly any pictures of one arrive.
fn at_best_size(mut stream: impl FnMut(Resolution) -> Result<()>) -> Result<()> {
    let mut result = Ok(());

    for size in SIZES {
        result = stream(size);
        let error = result.as_ref().err().and_then(|error| error.downcast_ref());
        if !matches!(error, Some(cameras::Error::MjpegDecode(_) | cameras::Error::Timeout)) {
            break;
        }
    }
    result
}

/// Sends pictures until the receiver is dropped or the camera fails.
fn stream(
    device: &Device,
    resolution: Resolution,
    pictures: &SyncSender<Received>,
    context: &Context,
) -> Result<()> {
    let Some(mut camera) = open_when_free(pictures, || Stream::open(device, resolution))? else {
        return Ok(());
    };
    let mut last = Instant::now();
    let mut damaged = 0;

    loop {
        let picture = match camera.next_picture() {
            Ok(picture) => {
                last = Instant::now();
                damaged = u32::saturating_sub(damaged, GOOD_PICTURE);
                Some(picture)
            }
            Err(cameras::Error::Timeout) if last.elapsed() < PATIENCE => None,
            Err(cameras::Error::MjpegDecode(_)) if damaged < MAX_DAMAGED => {
                damaged += 1;
                None
            }
            Err(error) => return Err(error.into()),
        };

        // Sent even without a picture, to notice when the dialog is closed.
        if let Err(TrySendError::Disconnected(_)) = pictures.try_send(Ok(picture)) {
            return Ok(());
        }
        context.request_repaint();
    }
}

/// Opens a camera, or returns nothing if the dialog is closed before that.
fn open_when_free<T>(
    pictures: &SyncSender<Received>,
    mut open: impl FnMut() -> Result<T, cameras::Error>,
) -> Result<Option<T>> {
    let start = Instant::now();

    loop {
        if let Err(TrySendError::Disconnected(_)) = pictures.try_send(Ok(None)) {
            return Ok(None);
        }
        match open() {
            Err(cameras::Error::DeviceInUse) if start.elapsed() < PATIENCE_IF_BUSY => {
                thread::sleep(Duration::from_millis(100));
            }
            result => return result.map(Some).map_err(explain_opening),
        }
    }
}

/// Windows lists cameras but does not open them for programs on a network drive. Its message
/// is translated and does not tell why, so the advice is added to all of them.
fn explain_opening(error: cameras::Error) -> Error {
    match error {
        cameras::Error::Backend { platform: "windows", message } => anyhow!(
            "{message}\nIf this program is on a network drive, copy it to this computer and \
             start it there. Otherwise, close other programs that use the camera, and allow \
             desktop apps to use it in the privacy settings of Windows."
        ),
        error => error.into(),
    }
}

/// Describes an error to the user.
pub fn explain(error: &Error) -> String {
    let text = match error.downcast_ref() {
        Some(cameras::Error::PermissionDenied) if cfg!(target_os = "linux") => {
            "Access to the camera was denied. Add your user to the group \"video\" and sign in again."
        }
        Some(cameras::Error::PermissionDenied) => {
            "Access to the camera was denied. Allow it in the settings of your system."
        }
        Some(cameras::Error::DeviceInUse) => {
            "Another program uses the camera. Close it and choose the camera again."
        }
        Some(cameras::Error::Timeout | cameras::Error::StreamEnded) => {
            "The camera sends no pictures. Check its cable, then choose it again."
        }
        Some(cameras::Error::MjpegDecode(_)) => {
            "The pictures of the camera arrive damaged. Try another USB port or cable."
        }
        Some(cameras::Error::FormatNotSupported) => {
            "The pictures of this camera cannot be read. Choose another camera."
        }
        _ => return format!("The camera cannot be used: {error}"),
    };
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_damaged_pictures_lead_to_a_smaller_size() {
        let widths = |error: cameras::Error| {
            let mut widths = Vec::new();
            let result = at_best_size(|size| {
                widths.push(size.width);
                if size.width == 640 { Ok(()) } else { Err(error.clone().into()) }
            });
            (widths, result.is_ok())
        };

        assert_eq!(widths(cameras::Error::MjpegDecode(String::new())), (vec![1280, 640], true));
        assert_eq!(widths(cameras::Error::Timeout), (vec![1280, 640], true));
        assert_eq!(widths(cameras::Error::DeviceInUse), (vec![1280], false));
    }

    #[test]
    fn network_drives_are_mentioned_only_on_windows() {
        let explain = |platform| {
            let message = "Element not found.".to_owned();
            explain(&explain_opening(cameras::Error::Backend { platform, message }))
        };

        assert!(explain("windows").contains("Element not found.\nIf this program is on a network"));
        assert!(!explain("linux").contains("network"));
        assert!(
            super::explain(&explain_opening(cameras::Error::PermissionDenied)).contains("denied")
        );
    }

    #[test]
    fn a_closed_dialog_keeps_a_busy_camera_off() {
        let (sender, receiver) = mpsc::sync_channel(1);
        let mut receiver = Some(receiver);
        let mut attempts = 0;
        let opened = open_when_free(&sender, || {
            attempts += 1;
            receiver.take().map_or(Ok(()), |_| Err(cameras::Error::DeviceInUse))
        });

        assert!(opened.unwrap().is_none());
        assert_eq!(attempts, 1, "the second one would switch the camera on");
    }

    #[test]
    fn a_busy_camera_is_tried_again() {
        let (sender, _receiver) = mpsc::sync_channel(1);
        let mut is_busy = true;
        let opened = open_when_free(&sender, || {
            if std::mem::take(&mut is_busy) { Err(cameras::Error::DeviceInUse) } else { Ok(7) }
        });

        assert_eq!(opened.unwrap(), Some(7));
    }
}
