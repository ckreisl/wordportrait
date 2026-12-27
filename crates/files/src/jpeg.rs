//! Recognises JPEG files that end too early.

const END_OF_IMAGE: u8 = 0xD9;

/// Whether the file contains the marker that ends every JPEG image.
///
/// Decoders fill missing parts with a plain colour and report success, so this is
/// the only sign of a file that was cut off.
pub fn is_complete(file: &[u8]) -> bool {
    let mut rest = file;

    // Markers start with 0xFF. Everything else in front of them is image data.
    while let Some(start) = rest.iter().position(|&byte| byte == 0xFF) {
        rest = &rest[start + 1..];

        match *rest {
            [END_OF_IMAGE, ..] => return true,
            // An escaped 0xFF of the image data, or a marker without content.
            [0x00..=0x01 | 0xD0..=0xD8 | 0xFF, ..] => {}
            // Skip the content, as a thumbnail in it has an end marker of its own.
            [_, high, low, ..] => {
                let length = usize::from(u16::from_be_bytes([high, low]));
                rest = rest.get(1 + length..).unwrap_or_default();
            }
            _ => return false,
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{ImageFormat, RgbImage};

    use super::*;

    fn photo() -> Vec<u8> {
        let image = RgbImage::from_fn(90, 70, |x, y| image::Rgb([x as u8, y as u8, (x * y) as u8]));
        let mut file = Cursor::new(Vec::new());
        image.write_to(&mut file, ImageFormat::Jpeg).unwrap();
        file.into_inner()
    }

    #[test]
    fn every_cut_is_noticed() {
        let file = photo();

        assert!(is_complete(&file));
        for length in 0..file.len() {
            assert!(!is_complete(&file[..length]), "cut after {length} bytes");
        }
    }

    #[test]
    fn data_after_the_image_is_allowed() {
        let mut file = photo();
        file.extend(b"added by the camera");

        assert!(is_complete(&file));
    }

    #[test]
    fn the_end_of_a_thumbnail_is_not_the_end_of_the_photo() {
        let file = photo();
        let thumbnail = [0xFF, 0xE1, 0, 6, 0xFF, 0xD8, 0xFF, 0xD9];
        let with_thumbnail = [&file[..2], &thumbnail, &file[2..]].concat();

        assert!(is_complete(&with_thumbnail));
        assert!(!is_complete(&with_thumbnail[..with_thumbnail.len() - 2]));
    }
}
