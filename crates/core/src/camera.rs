//! Decides which part of an artwork a frame shows.

use crate::{layout::Placement, render::PlacedWord, text::Font};

/// Width of the first word, as a fraction of the frame.
const OPENING_WIDTH: f32 = 0.7;

/// Limits of the enlargement at the start.
const ENLARGEMENT: std::ops::RangeInclusive<f32> = 1.5..=40.0;

/// Where the photo lies on the canvas. It can be larger than the canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    left: f32,
    top: f32,
    /// Canvas pixels per photo pixel.
    pub scale: f32,
}

impl View {
    /// Shows the whole photo, as large as the canvas allows.
    pub fn whole(photo: (u32, u32), canvas: (usize, usize)) -> Self {
        let (photo_width, photo_height) = (photo.0 as f32, photo.1 as f32);
        let (width, height) = (canvas.0 as f32, canvas.1 as f32);
        let scale = (width / photo_width).min(height / photo_height);

        Self {
            left: (width - photo_width * scale) / 2.0,
            top: (height - photo_height * scale) / 2.0,
            scale,
        }
    }

    /// Where to draw a word, whose mask is called `mask`.
    pub fn placement(&self, word: &PlacedWord, mask: usize) -> Placement<3> {
        let (x, y) = self.position((word.x, word.y));

        Placement { word: mask, x: x.round() as i32, y: y.round() as i32, color: word.color }
    }

    /// The position on the photo, in its pixels, that lies at a point of the canvas.
    pub fn photo_position(&self, (x, y): (f32, f32)) -> (f32, f32) {
        ((x - self.left) / self.scale, (y - self.top) / self.scale)
    }

    fn position(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.left + x * self.scale, self.top + y * self.scale)
    }

    /// Enlarges everything around a point of the canvas, which stays where it is.
    fn enlarged(&self, factor: f32, (x, y): (f32, f32)) -> Self {
        Self {
            left: x + (self.left - x) * factor,
            top: y + (self.top - y) * factor,
            scale: self.scale * factor,
        }
    }
}

/// A camera that starts close to a word and pulls back until it shows the whole photo.
pub struct Camera {
    whole: View,
    enlargement: f32,
    /// The point of the canvas that everything moves towards.
    center: (f32, f32),
}

impl Camera {
    /// Always shows the whole photo.
    pub fn still(whole: View) -> Self {
        Self { whole, enlargement: 1.0, center: (0.0, 0.0) }
    }

    /// Starts with `word` in the middle of the canvas.
    pub fn starting_at(
        word: &PlacedWord,
        text: &str,
        font: &Font,
        whole: View,
        canvas: (usize, usize),
    ) -> Self {
        let bounds = font.bounds(text, word.font_size * whole.scale);
        let width = bounds.width.max(1) as f32;
        let height = bounds.height.max(1) as f32;
        let (canvas_width, canvas_height) = (canvas.0 as f32, canvas.1 as f32);

        let enlargement = (canvas_width / width).min(canvas_height / height) * OPENING_WIDTH;
        let enlargement = enlargement.clamp(*ENLARGEMENT.start(), *ENLARGEMENT.end());
        let (x, y) = whole.position((word.x, word.y));
        let middle = (x + bounds.left as f32 + width / 2.0, y + bounds.top as f32 + height / 2.0);
        let center =
            |word: f32, canvas: f32| (enlargement * word - canvas / 2.0) / (enlargement - 1.0);

        Self {
            whole,
            enlargement,
            center: (center(middle.0, canvas_width), center(middle.1, canvas_height)),
        }
    }

    /// The view at a moment between 0 (start) and 1 (end of the build-up).
    pub fn view(&self, moment: f32) -> View {
        if moment == 1.0 || self.enlargement == 1.0 {
            return self.whole;
        }
        let eased = moment * moment * (3.0 - 2.0 * moment);

        // Equal steps of the exponent look like an even movement.
        self.whole.enlarged(self.enlargement.powf(1.0 - eased), self.center)
    }
}

/// Finds a large word that is easy to see and close to the middle of the photo.
pub fn opening_word(words: &[PlacedWord], photo: (u32, u32), background: [u8; 3]) -> Option<usize> {
    let (middle_x, middle_y) = (photo.0 as f32 / 2.0, photo.1 as f32 / 2.0);
    let score = |word: &PlacedWord| {
        let contrast: f32 =
            word.color.iter().zip(background).map(|(a, b)| f32::from(a.abs_diff(b))).sum();
        let distance = (word.x - middle_x).hypot(word.y - middle_y) / middle_x.hypot(middle_y);

        contrast * word.font_size * (1.0 - distance / 2.0)
    };

    let candidates = words.iter().map(score).enumerate();
    candidates.max_by(|(_, a), (_, b)| a.total_cmp(b)).map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANVAS: (usize, usize) = (400, 600);

    fn word(x: f32, y: f32, color: [u8; 3]) -> PlacedWord {
        PlacedWord { word: 0, x, y, font_size: 10.0, color }
    }

    #[test]
    fn the_camera_moves_from_a_word_to_the_whole_photo() {
        let whole = View::whole((100, 100), CANVAS);
        let start = word(20.0, 30.0, [255; 3]);
        let camera = Camera::starting_at(&start, "Genius", &Font::default(), whole, CANVAS);
        let (first, last) = (camera.view(0.0), camera.view(1.0));

        let mask = Font::default().rasterize("Genius", 10.0 * first.scale);
        let (width, height) = (mask.width, mask.height);
        let (x, y) = first.position((20.0, 30.0));
        assert!((width as f32 - 280.0).abs() < 5.0, "{width}");
        assert!((x + mask.left as f32 + width as f32 / 2.0 - 200.0).abs() < 5.0, "{x}");
        assert!((y + mask.top as f32 + height as f32 / 2.0 - 300.0).abs() < 5.0, "{y}");
        assert!((last.left - whole.left).abs() < 0.01 && (last.scale - whole.scale).abs() < 0.01);
    }

    #[test]
    fn the_camera_starts_on_a_clear_word_in_the_middle() {
        let words = [
            word(0.0, 0.0, [255; 3]),
            word(50.0, 50.0, [20; 3]),
            word(45.0, 50.0, [250; 3]),
            word(100.0, 90.0, [255; 3]),
        ];

        assert_eq!(opening_word(&words, (100, 100), [0; 3]), Some(2));
        assert_eq!(opening_word(&[], (100, 100), [0; 3]), None);
    }

    #[test]
    fn the_camera_ignores_the_drawing_order() {
        let rows = (0..100).map(|index| ((index % 10 * 10) as f32, (index / 10 * 10) as f32));
        let words: Vec<_> = rows.map(|(x, y)| word(x, y, [255; 3])).collect();

        assert_eq!(
            opening_word(&words, (100, 100), [0; 3]),
            Some(55),
            "words at the top come first"
        );
    }

    #[test]
    fn the_camera_centers_the_ink_even_with_leading_spaces() {
        let font = Font::default();
        let text = "       g";
        let whole = View::whole((100, 100), CANVAS);
        let start = word(20.0, 30.0, [255; 3]);
        let first = Camera::starting_at(&start, text, &font, whole, CANVAS).view(0.0);
        let mask = font.rasterize(text, start.font_size * first.scale);
        let (x, y) = first.position((start.x, start.y));

        assert!((x + mask.left as f32 + mask.width as f32 / 2.0 - 200.0).abs() < 10.0);
        assert!((y + mask.top as f32 + mask.height as f32 / 2.0 - 300.0).abs() < 10.0);
    }
}
