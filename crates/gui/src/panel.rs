//! The panel that edits the settings.

use std::ops::RangeInclusive;

use eframe::egui::{
    Button, CollapsingHeader, ComboBox, DragValue, RichText, ScrollArea, Slider, TextEdit, Ui, vec2,
};
use egui_phosphor::regular as icons;
use wordportrait_core::{ColorMode, MAX_DETAIL, RenderConfig};

use crate::{
    action::{Action, ActionState},
    balance,
    buttons::{Look, action_button, name_button},
    hints,
    photo::Photo,
    rows::{Row, control_width, info_icon, percent, section, short},
    settings::{NamedFont, Settings},
    theme,
    worker::Finished,
};

/// Photo width and height in pixels.
type Size = [usize; 2];

/// From perfectly even areas to almost any area.
const UNEVENNESS: RangeInclusive<f32> = 1.0..=10_000.0;

/// Fills a panel with all settings and returns the chosen action.
pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    state: &ActionState,
    photo: Option<&Photo>,
    finished: Option<&Finished>,
) -> Option<Action> {
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            theme::scroll_frame()
                .show(ui, |ui| show_all(ui, settings, state, photo, finished))
                .inner
        })
        .inner
}

fn show_all(
    ui: &mut Ui,
    settings: &mut Settings,
    state: &ActionState,
    photo: Option<&Photo>,
    finished: Option<&Finished>,
) -> Option<Action> {
    let default = Settings::default_for(photo).config;
    let photo = photo.map(|photo| photo.canvas.photo_size());

    show_words(ui, settings);
    let font = show_font(ui, &mut settings.font);
    show_colors(ui, &mut settings.config, &default);
    show_layout(ui, &mut settings.config, &default, photo);
    show_output(ui, &mut settings.config, &default, photo);

    ui.add_space(8.0);
    CollapsingHeader::new("Advanced").show_unindented(ui, |ui| {
        balance::show(ui, settings, finished);
        show_advanced(ui, &mut settings.config, &default);
    });

    ui.add_space(12.0);
    font.or(action_button(ui, Action::ResetSettings, state, Look::Labelled))
}

fn show_words(ui: &mut Ui, settings: &mut Settings) {
    ui.add_space(4.0);
    let label = ui
        .horizontal(|ui| {
            let label = ui.label(RichText::new("Words, one per line").strong());
            info_icon(ui, "Words", hints::WORDS);
            label
        })
        .inner;
    let editor = TextEdit::multiline(&mut settings.text)
        .desired_rows(4)
        .desired_width(f32::INFINITY)
        .hint_text("Names, places, a favorite quote…");
    ui.add(editor).labelled_by(label.id);

    if let Some(problem) = settings.word_problem() {
        let color = ui.visuals().error_fg_color;
        ui.label(RichText::new(problem).color(color));
    }
}

fn show_font(ui: &mut Ui, font: &mut NamedFont) -> Option<Action> {
    let name = font.name.clone();
    let mut action = None;

    let row = Row { name: "Font", hint: hints::FONT, value: font, default: NamedFont::default() };
    row.show(ui, |ui, _| {
        let size = vec2(control_width(ui), ui.spacing().interact_size.y);
        let button = Button::new((icons::TEXT_AA, name.as_str())).truncate();

        ui.horizontal(|ui| {
            let response = ui.add_sized(size, button);
            name_button(&response, &format!("Choose font, now {name}"));
            action = response.clicked().then_some(Action::OpenFont);
        })
        .response
    });
    action
}

fn show_colors(ui: &mut Ui, config: &mut RenderConfig, default: &RenderConfig) {
    section(ui, "Colors");

    let mode = Row {
        name: "Mode",
        hint: hints::MODE,
        value: &mut config.color_mode,
        default: default.color_mode,
    };
    mode.show(ui, |ui, mode| {
        ui.horizontal(|ui| {
            ui.selectable_value(mode, ColorMode::Grey, "Grey");
            ui.selectable_value(mode, ColorMode::Color, "Color");
        })
        .response
    });

    let background = Row {
        name: "Background",
        hint: hints::BACKGROUND,
        value: &mut config.background,
        default: default.background,
    };
    background.show(ui, |ui, color| {
        let response = ui.color_edit_button_srgb(color);
        ui.selectable_value(color, [0; 3], "Black");
        ui.selectable_value(color, [255; 3], "White");
        response
    });

    let brighten = Row {
        name: "Brighten",
        hint: hints::BRIGHTEN,
        value: &mut config.brighten,
        default: default.brighten,
    };
    brighten.show_slider(ui, 0.0..=1.0, percent);
}

