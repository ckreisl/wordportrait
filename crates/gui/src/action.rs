//! Describes everything the user can do.

use eframe::egui::{Context, Key, KeyboardShortcut, Modifiers};
use egui_phosphor::regular as icons;

use crate::canvas::Shown;

/// Something the user can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Choose a photo.
    OpenPhoto,
    /// Take a photo with a camera.
    TakePhoto,
    /// Open the recent photo at this position of the list.
    OpenRecent(usize),
    /// Forget all recent photos.
    ClearRecent,
    /// Save the finished artwork.
    SaveArtwork,
    /// Set up an animation of the artwork and save it.
    ExportAnimation,
    /// Stop the export that is running.
    CancelExport,
    /// Close the application.
    Quit,
    /// Take back the last change of a setting.
    Undo,
    /// Repeat a change that was taken back.
    Redo,
    /// Draw the image with the current settings.
    Render,
    /// Choose whether changed settings are rendered at once.
    ToggleAutoRender,
    /// Choose a font file.
    OpenFont,
    /// Return all settings to their defaults.
    ResetSettings,
    /// Show photo and artwork side by side, divided by a movable line.
    ToggleCompare,
    /// Switch between the artwork and the photo.
    ToggleOriginal,
    /// Show or hide the settings panel.
    TogglePanel,
    /// Enlarge the view.
    ZoomIn,
    /// Shrink the view.
    ZoomOut,
    /// Show the whole image.
    ZoomToFit,
    /// Show one photo pixel per screen pixel.
    ZoomToActualSize,
    /// List all shortcuts.
    ShowShortcuts,
    /// Show information about the application.
    ShowAbout,
}

/// What decides which actions are available.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActionState {
    /// Whether an artwork is ready to be saved.
    pub can_save: bool,
    /// Whether a change of the settings can be taken back.
    pub can_undo: bool,
    /// Whether a change that was taken back can be repeated.
    pub can_redo: bool,
    /// Whether a setting differs from its default.
    pub can_reset: bool,
    /// Whether the image does not show the current settings yet.
    pub can_render: bool,
    /// Whether changed settings are rendered at once.
    pub renders_automatically: bool,
    /// Whether a photo is open.
    pub has_photo: bool,
    /// Whether there is an artwork to look at, finished or not.
    pub has_artwork: bool,
    /// What the image area shows.
    pub shown: Shown,
    /// Whether the settings panel is visible.
    pub is_panel_open: bool,
}

impl ActionState {
    /// Whether `action` can be performed now.
    pub fn is_enabled(&self, action: Action) -> bool {
        match action {
            Action::SaveArtwork | Action::ExportAnimation => self.can_save,
            Action::Undo => self.can_undo,
            Action::Redo => self.can_redo,
            Action::ResetSettings => self.can_reset,
            Action::Render => self.can_render,
            Action::ToggleCompare => self.has_artwork,
            Action::ToggleOriginal
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomToFit
            | Action::ZoomToActualSize => self.has_photo,
            _ => true,
        }
    }

    /// Whether `action` is switched on, if it is a switch.
    pub fn is_on(&self, action: Action) -> Option<bool> {
        match action {
            Action::ToggleOriginal => Some(self.shown == Shown::Original),
            Action::ToggleCompare => Some(self.shown == Shown::Comparison),
            Action::TogglePanel => Some(self.is_panel_open),
            Action::ToggleAutoRender => Some(self.renders_automatically),
            _ => None,
        }
    }
}

const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

const fn command_shift(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), key)
}

/// All shortcuts. The first one of an action is shown to the user.
///
/// Matching ignores additional modifiers, so shortcuts with Shift come first.
pub const SHORTCUTS: [(KeyboardShortcut, Action); 18] = [
    (command_shift(Key::O), Action::ToggleOriginal),
    (command_shift(Key::Z), Action::Redo),
    (command(Key::O), Action::OpenPhoto),
    (command(Key::S), Action::SaveArtwork),
    (command(Key::E), Action::ExportAnimation),
    (command(Key::Z), Action::Undo),
    (command(Key::Y), Action::Redo),
    (command(Key::R), Action::Render),
    (KeyboardShortcut::new(Modifiers::NONE, Key::F5), Action::Render),
    (command(Key::D), Action::ToggleCompare),
    (command(Key::B), Action::TogglePanel),
    (command(Key::Plus), Action::ZoomIn),
    (command(Key::Equals), Action::ZoomIn),
    (command(Key::Minus), Action::ZoomOut),
    (command(Key::Num0), Action::ZoomToFit),
    (command(Key::Num1), Action::ZoomToActualSize),
    (command(Key::Q), Action::Quit),
    (KeyboardShortcut::new(Modifiers::NONE, Key::F1), Action::ShowShortcuts),
];

