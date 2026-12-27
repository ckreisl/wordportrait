//! Names what the image area shows, in small rounded labels on top of it.

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Vec2, vec2};

/// Free space between a badge and the edge it is attached to.
const GAP: f32 = 12.0;

/// Draws `text` into the corner or side of `area` that `anchor` names.
///
/// Draws nothing when the badge would not fit, so that it never covers what is
/// next to `area`.
pub fn show(painter: &Painter, area: Rect, anchor: Align2, text: &str) {
    let text = painter.layout_no_wrap(text.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let inside = area.shrink(GAP);
    let size = text.size() + vec2(20.0, 10.0);
    if !fits(size, inside) {
        return;
    }

    let position: Pos2 = anchor.pos_in_rect(&inside);
    let badge = anchor.anchor_size(position, size);

    painter.rect_filled(badge, badge.height() / 2.0, Color32::from_black_alpha(190));
    painter.galley(badge.center() - text.size() / 2.0, text, Color32::WHITE);
}

fn fits(size: Vec2, area: Rect) -> bool {
    size.x <= area.width() && size.y <= area.height()
}
