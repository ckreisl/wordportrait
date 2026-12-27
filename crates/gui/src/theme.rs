//! Fonts, colours and spacing.

use eframe::egui::{
    Color32, Context, FontDefinitions, FontId, Frame, IconData, Margin, Style, TextStyle, Theme,
    Visuals, vec2,
};
use egui_phosphor::Variant;
use wordportrait_core::Font;

/// Side of the window icon in pixels.
const ICON_SIDE: usize = 128;

/// Prepares the look of the application for both themes.
pub fn apply(context: &Context) {
    let mut fonts = FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, Variant::Regular);
    context.set_fonts(fonts);

    context.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(8.0, 4.0);
        style.spacing.interact_size.y = 24.0;
        style.visuals.slider_trailing_fill = true;

        let sizes = [
            (TextStyle::Small, 11.5),
            (TextStyle::Body, 13.5),
            (TextStyle::Button, 13.5),
            (TextStyle::Heading, 20.0),
        ];
        for (text_style, size) in sizes {
            style.text_styles.insert(text_style, FontId::proportional(size));
        }
    });

    // The default labels are too faint to read comfortably.
    context.style_mut_of(Theme::Dark, |style| {
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(190);
        style.visuals.error_fg_color = Color32::from_rgb(255, 120, 110);
    });
    context.style_mut_of(Theme::Light, |style| {
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(50);
        style.visuals.error_fg_color = Color32::from_rgb(180, 30, 20);
    });

    // These keys zoom the image. The interface has its own menu for that.
    context.options_mut(|options| options.zoom_with_keyboard = false);
}

/// Colour of messages about something that worked.
pub fn success_color(visuals: &Visuals) -> Color32 {
    if visuals.dark_mode {
        Color32::from_rgb(110, 210, 130)
    } else {
        Color32::from_rgb(20, 120, 50)
    }
}

/// The area around the image.
pub fn canvas_frame(visuals: &Visuals) -> Frame {
    Frame::new().fill(Color32::from_gray(if visuals.dark_mode { 18 } else { 215 }))
}

/// Keeps scrolled contents clear of the scroll bar.
pub fn scroll_frame() -> Frame {
    Frame::new().inner_margin(Margin { right: 10, bottom: 8, ..Margin::ZERO })
}

/// The space around the contents of menu bar, toolbar and status bar.
pub fn bar_frame(style: &Style) -> Frame {
    Frame::side_top_panel(style).inner_margin(vec2(8.0, 5.0))
}

/// The window icon: a W on a dark square.
pub fn window_icon() -> IconData {
    let letter = Font::default().rasterize("W", ICON_SIDE as f32 * 0.75);
    let left = (ICON_SIDE - letter.width.min(ICON_SIDE)) / 2;
    let top = (ICON_SIDE - letter.height.min(ICON_SIDE)) / 2;

    let mut rgba = [24, 60, 90, 255].repeat(ICON_SIDE * ICON_SIDE);
    for y in 0..letter.height.min(ICON_SIDE) {
        for (x, &coverage) in letter.row(y).iter().take(ICON_SIDE).enumerate() {
            let pixel = &mut rgba[((top + y) * ICON_SIDE + left + x) * 4..][..3];
            for value in pixel {
                *value += ((255 - u32::from(*value)) * u32::from(coverage) / 255) as u8;
            }
        }
    }

    IconData { rgba, width: ICON_SIDE as u32, height: ICON_SIDE as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_has_a_letter_on_a_plain_background() {
        let icon = window_icon();

        assert_eq!(icon.rgba.len(), ICON_SIDE * ICON_SIDE * 4);
        assert_eq!(icon.rgba[..4], [24, 60, 90, 255]);
        assert!(icon.rgba.as_chunks().0.contains(&[255; 4]));
    }
}
