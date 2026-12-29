//! Desktop application for wordportrait.
//!
//! [`App`] owns all state and connects the other modules. Slow work never runs
//! on its thread: [`worker`] renders, and [`files`] loads and saves.
//!
//! Everything the user can do is an [`action`]. The modules that draw a part of
//! the window return the action that was asked for, and [`App`] performs it, so
//! menus, toolbar and shortcuts always agree.

mod action;
mod app;
mod badge;
mod balance;
mod buttons;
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
mod weights;
mod welcome;
mod worker;

pub use app::App;
pub use platform::event_loop_hook;
pub use theme::window_icon;
