//! Adjusts word colours to make up for the background showing between letters.

/// Moves colours away from the background without clipping any of them.
#[derive(Debug, Clone, Copy)]
pub struct Tone<const C: usize> {
    background: [u8; C],
    exponent: f32,
}

impl<const C: usize> Tone<C> {
    /// A `strength` of 0 keeps all colours, 1 is the strongest change.
    pub fn new(background: [u8; C], strength: f32) -> Self {
        Self { background, exponent: 1.0 / (1.0 + strength) }
    }

    /// Adjusts one colour.
    pub fn apply(&self, color: [u8; C]) -> [u8; C] {
        std::array::from_fn(|channel| self.adjust(color[channel], self.background[channel]))
    }

    fn adjust(&self, value: u8, background: u8) -> u8 {
        let background = f32::from(background);
        let distance = f32::from(value) - background;
        let longest = if distance > 0.0 { 255.0 - background } else { -background };

        if distance == 0.0 {
            return value;
        }

        (background + longest * (distance / longest).powf(self.exponent)).round() as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_strength_changes_nothing() {
        let tone = Tone::new([90], 0.0);
        assert!((0..=255).all(|value| tone.apply([value]) == [value]));
    }

    #[test]
    fn colors_move_away_from_the_background() {
        let (on_black, on_white) = (Tone::new([0], 1.0), Tone::new([255], 1.0));

        assert!(on_black.apply([100])[0] > 150);
        assert!(on_white.apply([155])[0] < 105);
        assert_eq!(on_black.apply([255]), [255]);
        assert_eq!(on_white.apply([0]), [0]);
    }
}
