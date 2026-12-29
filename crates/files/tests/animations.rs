//! Saves animations and reads them again.
#![allow(clippy::unwrap_used)]

use std::{
    fs::{self, File},
    io::BufReader,
    ops::ControlFlow,
    path::Path,
    sync::Mutex,
};

use image::{AnimationDecoder, Rgb, RgbImage, codecs::gif::GifDecoder};
use openh264::{decoder::Decoder, formats::YUVSource};
use wordportrait_core::{AnimationConfig, ColorMode, Error, Font, RenderConfig, Rendered, render};
use wordportrait_files::save_artwork;

fn with_artwork(color_mode: ColorMode, background: [u8; 3], test: impl FnOnce(Rendered<'_>)) {
    let photo = RgbImage::from_pixel(200, 100, Rgb([250, 120, 10])).into();
    let config = RenderConfig { color_mode, background, ..Default::default() };
    let font = Font::default();
    let artwork = render(&photo, &config, &font, &mut ()).unwrap();
    let rendered = Rendered { artwork: &artwork, photo: &photo, config: &config, font: &font };
    test(rendered);
}

/// Saves an animation of an orange photo that lasts 4 seconds. Returns the reported progress.
fn save(path: &Path, color_mode: ColorMode, background: [u8; 3]) -> Vec<f32> {
    let animation = AnimationConfig { duration: 1.0, hold: 3.0, ..Default::default() };
    let progress = Mutex::new(vec![0.0]);
    let report = |part| {
        progress.lock().unwrap().push(part);
        ControlFlow::Continue(())
    };
    with_artwork(color_mode, background, |rendered| {
        save_artwork(path, rendered, &animation, &report).unwrap();
    });

    let progress = progress.into_inner().unwrap();
    assert!(progress.is_sorted() && progress.last() == Some(&1.0), "{progress:?}");
    progress
}

/// Frames of a saved GIF with their delays in milliseconds.
fn saved_frames(color_mode: ColorMode, background: [u8; 3]) -> Vec<(RgbImage, u32)> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.gif");
    save(&path, color_mode, background);

    let decoder = GifDecoder::new(BufReader::new(File::open(&path).unwrap())).unwrap();
    let frames = decoder.into_frames().collect_frames().unwrap();
    let read = |frame: image::Frame| {
        let delay = frame.delay().numer_denom_ms().0;
        (image::DynamicImage::from(frame.into_buffer()).to_rgb8(), delay)
    };
    frames.into_iter().map(read).collect()
}

/// The last frame of an MP4, whose data is a list of units, each after its length.
fn last_frame(video: &[u8]) -> RgbImage {
    let start = video.windows(4).position(|name| name == b"mdat").unwrap() + 4;
    let mut data = &video[start..];
    let mut decoder = Decoder::new().unwrap();
    let mut last = RgbImage::default();

    while let Some((length, rest)) = data.split_first_chunk() {
        let (unit, rest) = rest.split_at(u32::from_be_bytes(*length) as usize);
        if let Some(frame) = decoder.decode(&[&[0, 0, 1], unit].concat()).unwrap() {
            let (width, height) = frame.dimensions();
            last = RgbImage::new(width as u32, height as u32);
            frame.write_rgb8(&mut last);
        }
        data = rest;
    }
    last
}

fn count_similar(image: &RgbImage, color: [u8; 3]) -> usize {
    let is_similar = |pixel: &&Rgb<u8>| pixel.0.iter().zip(color).all(|(a, b)| a.abs_diff(b) < 8);
    image.pixels().filter(is_similar).count()
}

#[test]
fn gifs_last_as_long_as_requested() {
    let frames = saved_frames(ColorMode::Grey, [0; 3]);

    assert_eq!(frames.iter().map(|(_, delay)| delay).sum::<u32>(), 4000);
    assert!(frames.last().unwrap().1 >= 3000);
    assert_eq!(frames[0].0.dimensions(), (800, 400));
}

#[test]
fn gifs_keep_the_colors() {
    let background = [20, 40, 60];
    let frames = saved_frames(ColorMode::Color, background);
    let last = &frames.last().unwrap().0;

    assert!(count_similar(last, [250, 120, 10]) > 1000);
    assert!(last.pixels().filter(|pixel| pixel.0 == background).count() > 1000);
}

#[test]
fn videos_last_as_long_as_requested() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.mp4");
    save(&path, ColorMode::Color, [0; 3]);
    let video = fs::read(&path).unwrap();

    // The movie header holds flags and two dates, then ticks per second and the length in ticks.
    let header = video.windows(4).position(|name| name == b"mvhd").unwrap() + 4;
    let number = |at: usize| u32::from_be_bytes(video[header + at..][..4].try_into().unwrap());

    assert_eq!(&video[4..8], b"ftyp");
    assert_eq!(number(16), 4 * number(12));
}

#[test]
fn videos_keep_the_colors() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.mp4");
    let background = [20, 40, 60];
    save(&path, ColorMode::Color, background);
    let last = last_frame(&fs::read(&path).unwrap());

    assert_eq!(last.dimensions(), (1080, 540));
    assert!(count_similar(&last, [250, 120, 10]) > 1000);
    assert!(count_similar(&last, background) > 1000);
}

#[test]
fn the_progress_of_videos_includes_the_hold() {
    let folder = tempfile::tempdir().unwrap();
    let progress = save(&folder.path().join("a.mp4"), ColorMode::Grey, [0; 3]);

    // One second of build-up, then three in which nothing changes.
    assert!(progress.windows(2).all(|pair| pair[1] - pair[0] < 0.01), "{progress:?}");
}

#[test]
fn cancelled_animations_leave_no_file() {
    with_artwork(ColorMode::Grey, [0; 3], |rendered| {
        let folder = tempfile::tempdir().unwrap();

        for name in ["a.gif", "a.mp4"] {
            let path = folder.path().join(name);
            let result = save_artwork(&path, rendered, &AnimationConfig::default(), &|part| {
                if part == 0.0 { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
            });

            assert_eq!(result.unwrap_err().downcast_ref(), Some(&Error::Cancelled));
            assert!(!path.exists());
        }
    });
}

#[test]
fn cancelling_at_completion_keeps_the_old_file_and_cleans_up() {
    with_artwork(ColorMode::Grey, [0; 3], |rendered| {
        let folder = tempfile::tempdir().unwrap();
        let animation = AnimationConfig { duration: 0.1, hold: 0.0, ..Default::default() };

        for name in ["a.gif", "a.mp4"] {
            let path = folder.path().join(name);
            fs::write(&path, "original").unwrap();
            let result = save_artwork(&path, rendered, &animation, &|part| {
                assert_eq!(fs::read(&path).unwrap(), b"original");
                if part == 1.0 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            });

            assert_eq!(result.unwrap_err().downcast_ref(), Some(&Error::Cancelled));
            assert_eq!(fs::read(&path).unwrap(), b"original");
        }
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
    });
}
