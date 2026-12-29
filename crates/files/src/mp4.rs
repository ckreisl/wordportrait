//! Writes animations as MP4 with H.264, which every phone and browser can play.

use anyhow::Result;
use muxide::api::{MuxerBuilder, VideoCodec};
use openh264::{
    OpenH264API,
    encoder::{
        BitRate, Encoder, EncoderConfig, FrameRate, FrameType, MatrixCoefficients, QpRange,
        RateControlMode, VuiConfig,
    },
    formats::{RgbSliceU8, YUVBuffer},
};
use wordportrait_core::{Animation, Error, FrameFormat};

use crate::Progress;

/// Size and speed of the frames.
pub const FORMAT: FrameFormat = FrameFormat { longest_side: 1080, frames_per_second: 30 };

/// From 0 (best) to 51 (smallest file). Small words get blurry from about 26 on.
const QUALITY: u8 = 18;

/// Far more than needed, so that it never limits the quality.
const MAX_BITRATE: BitRate = BitRate::from_bps(20_000_000);

/// Encodes an animation unless `progress` cancels it.
pub fn write(mut animation: Animation, progress: &Progress<'_>) -> Result<Vec<u8>> {
    let (width, height) = animation.size();
    let rate = FORMAT.frames_per_second;

    let mut encoder = Encoder::with_api_config(OpenH264API::from_source(), encoder_config())?;
    let mut muxer = MuxerBuilder::new(Vec::new())
        .video(VideoCodec::H264, width, height, f64::from(rate))
        .build()?;
    let mut yuv = YUVBuffer::new(width as usize, height as usize);
    let mut number = 0;

    while let Some(frame) = animation.next() {
        yuv.read_rgb8(RgbSliceU8::new(&frame.image, (width as usize, height as usize)));

        // Some players and websites expect a constant frame rate. Repeated frames cost little.
        for _ in 0..frame.repeats {
            let encoded = encoder.encode(&yuv)?;
            let is_key = matches!(encoded.frame_type(), FrameType::IDR);
            muxer.write_video(f64::from(number) / f64::from(rate), &encoded.to_vec(), is_key)?;
            number += 1;
        }
        if progress(animation.progress()).is_break() {
            return Err(Error::Cancelled.into());
        }
    }

    muxer.finish_in_place()?;
    Ok(muxer.into_writer())
}

/// Asks for a constant quality, whatever file size it takes.
fn encoder_config() -> EncoderConfig {
    EncoderConfig::new()
        .max_frame_rate(FrameRate::from_hz(FORMAT.frames_per_second as f32))
        .skip_frames(false)
        // The only mode that keeps to the quality without printing a warning.
        .rate_control_mode(RateControlMode::Bufferbased)
        .bitrate(MAX_BITRATE)
        .qp(QpRange::new(QUALITY, QUALITY))
        // Several threads would make the file depend on the number of processor cores.
        .num_threads(1)
        // The colour conversion of `YUVBuffer` uses the coefficients of this standard.
        .vui(VuiConfig::bt709().matrix_coefficients(MatrixCoefficients::Smpte170M))
}
