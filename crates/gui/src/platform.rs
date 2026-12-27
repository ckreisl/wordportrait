//! Works around problems of single platforms.

use eframe::EventLoopBuilderHook;

/// Chooses how the application talks to the display server. `None` leaves the
/// choice to the window library.
///
/// The Wayland server of WSL can crash while a window with a photo is resized,
/// which ends the application. Its X11 server owns the pixels it shows, so it
/// cannot read them while their size changes.
#[cfg(target_os = "linux")]
pub fn event_loop_hook() -> Option<EventLoopBuilderHook> {
    use egui_winit::winit::platform::x11::EventLoopBuilderExtX11;

    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let needs_x11 = is_set("WSL_DISTRO_NAME") && is_set("DISPLAY");

    needs_x11.then(|| -> EventLoopBuilderHook {
        Box::new(|builder| {
            builder.with_x11();
        })
    })
}

/// Other platforms have only one display server.
#[cfg(not(target_os = "linux"))]
pub fn event_loop_hook() -> Option<EventLoopBuilderHook> {
    None
}
