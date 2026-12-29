//! Writes animations as MP4 with H.264, which every phone and browser can play.

use anyhow::{Result, bail};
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

/// Best and worst quality, on a scale from 0 (best) to 51.
///
/// Growing portraits always get the best. Only a moving camera changes so much at once that
/// it reaches the highest bitrate, and the picture is sharp again as soon as it rests.
const QUALITY: QpRange = QpRange::new(18, 51);

/// Phones play up to 20 megabits per second at this frame size. Repeated attempts can
/// exceed the value given here for a moment.
const MAX_BITRATE: BitRate = BitRate::from_bps(12_000_000);

/// How often a frame is given to the encoder before giving up.
const MAX_ATTEMPTS: usize = 30;

/// Encodes an animation unless `progress` cancels it.
pub fn write(animation: Animation<'_>, progress: &Progress<'_>) -> Result<Vec<u8>> {
    let (width, height) = animation.size();
    let rate = FORMAT.frames_per_second;

    let mut encoder = Encoder::with_api_config(OpenH264API::from_source(), encoder_config())?;
    let mut muxer = MuxerBuilder::new(Vec::new())
        .video(VideoCodec::H264, width, height, f64::from(rate))
        .build()?;
    let mut yuv = YUVBuffer::new(width as usize, height as usize);
    let count = animation.frame_count();
    let mut number = 0;

    for frame in animation {
        yuv.read_rgb8(RgbSliceU8::new(&frame.image, (width as usize, height as usize)));

        // Some players and websites expect a constant frame rate. Repeated frames cost little.
        for _ in 0..frame.repeats {
            let (data, is_key) = encode(&mut encoder, &yuv)?;
            muxer.write_video(f64::from(number) / f64::from(rate), &data, is_key)?;
            number += 1;

            if progress(number as f32 / count as f32).is_break() {
                return Err(Error::Cancelled.into());
            }
        }
    }

    muxer.finish_in_place()?;
    Ok(muxer.into_writer())
}

/// Encodes a frame and tells whether it can be shown without the ones before.
fn encode(encoder: &mut Encoder, frame: &YUVBuffer) -> Result<(Vec<u8>, bool)> {
    // To keep to the bitrate, the encoder skips frames, which would look like stuttering.
    // It has saved enough for the frame after one or a few more attempts.
    for _ in 0..MAX_ATTEMPTS {
        let encoded = encoder.encode(frame)?;
        let data = encoded.to_vec();

        if !data.is_empty() {
            return Ok((data, encoded.frame_type() == FrameType::IDR));
        }
    }

    bail!("the video encoder skipped a frame")
}

fn encoder_config() -> EncoderConfig {
    EncoderConfig::new()
        .max_frame_rate(FrameRate::from_hz(FORMAT.frames_per_second as f32))
        .rate_control_mode(RateControlMode::Quality)
        // The encoder respects the bitrate only if it may also skip frames.
        .skip_frames(true)
        .bitrate(MAX_BITRATE)
        .qp(QUALITY)
        // Several threads would make the file depend on the number of processor cores.
        .num_threads(1)
        // The colour conversion of `YUVBuffer` uses the coefficients of this standard.
        .vui(VuiConfig::bt709().matrix_coefficients(MatrixCoefficients::Smpte170M))
}
