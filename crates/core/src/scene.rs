//! Projects the words of an animation onto the canvas and draws those in view.

use std::collections::BTreeMap;

use rayon::prelude::*;

use crate::{
    camera::View,
    canvas::Canvas,
    layout::Placement,
    render::{PlacedWord, Rendered},
    text::{Bounds, Font, GlyphMask},
};

/// All occurrences of a word in one size share a mask.
struct Mask<'a> {
    text: &'a str,
    size: f32,
    bounds: Bounds,
}

impl Mask<'_> {
    /// Bounds measured at the smallest scale round outwards. Enlarging them therefore
    /// keeps even words that touch the canvas by just one pixel.
    fn in_view(&self, at: &Placement<3>, scale: f32, canvas: (usize, usize)) -> bool {
        let bounds = &self.bounds;
        let left = at.x as f32 + bounds.left as f32 * scale;
        let top = at.y as f32 + bounds.top as f32 * scale;

        left < canvas.0 as f32
            && top < canvas.1 as f32
            && left + bounds.width as f32 * scale > 0.0
            && top + bounds.height as f32 * scale > 0.0
    }
}

/// Words in order of appearance, with the drawing work shared across frames.
pub struct Scene<'a> {
    words: Vec<(&'a PlacedWord, usize)>,
    masks: Vec<Mask<'a>>,
    font: &'a Font,
    whole: View,
    still: Option<Projection>,
    drawn: Option<usize>,
}

impl<'a> Scene<'a> {
    /// Groups words by text and font size once, independently of camera motion.
    pub fn new(rendered: Rendered<'a>, order: Vec<usize>, whole: View) -> Self {
        let mut indices = BTreeMap::new();
        let mut masks = Vec::new();
        let font = rendered.font;
        let words = order
            .into_iter()
            .map(|index| {
                let word = &rendered.artwork.words[index];
                let key = (word.font_size.to_bits(), word.word);
                let mask = indices.entry(key).or_insert_with(|| {
                    let text = &rendered.config.words[word.word];
                    let size = word.font_size;
                    masks.push(Mask { text, size, bounds: font.bounds(text, size * whole.scale) });
                    masks.len() - 1
                });
                (word, *mask)
            })
            .collect();

        Self { words, masks, font, whole, still: None, drawn: Some(0) }
    }

    /// The number of placed words in the finished artwork.
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// Shows the first `count` words. A stationary camera can keep all earlier strokes.
    pub fn draw(&mut self, canvas: &mut Canvas<3>, view: View, count: usize, background: [u8; 3]) {
        let size = (canvas.raster().width(), canvas.raster().height());
        if view != self.whole {
            let frame = self.project(view, count, size);
            canvas.clear(background);
            canvas.draw(&frame.placements, &frame.masks);
            self.drawn = None;
            return;
        }

        let start = match self.drawn {
            Some(drawn) if drawn <= count => drawn,
            _ => {
                canvas.clear(background);
                0
            }
        };
        if self.still.is_none() {
            self.still = Some(self.project(view, self.len(), size));
        }
        let frame = self.still.as_ref().expect("the whole view was prepared above");
        canvas.draw(&frame.placements[start..count], &frame.masks);
        self.drawn = Some(count);
    }

    fn project(&self, view: View, count: usize, canvas: (usize, usize)) -> Projection {
        let mut visible = vec![false; self.masks.len()];
        let scale = view.scale / self.whole.scale;
        let placements = self.words[..count]
            .iter()
            .filter_map(|&(word, index)| {
                let at = view.placement(word, index);
                if view != self.whole && !self.masks[index].in_view(&at, scale, canvas) {
                    return None;
                }
                visible[index] = true;
                Some(at)
            })
            .collect();

        let area = self
            .masks
            .iter()
            .zip(&visible)
            .filter(|(_, visible)| **visible)
            .map(|(mask, _)| mask.bounds.width * mask.bounds.height)
            .sum::<usize>();
        let pixels = (area as f32 * scale * scale) as usize;
        let band =
            crate::bands::rows_per_band(pixels.div_ceil(self.masks.len().max(1)), self.masks.len());
        let masks = self
            .masks
            .par_iter()
            .with_min_len(band)
            .enumerate()
            .filter(|(index, _)| visible[*index])
            .map(|(index, mask)| (index, self.font.rasterize(mask.text, mask.size * view.scale)))
            .collect();

        Projection { placements, masks }
    }
}

/// One camera position, with only the masks needed to draw it.
struct Projection {
    placements: Vec<Placement<3>>,
    masks: BTreeMap<usize, GlyphMask>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RenderConfig, camera::Camera, render};
    use image::{Rgb, RgbImage};

    #[test]
    fn skipping_hidden_words_and_reusing_strokes_matches_redrawing_every_word() {
        let photo = RgbImage::from_pixel(120, 80, Rgb([200; 3])).into();
        let config = RenderConfig {
            words: vec!["i".into(), "dog".into()],
            start_size: 0.15,
            ..Default::default()
        };
        let font = Font::default();
        let artwork = render(&photo, &config, &font, &mut ()).unwrap();
        let rendered = Rendered { artwork: &artwork, photo: &photo, config: &config, font: &font };
        let size = (240, 160);
        let whole = View::whole(artwork.photo_size, size);
        let word = &artwork.words[0];
        let camera = Camera::starting_at(word, &config.words[word.word], &font, whole, size);
        let count = artwork.words.len();
        let mut scene = Scene::new(rendered, (0..count).collect(), whole);
        let canvas = || Canvas::new(size.0, size.1, 1.0, [0; 3]);
        let mut actual = canvas();

        for (moment, visible) in [(0.0, 5), (0.4, count), (1.0, 8), (1.0, count), (1.0, 4)] {
            let view = camera.view(moment);
            scene.draw(&mut actual, view, visible, [0; 3]);

            let mut expected = canvas();
            for word in &artwork.words[..visible] {
                let mask = font.rasterize(&config.words[word.word], word.font_size * view.scale);
                expected.draw(&[view.placement(word, 0)], &BTreeMap::from([(0, mask)]));
            }
            assert!(actual.raster() == expected.raster(), "moment {moment}, {visible} words");
        }
    }
}
