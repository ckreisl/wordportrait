//! Reads cameras on Linux.
//!
//! Done without `cameras`, which waits forever for a camera that sends nothing, keeps it
//! occupied meanwhile, and does not tell which pictures are damaged.

use std::io::{self, ErrorKind};

use cameras::{Device, Error, Resolution};
use image::{DynamicImage, ImageFormat, RgbImage};
use v4l::{
    Format, FourCC,
    buffer::{Flags, Type},
    format::{Colorspace, Quantization},
    io::{
        mmap,
        traits::{CaptureStream, Stream as _},
    },
    video::Capture,
};

const JPEG: &[u8; 4] = b"MJPG";
const YUYV: &[u8; 4] = b"YUYV";

const BUFFERS: u32 = 4;

/// Values of Linux.
const DEVICE_BUSY: i32 = 16;
const POLLIN: i16 = 1;

/// Whether an entry sends pictures that can be shown. Most cameras have a second one without
/// pictures, and infrared cameras for signing in have the name of the normal one.
pub fn is_readable(device: &Device) -> bool {
    match v4l::Device::with_path(&device.id.0).and_then(|device| best_format(&device)) {
        Ok(format) => format.is_some(),
        // Opening it tells the user what to do.
        Err(error) => error.kind() == ErrorKind::PermissionDenied,
    }
}

/// JPEG is preferred because other pictures are too large for many connections.
fn best_format(device: &v4l::Device) -> io::Result<Option<FourCC>> {
    let formats = device.enum_formats()?;
    let has = |code: &&[u8; 4]| formats.iter().any(|format| format.fourcc.repr == **code);

    Ok([JPEG, YUYV].into_iter().find(has).map(FourCC::new))
}

/// A camera that is switched on. Dropping it switches the camera off.
pub struct Stream {
    stream: mmap::Stream<'static>,
    format: Format,
}

impl Stream {
    /// Switches the camera on.
    pub fn open(device: &Device, size: Resolution) -> Result<Self, Error> {
        let device = v4l::Device::with_path(&device.id.0).map_err(explain)?;
        let code = best_format(&device).map_err(explain)?.ok_or(Error::FormatNotSupported)?;
        let wanted = Format::new(size.width, size.height, code);
        let format = device.set_format(&wanted).map_err(explain)?;
        if format.fourcc != code {
            return Err(Error::FormatNotSupported);
        }

        let mut stream =
            mmap::Stream::with_buffers(&device, Type::VideoCapture, BUFFERS).map_err(explain)?;

        // `next` adds the first buffer itself. Drivers may hand out fewer than asked for.
        for index in 1..BUFFERS as usize {
            if stream.queue(index).is_err() {
                break;
            }
        }
        stream.start().map_err(explain)?;
        Ok(Self { stream, format })
    }

    /// Waits for the next picture, but not for long.
    pub fn next_picture(&mut self) -> Result<DynamicImage, Error> {
        // `next` must not time out, because it cannot be called again after that.
        let timeout = cameras::DEFAULT_FRAME_TIMEOUT.as_millis() as i32;
        if self.stream.handle().poll(POLLIN, timeout).map_err(explain)? == 0 {
            return Err(Error::Timeout);
        }

        let (buffer, metadata) = self.stream.next().map_err(explain)?;
        let used = buffer.len().min(metadata.bytesused as usize);
        if metadata.flags.contains(Flags::ERROR) {
            return Err(damaged("the connection lost a part of it"));
        }
        decode(&buffer[..used], &self.format)
    }
}

fn decode(bytes: &[u8], format: &Format) -> Result<DynamicImage, Error> {
    if format.fourcc.repr == *YUYV {
        return yuyv_to_rgb(bytes, format).ok_or_else(|| damaged("it is incomplete"));
    }

    image::load_from_memory_with_format(bytes, ImageFormat::Jpeg)
        .map(|picture| picture.into_rgb8().into())
        .map_err(|error| damaged(&error.to_string()))
}

