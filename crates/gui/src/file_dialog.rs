//! Makes the file dialog look like the rest of the application.

use eframe::egui::{Align2, Vec2};
use egui_file_dialog::{FileDialog, FileDialogLabels};
use egui_phosphor::regular as icons;

/// Creates a file dialog without filters.
pub fn new() -> FileDialog {
    FileDialog::new()
        .labels(labels())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_size([720.0, 420.0])
        .default_file_icon(icons::FILE)
        .default_folder_icon(icons::FOLDER)
        .device_icon(icons::HARD_DRIVE)
        .removable_device_icon(icons::USB)
        .parent_directory_icon(icons::ARROW_UP)
        .back_icon(icons::ARROW_LEFT)
        .forward_icon(icons::ARROW_RIGHT)
        .new_folder_icon(icons::FOLDER_PLUS)
        .menu_icon(icons::LIST)
        .search_icon(icons::MAGNIFYING_GLASS)
        .path_edit_icon(icons::PENCIL_SIMPLE)
        .err_icon(icons::WARNING_CIRCLE)
}

fn labels() -> FileDialogLabels {
    let with_icon = |icon: &str, name: &str| format!("{icon}  {name}");

    FileDialogLabels {
        open_button: "Open".to_owned(),
        save_button: "Save".to_owned(),
        cancel_button: "Cancel".to_owned(),
        reload: with_icon(icons::ARROW_CLOCKWISE, "Reload"),
        working_directory: with_icon(icons::ARROW_UP_RIGHT, "Go to working directory"),
        home_dir: with_icon(icons::HOUSE, "Home"),
        desktop_dir: with_icon(icons::DESKTOP, "Desktop"),
        documents_dir: with_icon(icons::FILES, "Documents"),
        downloads_dir: with_icon(icons::DOWNLOAD_SIMPLE, "Downloads"),
        audio_dir: with_icon(icons::MUSIC_NOTE, "Audio"),
        pictures_dir: with_icon(icons::IMAGE, "Pictures"),
        videos_dir: with_icon(icons::FILM_STRIP, "Videos"),
        pin_folder: with_icon(icons::PUSH_PIN, "Pin"),
        unpin_folder: with_icon(icons::PUSH_PIN_SLASH, "Unpin"),
        rename_pinned_folder: with_icon(icons::PENCIL_SIMPLE, "Rename"),
        ..FileDialogLabels::default()
    }
}
