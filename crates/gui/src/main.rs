//! Starts the desktop application, optionally with a photo.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{env, path::PathBuf};

use eframe::egui::ViewportBuilder;
use wordportrait_gui::{App, event_loop_hook, window_icon};

fn main() -> eframe::Result {
    let photo = env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("wordportrait")
            .with_icon(window_icon())
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([760.0, 480.0]),
        event_loop_builder: event_loop_hook(),
        ..Default::default()
    };

    eframe::run_native(
        "Word Portrait",
        options,
        Box::new(|context| {
            Ok(Box::new(App::new(&context.egui_ctx, photo).with_storage(context.storage)))
        }),
    )
}
