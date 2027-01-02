//! Desktop application for wordportrait.
//!
//! [`App`] owns the window state. Background threads render the artwork and handle
//! file operations so the window stays responsive during an export.
//!
//! Menus, toolbar buttons and keyboard shortcuts return the same actions for
//! [`App`] to perform.

mod action;
mod app;
mod badge;
mod balance;
mod buttons;
mod camera;
mod canvas;
mod compare;
mod dialog;
mod export;
mod file_dialog;
mod files;
mod hints;
mod history;
mod menu;
mod notice;
mod panel;
mod photo;
mod picker;
mod platform;
mod preview;
mod recent;
mod renderer;
mod rows;
mod settings;
mod status;
mod task;
mod theme;
mod toolbar;
mod webcam;
mod weights;
mod welcome;
mod worker;

pub use app::App;
pub use platform::event_loop_hook;
pub use theme::window_icon;
