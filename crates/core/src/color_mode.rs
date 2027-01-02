//! Grey or colour, and which of them suits a photo.

use image::{DynamicImage, GenericImageView};

/// Whether the artwork is drawn in shades of grey or in colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    /// Shades of grey.
    #[default]
    Grey,
    /// Full colour.
    Color,
}

/// Difference between the channels of a pixel from which it has a visible colour. Compression and
/// yellowed paper stay below.
const VISIBLE_COLOR: u8 = 16;

/// How many pixels per side are enough to tell whether a photo has colours.
const COLOR_SAMPLES: u32 = 512;

impl ColorMode {
    /// The mode that suits a photo: colour if at least one in a hundred pixels has a visible one.
    pub fn of(photo: &DynamicImage) -> Self {
        if !photo.color().has_color() {
            return Self::Grey;
        }

        let (width, height) = photo.dimensions();
        let step = (width.max(height) / COLOR_SAMPLES).max(1) as usize;
        let positions =
            (0..height).step_by(step).flat_map(|y| (0..width).step_by(step).map(move |x| (x, y)));

        let (mut visible, mut colored) = (0, 0);
        for (x, y) in positions {
            let [red, green, blue, alpha] = photo.get_pixel(x, y).0;
            let difference = red.max(green).max(blue) - red.min(green).min(blue);

            visible += usize::from(alpha > 0);
            colored += usize::from(alpha > 0 && difference > VISIBLE_COLOR);
        }
        if colored * 100 > visible { Self::Color } else { Self::Grey }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    #[test]
    fn photos_with_visible_colors_are_drawn_in_color() {
        let mode = |pixel: fn(u32, u32) -> [u8; 4]| {
            ColorMode::of(&RgbaImage::from_fn(100, 100, |x, y| Rgba(pixel(x, y))).into())
        };

        assert_eq!(mode(|x, _| [x as u8, x as u8, x as u8, 255]), ColorMode::Grey);
        assert_eq!(mode(|x, _| [x as u8 + 15, x as u8 + 8, x as u8, 255]), ColorMode::Grey);
        assert_eq!(
            mode(|_, y| if y < 2 { [200, 0, 0, 255] } else { [9, 9, 9, 255] }),
            ColorMode::Color
        );
        assert_eq!(
            mode(|x, y| if x + y == 0 { [200, 0, 0, 255] } else { [9, 9, 9, 255] }),
            ColorMode::Grey
        );
        assert_eq!(
            mode(|_, y| if y < 2 { [200, 0, 0, 0] } else { [9, 9, 9, 255] }),
            ColorMode::Grey
        );
        assert_eq!(ColorMode::of(&DynamicImage::new_luma8(5, 5)), ColorMode::Grey);
    }
}
