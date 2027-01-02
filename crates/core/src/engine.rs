//! Holds the state of one render and advances it pass by pass.

use std::{
    collections::{BTreeMap, BTreeSet},
    marker::PhantomData,
};

use image::DynamicImage;
use rayon::prelude::*;

use crate::{
    canvas::Canvas,
    config::{Pass, RenderConfig},
    layout::{Layout, Offer, Placement},
    raster::{Channels, Raster},
    render::{Artwork, Frame, PlacedWord, to_image},
    search::{Criteria, find_candidates},
    text::{Font, GlyphMask, SizedWord},
    tone::Tone,
};

/// How many different word sizes a pass searches places for.
///
/// Every size costs a search of the whole photo, so a long word list is spread over the passes.
const SIZES_PER_PASS: usize = 16;

/// The same for the pass that fills gaps. More variety closes more of them.
const SIZES_TO_FILL_GAPS: usize = 64;

/// A way to pick places for the words of a pass.
type Scan<const C: usize> = fn(&mut Layout, &Raster<C>, &[Option<Offer<'_>>]) -> Vec<Placement<C>>;

/// A render in progress, working with the channels of `Kind`.
pub struct Engine<'a, Kind, const C: usize> {
    config: &'a RenderConfig,
    font: &'a Font,
    photo_size: (u32, u32),
    detail: usize,
    canvas_scale: f32,

    source: Raster<C>,
    background: [u8; C],
    tone: Tone<C>,

    layout: Layout,
    canvas: Canvas<C>,
    words: Vec<PlacedWord>,
    /// The first word that the next pass tries.
    next_word: usize,
    kind: PhantomData<Kind>,
}

impl<'a, Kind: Channels<C>, const C: usize> Engine<'a, Kind, C> {
    /// Prepares the photo and an empty canvas.
    pub fn new(image: &DynamicImage, config: &'a RenderConfig, font: &'a Font) -> Self {
        let (width, height) = (image.width() as usize, image.height() as usize);
        let detail = config.effective_detail(width, height);
        let output_scale = config.scale.map_or(detail, |scale| scale as usize);
        let canvas_scale = output_scale as f32 / detail as f32;

        let source = Kind::read(image, config.background).enlarged(detail);
        let background = Kind::from_rgb(config.background);

        Self {
            config,
            font,
            photo_size: (image.width(), image.height()),
            detail,
            canvas_scale,
            background,
            tone: Tone::new(background, config.brighten),
            layout: Layout::new(source.width(), source.height())
                .balanced(config.balancing_weights()),
            canvas: Canvas::new(
                width * output_scale,
                height * output_scale,
                canvas_scale,
                background,
            ),
            source,
            words: Vec::new(),
            next_word: 0,
            kind: PhantomData,
        }
    }

    /// All passes this render consists of.
    pub fn passes(&self) -> Vec<Pass> {
        self.config.passes(self.source.height())
    }

    /// Places and draws words of one size. Returns how many were placed.
    pub fn run_pass(&mut self, pass: Pass) -> usize {
        let words = self.next_words(pass);
        let mut placements = self.place(&words, pass, Layout::place_pass);
        if pass.fills_gaps && self.config.balancing_weights().is_some() {
            placements.extend(self.place(&words, pass, Layout::fill_gaps));
        }
        for placement in &mut placements {
            placement.color = self.tone.apply(placement.color);
        }

        let masks = self.canvas_masks(words, &placements, pass.font_size);
        self.canvas.draw(&placements, &masks);
        self.record(&placements, pass.font_size);

        placements.len()
    }

    /// The image drawn so far.
    pub fn frame(&self) -> Frame<'_> {
        let raster = self.canvas.raster();

        Frame {
            width: raster.width(),
            height: raster.height(),
            color_mode: self.config.color_mode,
            bytes: raster.as_bytes(),
        }
    }

    /// Ends the render.
    pub fn finish(self) -> Artwork {
        let raster = self.canvas.into_raster();
        let (width, height) = (raster.width(), raster.height());

        Artwork {
            image: to_image(width, height, self.config.color_mode, raster.into_bytes()),
            words: self.words,
            photo_size: self.photo_size,
            background: Kind::to_rgb(self.background),
            detail: self.detail as u32,
        }
    }

    /// Draws the words to try in this pass. The others are `None` and come first in the next one.
    fn next_words(&mut self, pass: Pass) -> Vec<Option<SizedWord>> {
        let (count, first) = (self.config.words.len(), self.next_word);
        let mut words: Vec<_> = (0..count).map(|_| None).collect();
        let mut sizes = BTreeSet::new();
        let mut left_out = None;
        let limit = if pass.fills_gaps { SIZES_TO_FILL_GAPS } else { SIZES_PER_PASS };

        for index in (first..count).chain(0..first) {
            let Some(word) = self.fitting_word(&self.config.words[index], pass.font_size) else {
                continue;
            };
            if sizes.len() < limit || sizes.contains(&box_size(&word)) {
                sizes.insert(box_size(&word));
                words[index] = Some(word);
            } else {
                left_out.get_or_insert(index);
            }
        }

        self.next_word = left_out.unwrap_or(first);
        words
    }

    /// Draws a word, unless no box of the image can hold it.
    ///
    /// Drawing a long phrase in the largest font could take far more memory than the image.
    fn fitting_word(&self, word: &str, font_size: f32) -> Option<SizedWord> {
        let (width, height) = self.font.measure(word, font_size);
        let fits = width < self.source.width() && height < self.source.height();

        fits.then(|| SizedWord::new(self.font, word, font_size)).filter(SizedWord::is_visible)
    }

    /// Finds all boxes for the words and lets `scan` pick from them.
    fn place(
        &mut self,
        words: &[Option<SizedWord>],
        pass: Pass,
        scan: Scan<C>,
    ) -> Vec<Placement<C>> {
        let (source, occupied) = (&self.source, self.layout.occupied());

        // Words with equal boxes fit in the same places, so they share a search.
        let sizes = words.iter().flatten().map(box_size);
        let criteria: BTreeMap<_, _> =
            sizes.map(|size| (size, self.criteria(size, pass))).collect();
        let found: BTreeMap<_, _> = criteria
            .into_par_iter()
            .map(|(size, criteria)| (size, find_candidates(source, occupied, &criteria)))
            .collect();

        let offer = |word| Offer { word, candidates: &found[&box_size(word)] };
        let offers: Vec<_> = words.iter().map(|word| word.as_ref().map(offer)).collect();

        scan(&mut self.layout, source, &offers)
    }

    fn criteria(&self, (width, height): (usize, usize), pass: Pass) -> Criteria<C> {
        Criteria {
            width,
            height,
            max_variance: f64::from(pass.max_variance),
            background: self.background,
            min_contrast: f64::from(self.config.min_contrast),
        }
    }

    /// Masks of the placed words at canvas size. The layout masks are reused if
    /// the size is the same.
    fn canvas_masks(
        &self,
        words: Vec<Option<SizedWord>>,
        placements: &[Placement<C>],
        layout_size: f32,
    ) -> BTreeMap<usize, GlyphMask> {
        if self.canvas_scale == 1.0 {
            let words = words.into_iter().enumerate();
            return words.filter_map(|(index, word)| Some((index, word?.mask))).collect();
        }

        let size = layout_size * self.canvas_scale;
        let placed: BTreeSet<_> = placements.iter().map(|placement| placement.word).collect();
        let draw = |index: usize| (index, self.font.rasterize(&self.config.words[index], size));

        placed.into_iter().map(draw).collect()
    }

    /// Remembers the words in photo pixels.
    fn record(&mut self, placements: &[Placement<C>], font_size: f32) {
        let detail = self.detail as f32;

        self.words.extend(placements.iter().map(|placement| PlacedWord {
            word: placement.word,
            x: placement.x as f32 / detail,
            y: placement.y as f32 / detail,
            font_size: font_size / detail,
            color: Kind::to_rgb(placement.color),
        }));
    }
}

fn box_size(word: &SizedWord) -> (usize, usize) {
    (word.box_width(), word.box_height())
}