impl Action {
    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::OpenPhoto => "Open photo…",
            Self::TakePhoto => "Take photo…",
            Self::OpenRecent(_) => "Open recent",
            Self::ClearRecent => "Clear list",
            Self::SaveArtwork => "Save as…",
            Self::ExportAnimation => "Export animation…",
            Self::CancelExport => "Cancel export",
            Self::Quit => "Quit",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Render => "Render",
            Self::ToggleAutoRender => "Auto render",
            Self::OpenFont => "Choose font…",
            Self::ResetSettings => "Reset all settings",
            Self::ToggleCompare => "Compare",
            Self::ToggleOriginal => "Show original",
            Self::TogglePanel => "Settings panel",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::ZoomToFit => "Fit to window",
            Self::ZoomToActualSize => "Actual size",
            Self::ShowShortcuts => "Keyboard shortcuts",
            Self::ShowAbout => "About Word Portrait",
        }
    }

    /// The symbol shown next to the name.
    pub fn icon(self) -> &'static str {
        match self {
            Self::OpenPhoto => icons::FOLDER_OPEN,
            Self::TakePhoto => icons::CAMERA,
            Self::OpenRecent(_) => icons::CLOCK_COUNTER_CLOCKWISE,
            Self::ClearRecent => icons::TRASH,
            Self::SaveArtwork => icons::FLOPPY_DISK,
            Self::ExportAnimation => icons::FILM_STRIP,
            Self::CancelExport => icons::X,
            Self::Quit => icons::SIGN_OUT,
            Self::Undo => icons::ARROW_U_UP_LEFT,
            Self::Redo => icons::ARROW_U_UP_RIGHT,
            Self::Render => icons::PLAY,
            Self::ToggleAutoRender => icons::LIGHTNING,
            Self::OpenFont => icons::TEXT_AA,
            Self::ResetSettings => icons::ARROW_COUNTER_CLOCKWISE,
            Self::ToggleCompare => icons::SQUARE_HALF,
            Self::ToggleOriginal => icons::IMAGE,
            Self::TogglePanel => icons::SIDEBAR_SIMPLE,
            Self::ZoomIn => icons::MAGNIFYING_GLASS_PLUS,
            Self::ZoomOut => icons::MAGNIFYING_GLASS_MINUS,
            Self::ZoomToFit => icons::CORNERS_OUT,
            Self::ZoomToActualSize => icons::NUMBER_SQUARE_ONE,
            Self::ShowShortcuts => icons::KEYBOARD,
            Self::ShowAbout => icons::INFO,
        }
    }

    /// The main shortcut, written the way the operating system does it.
    pub fn shortcut_text(self, context: &Context) -> Option<String> {
        let (shortcut, _) = SHORTCUTS.iter().find(|(_, action)| *action == self)?;

        Some(context.format_shortcut(shortcut))
    }

    /// The available action whose shortcut was just pressed.
    pub fn pressed(context: &Context, state: &ActionState) -> Option<Self> {
        // Text fields have their own undo.
        let is_typing = context.text_edit_focused();
        let is_for_text = |action| is_typing && matches!(action, Self::Undo | Self::Redo);

        // Unavailable actions are sorted out last. Otherwise a shortcut with Shift
        // would trigger the one without it.
        SHORTCUTS
            .iter()
            .filter(|(_, action)| !is_for_text(*action))
            .find(|(shortcut, _)| context.input_mut(|input| input.consume_shortcut(shortcut)))
            .map(|&(_, action)| action)
            .filter(|&action| state.is_enabled(action))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shortcut_has_one_meaning() {
        for (index, (shortcut, _)) in SHORTCUTS.iter().enumerate() {
            let others = &SHORTCUTS[index + 1..];

            assert!(others.iter().all(|(other, _)| other != shortcut), "{shortcut:?}");
        }
    }

    #[test]
    fn shortcuts_with_shift_come_first() {
        assert!(SHORTCUTS.is_sorted_by_key(|(shortcut, _)| !shortcut.modifiers.shift));
    }
}
