//! The form that sets up an animation before it is saved.

use eframe::egui::{Align, Checkbox, ComboBox, Layout, Slider, Ui};
use wordportrait_core::{AnimationConfig, FrameSize, Style};
use wordportrait_files::OutputFormat;

use crate::{
    dialog::Decision,
    hints,
    rows::{Row, control_width, info_icon, short},
    theme,
};

const STYLES: [(Style, &str); 3] = [
    (Style::Scatter, "Large to small, scattered"),
    (Style::Sweep, "Top to bottom"),
    (Style::Passes, "Large to small, size by size"),
];

const SHAPES: [(FrameSize, &str); 4] = [
    (FrameSize::Photo, "Like the photo"),
    (FrameSize::Phone, "Phone, 1080 × 1920"),
    (FrameSize::Portrait, "Portrait, 1080 × 1350"),
    (FrameSize::Square, "Square, 1080 × 1080"),
];

/// The settings of the dialog. They stay until the application is closed.
pub struct Export {
    /// The type of the file.
    pub format: OutputFormat,
    /// What the animation looks like.
    pub config: AnimationConfig,
}

impl Default for Export {
    fn default() -> Self {
        Self { format: OutputFormat::Mp4, config: AnimationConfig::default() }
    }
}

impl Export {
    /// Draws the content of the dialog. Returns nothing until the user has decided.
    pub fn show(&mut self, ui: &mut Ui) -> Option<Decision> {
        ui.heading("Export animation");
        ui.add_space(8.0);
        self.show_choices(ui);
        self.show_timing(ui);
        ui.add_space(12.0);

        show_buttons(ui)
    }

    fn show_choices(&mut self, ui: &mut Ui) {
        let format = Row {
            name: "Format",
            hint: hints::ANIMATION_FORMAT,
            value: &mut self.format,
            default: Self::default().format,
        };
        format.show(ui, |ui, format| {
            ui.horizontal(|ui| {
                ui.selectable_value(format, OutputFormat::Mp4, "MP4 video");
                ui.selectable_value(format, OutputFormat::Gif, "GIF image");
            })
            .response
        });

        let default = AnimationConfig::default();
        let shape = Row {
            name: "Shape",
            hint: hints::ANIMATION_SHAPE,
            value: &mut self.config.frame_size,
            default: default.frame_size,
        };
        show_list(ui, shape, &SHAPES);

        let style = Row {
            name: "Words appear",
            hint: hints::ANIMATION_STYLE,
            value: &mut self.config.style,
            default: default.style,
        };
        show_list(ui, style, &STYLES);
    }

    fn show_timing(&mut self, ui: &mut Ui) {
        let default = AnimationConfig::default();

        let duration = Row {
            name: "Build-up",
            hint: hints::ANIMATION_DURATION,
            value: &mut self.config.duration,
            default: default.duration,
        };
        duration.show_slider(ui, AnimationConfig::DURATION, seconds);

        let hold = Row {
            name: "Hold",
            hint: hints::ANIMATION_HOLD,
            value: &mut self.config.hold,
            default: default.hold,
        };
        hold.show_slider(ui, AnimationConfig::HOLD, seconds);

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.config.boomerang, "Play backwards at the end");
            info_icon(ui, "Play backwards", hints::ANIMATION_BOOMERANG);
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.config.reveal, "Start with the photo");
            info_icon(ui, "Start with the photo", hints::ANIMATION_REVEAL);
        });
        ui.horizontal(|ui| {
            let zoom_enabled = can_zoom(self.format);
            let zoom = Checkbox::new(&mut self.config.zoom, "Zoom out from a word (MP4 only)");
            ui.add_enabled(zoom_enabled, zoom);
            info_icon(ui, "Zoom out", hints::ANIMATION_ZOOM);
        });
        // The players of videos decide this themselves.
        let is_gif = self.format == OutputFormat::Gif;
        ui.add_enabled(is_gif, Checkbox::new(&mut self.config.repeat, "Repeat forever (GIF only)"));
    }
}

fn seconds(slider: Slider<'_>) -> Slider<'_> {
    slider.suffix(" s").max_decimals(1).custom_formatter(|value, _| short(value))
}

fn show_list<T: Copy + PartialEq>(ui: &mut Ui, row: Row<'_, T>, options: &[(T, &str)]) {
    let id = row.name;

    row.show(ui, |ui, value| {
        let name = options.iter().find(|(option, _)| option == value).map_or("", |(_, name)| name);
        let list = ComboBox::from_id_salt(id).selected_text(name).width(control_width(ui));

        list.show_ui(ui, |ui| {
            for &(option, name) in options {
                ui.selectable_value(value, option, name);
            }
        })
        .response
    });
}

fn show_buttons(ui: &mut Ui) -> Option<Decision> {
    // This side is filled from right to left.
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        let export = ui
            .scope(|ui| {
                theme::emphasize(ui.visuals_mut());
                ui.button("Choose file…")
            })
            .inner
            .clicked()
            .then_some(Decision::Export);
        let cancel = ui.button("Cancel").clicked().then_some(Decision::Close);

        export.or(cancel)
    })
    .inner
}

/// With a moving camera, GIF files become too large to share.
pub fn can_zoom(format: OutputFormat) -> bool {
    format == OutputFormat::Mp4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_videos_zoom() {
        assert!(can_zoom(OutputFormat::Mp4));
        assert!(!can_zoom(OutputFormat::Gif));
        assert!(!can_zoom(OutputFormat::Png));
    }
}
