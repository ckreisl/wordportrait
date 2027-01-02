//! Shows the image, and lets the user zoom and move it.

use eframe::egui::{
    Align2, Color32, ColorImage, Context, CursorIcon, LayerId, Order, Rect, Scene, Stroke,
    StrokeKind, TextureFilter, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2,
};

use crate::{action::Action, badge, compare::Divider};

/// Smallest and largest number of points per photo pixel.
const MIN_SCALE: f32 = 0.02;
const MAX_SCALE: f32 = 20.0;

/// How much one zoom step changes the scale.
const ZOOM_STEP: f32 = 1.25;

/// Free space around an image that fits the window.
const MARGIN: f32 = 16.0;

/// Averages pixels when the image is shown smaller, so that words do not flicker.
const FILTER: TextureOptions = TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear));

/// What the image area shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shown {
    /// The artwork, or the photo until there is one.
    #[default]
    Artwork,
    /// The photo.
    Original,
    /// The photo on the left of a movable line and the artwork on the right.
    Comparison,
}

impl Shown {
    /// Switches to `other`, or back to the artwork if it is already shown.
    fn toggled(self, other: Self) -> Self {
        if self == other { Self::Artwork } else { other }
    }
}

/// The image area with the current photo and artwork.
pub struct Canvas {
    photo: TextureHandle,
    artwork: Option<TextureHandle>,
    /// Photo size in pixels. Positions in the view use the same unit.
    size: Vec2,
    /// Visible part of the scene.
    view: Rect,
    /// Points per photo pixel.
    scale: f32,
    /// Whether the image follows the window size.
    is_fitted: bool,
    divider: Divider,
    /// What is visible.
    pub shown: Shown,
}

impl Canvas {
    /// Shows a new photo of `size` pixels. `preview` can be smaller.
    pub fn new(context: &Context, size: [u32; 2], preview: ColorImage) -> Self {
        Self {
            photo: context.load_texture("photo", preview, FILTER),
            artwork: None,
            size: vec2(size[0] as f32, size[1] as f32),
            view: Rect::ZERO,
            scale: 1.0,
            is_fitted: true,
            divider: Divider::default(),
            shown: Shown::default(),
        }
    }

    /// Photo width and height in pixels.
    pub fn photo_size(&self) -> [usize; 2] {
        [self.size.x as usize, self.size.y as usize]
    }

    /// Whether there is an artwork, finished or not.
    pub fn has_artwork(&self) -> bool {
        self.artwork.is_some()
    }

    /// Replaces the artwork.
    pub fn set_artwork(&mut self, context: &Context, preview: ColorImage) {
        match &mut self.artwork {
            Some(texture) => texture.set(preview, FILTER),
            None => self.artwork = Some(context.load_texture("artwork", preview, FILTER)),
        }
    }

    /// Performs an action that changes the view and ignores all others.
    pub fn perform(&mut self, context: &Context, action: Action) {
        match action {
            Action::ToggleOriginal => self.shown = self.shown.toggled(Shown::Original),
            Action::ToggleCompare => self.shown = self.shown.toggled(Shown::Comparison),
            Action::ZoomIn => self.zoom_to(self.scale * ZOOM_STEP),
            Action::ZoomOut => self.zoom_to(self.scale / ZOOM_STEP),
            Action::ZoomToFit => self.is_fitted = true,
            Action::ZoomToActualSize => self.zoom_to(1.0 / context.pixels_per_point()),
            _ => {}
        }
    }

    /// Screen pixels per photo pixel, in percent.
    pub fn zoom_percent(&self, context: &Context) -> f32 {
        self.scale * context.pixels_per_point() * 100.0
    }

    /// Changes the scale and keeps the centre in place.
    fn zoom_to(&mut self, scale: f32) {
        let scale = scale.clamp(MIN_SCALE, MAX_SCALE);

        self.view =
            Rect::from_center_size(self.view.center(), self.view.size() * (self.scale / scale));
        self.scale = scale;
        self.is_fitted = false;
    }

    /// Draws the image. `background` is behind transparent areas of the photo.
    pub fn show(&mut self, ui: &mut Ui, background: Color32) {
        let area = ui.available_rect_before_wrap();
        let image = Rect::from_min_size(pos2(0.0, 0.0), self.size);

        if self.is_fitted {
            let free = (area.size() - Vec2::splat(2.0 * MARGIN)).max(Vec2::splat(1.0));
            let scale = (free / self.size).min_elem().clamp(MIN_SCALE, MAX_SCALE);
            self.view = Rect::from_center_size(image.center(), area.size() / scale);
        }

        let mut view = self.view;
        let response = Scene::new()
            .zoom_range(MIN_SCALE..=MAX_SCALE)
            .scroll_zooms(true)
            .show(ui, &mut view, |ui| self.show_content(ui, image, area, background))
            .response;
        self.view = view;

        if response.changed() {
            self.is_fitted = false;
        }
        if response.double_clicked() {
            self.is_fitted = true;
        }
        if response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        self.scale = (area.size() / self.view.size()).min_elem();

        if self.shown == Shown::Original {
            let layer = LayerId::new(Order::Middle, ui.scope_id().with("badge"));
            let painter = ui.ctx().layer_painter(layer);
            badge::show(&painter, area, Align2::CENTER_TOP, "Original photo");
        }
    }

    /// Draws what is shown into the scene, which is visible in `area` of the window.
    fn show_content(&mut self, ui: &mut Ui, image: Rect, area: Rect, background: Color32) {
        let color = ui.visuals().widgets.noninteractive.bg_stroke.color;
        let outline = Stroke::new(1.0 / self.scale, color);
        let artwork = self.artwork.as_ref().filter(|_| self.shown != Shown::Original);

        ui.painter().rect_filled(image, 0.0, background);
        // The scene takes its size from this.
        ui.image((artwork.unwrap_or(&self.photo).id(), self.size));
        if self.shown == Shown::Comparison && artwork.is_some() {
            let x = self.divider.show(ui, image, area);
            let (left, _) = image.split_left_right_at_x(x);
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

            let painter = ui.painter().with_clip_rect(left);
            painter.rect_filled(image, 0.0, background);
            painter.image(self.photo.id(), image, whole, Color32::WHITE);
        }
        ui.painter().rect_stroke(image, 0.0, outline, StrokeKind::Outside);
    }
}