fn show_layout(
    ui: &mut Ui,
    config: &mut RenderConfig,
    default: &RenderConfig,
    photo: Option<Size>,
) {
    section(ui, "Layout");

    let detail = Row {
        name: "Detail",
        hint: hints::DETAIL,
        value: &mut config.detail,
        default: default.detail,
    };
    detail.show_slider(ui, 1..=MAX_DETAIL, |slider| slider);
    if let Some([width, height]) = photo {
        let possible = config.effective_detail(width, height);
        if possible < config.detail as usize {
            ui.weak(format!("This photo is large, so detail {possible} is used."));
        }
    }

    let largest = Row {
        name: "Largest word",
        hint: hints::LARGEST_WORD,
        value: &mut config.start_size,
        default: default.start_size,
    };
    largest.show_slider(ui, 0.005..=0.3, |slider| percent(slider).logarithmic(true));

    let smallest = Row {
        name: "Smallest word",
        hint: hints::SMALLEST_WORD,
        value: &mut config.min_size,
        default: default.min_size,
    };
    smallest.show_slider(ui, 2.0..=30.0, |slider| {
        slider.suffix(" px").max_decimals(1).custom_formatter(|value, _| short(value))
    });
}

fn show_output(
    ui: &mut Ui,
    config: &mut RenderConfig,
    default: &RenderConfig,
    photo: Option<Size>,
) {
    section(ui, "Output");

    let automatic = photo.map(|[width, height]| config.effective_detail(width, height));
    let name = |scale: Option<u32>| {
        let name = scale.map_or_else(|| "Auto".to_owned(), |scale| format!("{scale}×"));
        let factor = scale.map(|scale| scale as usize).or(automatic);

        match (photo, factor) {
            (Some([width, height]), Some(factor)) => {
                format!("{name} ({} × {})", width * factor, height * factor)
            }
            _ => name,
        }
    };

    let size = Row {
        name: "Image size",
        hint: hints::IMAGE_SIZE,
        value: &mut config.scale,
        default: default.scale,
    };
    size.show(ui, |ui, scale| {
        let list =
            ComboBox::from_id_salt("scale").selected_text(name(*scale)).width(control_width(ui));

        list.show_ui(ui, |ui| {
            for option in std::iter::once(None).chain((1..=8).map(Some)) {
                ui.selectable_value(scale, option, name(option));
            }
        })
        .response
    });
}

fn show_advanced(ui: &mut Ui, config: &mut RenderConfig, default: &RenderConfig) {
    let steps = Row {
        name: "Size steps",
        hint: hints::SIZE_STEPS,
        value: &mut config.shrink,
        default: default.shrink,
    };
    steps.show_slider(ui, 0.02..=0.5, percent);

    let contrast = Row {
        name: "Contrast",
        hint: hints::CONTRAST,
        value: &mut config.min_contrast,
        default: default.min_contrast,
    };
    contrast.show_slider(ui, 0..=255, |slider| slider);

    show_unevenness(ui, config, default);

    let limit = Row {
        name: "Photo limit",
        hint: hints::PHOTO_LIMIT,
        value: &mut config.max_megapixels,
        default: default.max_megapixels,
    };
    limit.show(ui, |ui, limit| {
        ui.add(DragValue::new(limit).range(1.0..=500.0).suffix(" megapixels").max_decimals(0))
    });

    ui.horizontal(|ui| {
        ui.checkbox(&mut config.parallel, "Use all processor cores");
        info_icon(ui, "Processor cores", hints::PROCESSOR_CORES);
    });
}

fn show_unevenness(ui: &mut Ui, config: &mut RenderConfig, default: &RenderConfig) {
    ui.weak("Unevenness allowed under:");
    let large = Row {
        name: "Large words",
        hint: hints::UNEVENNESS_LARGE,
        value: &mut config.evenness_start,
        default: default.evenness_start,
    };
    large.show_slider(ui, UNEVENNESS, unevenness);

    let small = Row {
        name: "Small words",
        hint: hints::UNEVENNESS_SMALL,
        value: &mut config.evenness_end,
        default: default.evenness_end,
    };
    small.show_slider(ui, UNEVENNESS, unevenness);
}

/// Small values matter most, so they get as much of the slider as large ones.
fn unevenness(slider: Slider<'_>) -> Slider<'_> {
    slider.logarithmic(true).max_decimals(0)
}
