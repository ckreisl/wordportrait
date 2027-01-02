//! Lets the user choose files, with a dialog or by dropping them.

use std::path::{Path, PathBuf};

use eframe::egui::Context;
use egui_file_dialog::{DialogState, FileDialog, Filter};
use wordportrait_files::{OutputFormat, PHOTO_EXTENSIONS};

use crate::file_dialog;

const IMAGE_FILTER: &str = "Images";
const FONT_FILTER: &str = "Fonts";
const FONT_EXTENSIONS: [&str; 2] = ["ttf", "otf"];

/// Names and extensions of the file types an artwork can be saved as.
const SAVE_TYPES: [(OutputFormat, &str, &str); 5] = [
    (OutputFormat::Png, "PNG image", "png"),
    (OutputFormat::Jpeg, "JPEG image", "jpg"),
    (OutputFormat::Svg, "SVG vector graphic", "svg"),
    (OutputFormat::Mp4, "MP4 video", "mp4"),
    (OutputFormat::Gif, "GIF animation", "gif"),
];

/// A file the user has chosen, by purpose.
pub enum Picked {
    /// A photo to open.
    Photo(PathBuf),
    /// A font to use.
    Font(PathBuf),
    /// Where to save the artwork.
    Target(PathBuf),
}

/// The file dialog and what it is currently open for.
pub struct Picker {
    dialog: FileDialog,
    wrap: fn(PathBuf) -> Picked,
}

impl Default for Picker {
    fn default() -> Self {
        let dialog = file_dialog::new()
            .add_file_filter(IMAGE_FILTER, Filter::new(is_photo))
            .add_file_filter(FONT_FILTER, Filter::new(is_font));
        let dialog = SAVE_TYPES.iter().fold(dialog, |dialog, (_, name, extension)| {
            dialog.add_save_extension(name, extension)
        });

        Self { dialog, wrap: Picked::Photo }
    }
}

impl Picker {
    /// Asks for a photo.
    pub fn ask_photo(&mut self) {
        self.ask("Open photo", IMAGE_FILTER, Picked::Photo);
    }

    /// Asks for a font.
    pub fn ask_font(&mut self) {
        self.ask("Choose font", FONT_FILTER, Picked::Font);
    }

    /// Asks where to save the artwork made from `photo`, and suggests a format.
    pub fn ask_target(&mut self, photo: &Path, format: OutputFormat) {
        let (_, name, extension) = SAVE_TYPES
            .into_iter()
            .find(|(listed, ..)| *listed == format)
            .expect("all formats are listed");
        let stem = photo.file_stem().unwrap_or_default().to_string_lossy();
        let config = self.dialog.config_mut();

        config.title = Some("Save artwork".to_owned());
        config.default_file_name = format!("{stem}_words.{extension}");
        config.default_save_extension = Some(name.to_owned());
        if let Some(folder) = photo.parent().filter(|folder| folder.is_dir()) {
            config.initial_directory = folder.to_path_buf();
        }

        self.wrap = Picked::Target;
        self.dialog.save_file();
    }

    /// Draws the dialog and returns a file as soon as one is chosen.
    pub fn update(&mut self, context: &Context) -> Option<Picked> {
        self.dialog.update(context);

        self.dialog.take_picked().map(self.wrap).or_else(|| dropped(context))
    }

    /// Whether the dialog covers the application.
    pub fn is_open(&self) -> bool {
        matches!(self.dialog.state(), DialogState::Open)
    }

    fn ask(&mut self, title: &str, filter: &str, wrap: fn(PathBuf) -> Picked) {
        self.wrap = wrap;

        let config = self.dialog.config_mut();
        config.title = Some(title.to_owned());
        config.default_file_filter = Some(filter.to_owned());
        self.dialog.pick_file();
    }
}

/// The last part of a path, for showing it to the user.
pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn dropped(context: &Context) -> Option<Picked> {
    let path = context
        .input(|input| input.raw.dropped_files.first().map(|file| file.path().to_path_buf()))?;

    Some(if is_font(&path) { Picked::Font(path) } else { Picked::Photo(path) })
}

fn is_photo(path: &Path) -> bool {
    has_extension(path, &PHOTO_EXTENSIONS)
}

fn is_font(path: &Path) -> bool {
    has_extension(path, &FONT_EXTENSIONS)
}

/// Ignores case, as many cameras write `IMG_1234.JPG`.
fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .is_some_and(|name| extensions.iter().any(|extension| name.eq_ignore_ascii_case(extension)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_recognised_by_extension() {
        assert!(is_photo(Path::new("a/IMG_1234.JPG")));
        assert!(is_photo(Path::new("b.webp")));
        assert!(!is_photo(Path::new("b.ttf")));
        assert!(is_font(Path::new("a/b.TTF")));
        assert!(is_font(Path::new("b.otf")));
        assert!(!is_font(Path::new("ttf")));
        assert!(!is_font(Path::new("b.png")));
    }
}
