//! Tells the user how to begin.

use std::path::PathBuf;

use eframe::egui::{
    Align2, Color32, ColorImage, Context, FontId, Id, Image, LayerId, Order, Rect, Spinner, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, vec2,
};
use egui_phosphor::regular as icons;

use crate::{
    action::{Action, ActionState},
    buttons::{Look, action_button},
    menu::show_recent,
    theme::ACCENT,
};

/// An artwork of this application, made from a photo by NASA (Apollo 17, public domain).
static EXAMPLE: &[u8] = include_bytes!("../assets/earth.jpg");

/// Sides between which the example is drawn. There is none if it would be smaller.
const EXAMPLE_SIDE: [f32; 2] = [120.0, 300.0];

/// Height of the text and the buttons, of the title above the recent photos, and of each photo.
const TEXT_HEIGHT: f32 = 152.0;
const RECENT_TITLE_HEIGHT: f32 = 48.0;
const RECENT_HEIGHT: f32 = 32.0;

/// The example that is shown while there is no photo.
#[derive(Default)]
pub struct Example(Option<TextureHandle>);

impl Example {
    fn show(&mut self, ui: &mut Ui, side: f32) {
        let texture = self.0.get_or_insert_with(|| load_example(ui.ctx()));
        let image = Image::new((texture.id(), vec2(side, side)));

        ui.add(image.corner_radius(12).alt_text("The Earth, drawn with words"));
    }
}

fn load_example(context: &Context) -> TextureHandle {
    let image = image::load_from_memory(EXAMPLE).expect("the example is a valid image").to_rgb8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = ColorImage::from_rgb(size, &image);

    context.load_texture("example", pixels, TextureOptions::LINEAR)
}

/// Fills the image area while there is no photo. Returns the chosen action.
pub fn show(
    ui: &mut Ui,
    example: &mut Example,
    state: &ActionState,
    recent: &[PathBuf],
) -> Option<Action> {
    let recent_height = if recent.is_empty() {
        0.0
    } else {
        RECENT_TITLE_HEIGHT + RECENT_HEIGHT * recent.len() as f32
    };
    let text_height = TEXT_HEIGHT + recent_height;
    let free = ui.available_height() - text_height - 48.0;
    let side = if free < EXAMPLE_SIDE[0] { 0.0 } else { free.min(EXAMPLE_SIDE[1]) };

    ui.vertical_centered(|ui| {
        ui.add_space(((ui.available_height() - side - text_height) / 2.0).max(16.0));
        if side > 0.0 {
            example.show(ui, side);
            ui.add_space(16.0);
        }
        ui.heading("Turn a photo into words");
        ui.label("Open a photo or drop one here");
        ui.add_space(8.0);
        let open = action_button(ui, Action::OpenPhoto, state, Look::Primary);
        let open = open.or(action_button(ui, Action::TakePhoto, state, Look::Labelled));

        if recent.is_empty() {
            return open;
        }
        ui.add_space(20.0);
        ui.weak("Recent photos");
        open.or(show_recent(ui, recent))
    })
    .inner
}

/// Fills the image area while the first photo is loading.
pub fn show_loading(ui: &mut Ui) {
    ui.centered_and_justified(|ui| ui.add(Spinner::new().size(40.0)));
}

/// Shows that files can be dropped, while the user drags them over the window.
pub fn show_drop_hint(context: &Context, area: Rect) {
    if context.input(|input| input.raw.hovered_files.is_empty()) {
        return;
    }

    let painter = context.layer_painter(LayerId::new(Order::Foreground, Id::unique("drop hint")));
    let accent = Stroke::new(3.0, ACCENT);
    let target = area.shrink(16.0);

    painter.rect_filled(area, 0.0, Color32::from_black_alpha(180));
    painter.rect_stroke(target, 12.0, accent, StrokeKind::Inside);
    for (offset, text, size) in
        [(-28.0, icons::DOWNLOAD_SIMPLE, 48.0), (24.0, "Drop a photo or a font", 18.0)]
    {
        painter.text(
            target.center() + vec2(0.0, offset),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(size),
            Color32::WHITE,
        );
    }
}
