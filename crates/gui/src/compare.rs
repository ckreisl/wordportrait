//! The line that divides the image into photo and artwork.

use eframe::egui::{
    Align2, Color32, CursorIcon, EventFilter, FontId, Key, LayerId, Order, Painter, Rect, Response,
    Sense, Stroke, Ui, WidgetInfo, accesskit, emath::TSTransform, pos2, vec2,
};
use egui_phosphor::regular as icons;

use crate::badge;

/// Distance from the line, in points, at which it can still be grabbed.
const GRAB_DISTANCE: f32 = 12.0;

/// How far an arrow key moves the line, as a share of the window area.
const KEY_STEP: f32 = 0.02;

const KNOB_RADIUS: f32 = 14.0;
const DARK: Color32 = Color32::from_gray(40);

/// Remembers where the line is.
#[derive(Debug, Default)]
pub struct Divider {
    /// Position within the window area from 0 to 1, so that the line stays within
    /// reach while the image moves below it. Unset until the line is first shown.
    fraction: Option<f32>,
}

impl Divider {
    /// Lets the user move the line and draws it with its labels.
    ///
    /// `ui` belongs to the scene that contains `image`, and `area` is the part of the
    /// window that shows the scene. Returns the horizontal position within the scene.
    pub fn show(&mut self, ui: &Ui, image: Rect, area: Rect) -> f32 {
        let to_window = ui.ctx().layer_transform_to_global(ui.layer_id()).unwrap_or_default();
        let stage = Stage { to_window, visible: (to_window * image).intersect(area), area };
        if !stage.visible.is_positive() {
            return image.center().x;
        }

        let response = stage.sense(ui, self.position(&stage));
        if let Some(x) = stage.wanted_position(ui, &response, self.position(&stage)) {
            self.fraction = Some(stage.fraction(x));
        }
        // From now on the line keeps its place in the window.
        let x = self.position(&stage);
        self.fraction.get_or_insert(stage.fraction(x));

        let layer = LayerId::new(Order::Middle, ui.scope_id().with("divider"));
        let painter = ui.ctx().layer_painter(layer).with_clip_rect(area);
        paint_labels(&painter, stage.visible, x);
        paint_line(&painter, stage.visible, x, line_color(ui, &response));

        (to_window.inverse() * pos2(x, 0.0)).x
    }

    /// Horizontal position in the window. The line never leaves the image.
    fn position(&self, stage: &Stage) -> f32 {
        let Stage { visible, area, .. } = stage;
        let wanted = self.fraction.map(|fraction| area.left() + fraction * area.width());

        wanted.unwrap_or(visible.center().x).clamp(visible.left(), visible.right())
    }
}

/// Where the image currently is in the window.
struct Stage {
    /// Leads from the scene to the window.
    to_window: TSTransform,
    /// Visible part of the image, in the window.
    visible: Rect,
    /// Part of the window that shows the scene.
    area: Rect,
}

impl Stage {
    /// Makes the line at `x` react to pointer and keyboard.
    fn sense(&self, ui: &Ui, x: f32) -> Response {
        let line = Rect::from_x_y_ranges(x..=x, self.visible.y_range());
        let target = self.to_window.inverse() * line.expand2(vec2(GRAB_DISTANCE, 0.0));
        let share = f64::from((x - self.visible.left()) / self.visible.width());

        let response = ui
            .interact(target, ui.scope_id().with("divider"), Sense::click_and_drag())
            .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
        response.widget_info(|| WidgetInfo::slider(true, share, "Comparison line"));
        self.locate(&response);

        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        // Otherwise the arrow keys would lead to the next button.
        let filter = EventFilter { horizontal_arrows: true, ..EventFilter::default() };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));

        response
    }

    /// Tells screen readers the place in the window. They would get the one in the scene.
    fn locate(&self, response: &Response) {
        let rect = self.to_window * response.rect;
        let bounds = accesskit::Rect {
            x0: rect.left().into(),
            y0: rect.top().into(),
            x1: rect.right().into(),
            y1: rect.bottom().into(),
        };

        response.ctx.accesskit_node_builder(response.id, |node| node.set_bounds(bounds));
    }

    /// Where the user has just moved the line that was at `x`, if at all.
    fn wanted_position(&self, ui: &Ui, response: &Response, x: f32) -> Option<f32> {
        let wanted = if response.double_clicked() {
            Some(self.visible.center().x)
        } else if response.dragged() {
            response.interact_pointer_pos().map(|pointer| (self.to_window * pointer).x)
        } else {
            let steps = if response.has_focus() { arrow_steps(ui) } else { 0.0 };
            (steps != 0.0).then(|| x + steps * KEY_STEP * self.area.width())
        };

        wanted.map(|x| x.clamp(self.visible.left(), self.visible.right()))
    }

    fn fraction(&self, x: f32) -> f32 {
        (x - self.area.left()) / self.area.width()
    }
}

/// Presses of the right arrow key minus those of the left one.
fn arrow_steps(ui: &Ui) -> f32 {
    ui.input(|input| {
        input.num_presses(Key::ArrowRight) as f32 - input.num_presses(Key::ArrowLeft) as f32
    })
}

/// The line stands out while it can be moved.
fn line_color(ui: &Ui, response: &Response) -> Color32 {
    if response.has_focus() || response.hovered() || response.dragged() {
        ui.visuals().selection.bg_fill
    } else {
        Color32::WHITE
    }
}

fn paint_labels(painter: &Painter, visible: Rect, x: f32) {
    let (photo, artwork) = visible.split_left_right_at_x(x);

    badge::show(painter, photo, Align2::LEFT_TOP, "Original");
    badge::show(painter, artwork, Align2::RIGHT_TOP, "Words");
}

/// Draws the line with a dark border, so that it is visible on every image.
fn paint_line(painter: &Painter, visible: Rect, x: f32, color: Color32) {
    let knob = pos2(x, visible.center().y);

    painter.vline(x, visible.y_range(), Stroke::new(4.0, Color32::from_black_alpha(120)));
    painter.vline(x, visible.y_range(), Stroke::new(2.0, color));
    painter.circle(knob, KNOB_RADIUS, Color32::WHITE, Stroke::new(2.0, color));
    painter.circle_stroke(
        knob,
        KNOB_RADIUS + 1.5,
        Stroke::new(1.0, Color32::from_black_alpha(120)),
    );

    let font = FontId::proportional(18.0);
    painter.text(knob, Align2::CENTER_CENTER, icons::ARROWS_LEFT_RIGHT, font, DARK);
}