/// Two pixels share their colour and take four bytes.
///
/// shortcut: `v4l` does not tell if a camera mixes sRGB colours like BT.709, which shifts them
/// slightly. Read `ycbcr_enc` once it does.
fn yuyv_to_rgb(bytes: &[u8], format: &Format) -> Option<DynamicImage> {
    let row_bytes = format.width as usize * 2;
    let stride = (format.stride as usize).max(row_bytes);
    let (black, light_scale, color_scale) = match (format.quantization, format.colorspace) {
        (Quantization::FullRange, _) | (Quantization::Default, Colorspace::JPEG) => (0.0, 1.0, 1.0),
        _ => (16.0, 255.0 / 219.0, 255.0 / 224.0),
    };
    let [red_v, green_u, green_v, blue_u] = match format.colorspace {
        Colorspace::Rec709 => [1.5748, 0.1873, 0.4681, 1.8556],
        _ => [1.402, 0.3441, 0.7141, 1.772],
    };
    let mut pixels = Vec::with_capacity(row_bytes / 2 * format.height as usize * 3);

    for row in bytes.chunks(stride).take(format.height as usize) {
        for pair in row.get(..row_bytes)?.as_chunks::<4>().0 {
            let [u, v] = [pair[1], pair[3]].map(|color| (f32::from(color) - 128.0) * color_scale);
            for light in [pair[0], pair[2]] {
                let y = (f32::from(light) - black) * light_scale;
                let rgb = [y + red_v * v, y - green_u * u - green_v * v, y + blue_u * u];
                // Converting to `u8` also limits the range.
                pixels.extend(rgb.map(|channel| channel.round() as u8));
            }
        }
    }
    RgbImage::from_raw(format.width, format.height, pixels).map(Into::into)
}

fn damaged(reason: &str) -> Error {
    Error::MjpegDecode(reason.to_owned())
}

fn explain(error: io::Error) -> Error {
    match error.kind() {
        ErrorKind::TimedOut => Error::Timeout,
        ErrorKind::PermissionDenied => Error::PermissionDenied,
        _ if error.raw_os_error() == Some(DEVICE_BUSY) => Error::DeviceInUse,
        _ => Error::Backend { platform: "linux", message: error.to_string() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uncompressed_pictures_are_converted() {
        let mut format = Format::new(2, 2, FourCC::new(YUYV));
        format.stride = 6;
        // White and black, then red twice. Rows end with two unused bytes.
        let bytes = [235, 128, 16, 128, 9, 9, 81, 90, 81, 240, 9, 9];
        let picture = decode(&bytes, &format).unwrap().to_rgb8();

        assert_eq!(picture.get_pixel(0, 0).0, [255; 3]);
        assert_eq!(picture.get_pixel(1, 0).0, [0; 3]);
        let [red, green, blue] = picture.get_pixel(1, 1).0;
        assert!(red > 250 && green < 5 && blue < 5);
        assert!(decode(&bytes[..8], &format).is_err(), "a part is missing");
    }

    #[test]
    fn colors_follow_what_the_camera_reports() {
        let first_pixel = |bytes: [u8; 4], quantization, colorspace| {
            let mut format = Format::new(2, 1, FourCC::new(YUYV));
            (format.quantization, format.colorspace) = (quantization, colorspace);
            decode(&bytes, &format).unwrap().to_rgb8().get_pixel(0, 0).0
        };
        let dark = [16, 128, 16, 128];
        let red_of_709 = [63, 102, 63, 240];

        assert_eq!(first_pixel(dark, Quantization::Default, Colorspace::SRGB), [0; 3]);
        assert_eq!(first_pixel(dark, Quantization::FullRange, Colorspace::SRGB), [16; 3]);
        assert_eq!(first_pixel(dark, Quantization::Default, Colorspace::JPEG), [16; 3]);

        let [red, green, blue] =
            first_pixel(red_of_709, Quantization::LimitedRange, Colorspace::Rec709);
        assert!(red > 250 && green < 5 && blue < 5);
    }

    #[test]
    fn a_busy_camera_is_recognised() {
        let error = io::Error::from_raw_os_error(DEVICE_BUSY);
        assert!(matches!(explain(error), Error::DeviceInUse));
    }
}
