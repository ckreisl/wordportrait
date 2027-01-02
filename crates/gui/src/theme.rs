//! Fonts, colours and spacing.

use std::sync::Arc;

use eframe::egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, IconData,
    Margin, Style, TextStyle, Theme, Visuals, vec2,
};
use egui_phosphor::Variant;
use wordportrait_core::Font;

/// Side of the window icon in pixels.
const ICON_SIDE: usize = 128;

/// Marks the next step and nothing else. A lighter shade of the blue in the window icon.
pub const ACCENT: Color32 = Color32::from_rgb(43, 108, 162);
const ACCENT_HOVERED: Color32 = Color32::from_rgb(52, 120, 176);

const FONT_NAME: &str = "IBM Plex Sans";
static FONT: &[u8] = include_bytes!("../assets/IBMPlexSans-Regular.ttf");

/// Prepares the look of the application for both themes.
pub fn apply(context: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(FONT_NAME.to_owned(), Arc::new(FontData::from_static(FONT)));
    // The default fonts stay behind it for the characters it lacks.
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, FONT_NAME.to_owned());
    egui_phosphor::add_to_fonts(&mut fonts, Variant::Regular);
    context.set_fonts(fonts);

    context.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 4.0);
        style.spacing.button_padding = vec2(8.0, 4.0);
        style.spacing.interact_size.y = 28.0;
        style.visuals.slider_trailing_fill = true;
        style.visuals.window_corner_radius = CornerRadius::same(12);
        style.visuals.menu_corner_radius = CornerRadius::same(8);

        let sizes = [
            (TextStyle::Small, 12.0),
            (TextStyle::Body, 14.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Heading, 20.0),
        ];
        for (text_style, size) in sizes {
            style.text_styles.insert(text_style, FontId::proportional(size));
        }
    });

    // The default labels are too faint to read comfortably. Everything but the next step is
    // grey, so that the colours of the image are judged without others around them.
    context.style_mut_of(Theme::Dark, |style| {
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(190);
        style.visuals.weak_text_color = Some(Color32::from_gray(145));
        style.visuals.selection.bg_fill = Color32::from_gray(92);
        style.visuals.selection.stroke.color = Color32::WHITE;
        style.visuals.error_fg_color = Color32::from_rgb(255, 120, 110);
    });
    context.style_mut_of(Theme::Light, |style| {
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(50);
        style.visuals.weak_text_color = Some(Color32::from_gray(90));
        style.visuals.selection.bg_fill = Color32::from_gray(185);
        style.visuals.selection.stroke.color = Color32::BLACK;
        style.visuals.error_fg_color = Color32::from_rgb(180, 30, 20);
    });

    // These keys zoom the image. The interface has its own menu for that.
    context.options_mut(|options| options.zoom_with_keyboard = false);
}

/// Gives the buttons drawn next a strong colour, for the next step.
pub fn emphasize(visuals: &mut Visuals) {
    visuals.override_text_color = Some(Color32::WHITE);
    visuals.widgets.inactive.weak_bg_fill = ACCENT;
    visuals.widgets.hovered.weak_bg_fill = ACCENT_HOVERED;
    visuals.widgets.active.weak_bg_fill = ACCENT;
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
    Frame::new().inner_margin(Margin { right: 12, bottom: 8, ..Margin::ZERO })
}

/// The space around the contents of menu bar, toolbar and status bar.
pub fn bar_frame(style: &Style) -> Frame {
    Frame::side_top_panel(style).inner_margin(vec2(12.0, 4.0))
}

/// The space around the settings.
pub fn panel_frame(style: &Style) -> Frame {
    Frame::side_top_panel(style).inner_margin(Margin { left: 12, top: 4, ..Margin::ZERO })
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
