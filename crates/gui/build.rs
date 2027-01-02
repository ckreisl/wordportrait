//! Gives the Windows program its icon, and lets the macOS program start on old systems.
//!
//! Explorer reads the icon from the file itself.

fn main() -> std::io::Result<()> {
    println!("cargo::rerun-if-changed=../../packaging/icon.ico");

    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("../../packaging/icon.ico").compile()?;

    // `cameras` uses `AVCaptureDeviceTypeExternal`, which macOS has since version 14. Without
    // this, older systems refuse to start the program.
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "macos") {
        println!("cargo::rustc-link-arg-bins=-Wl,-weak_framework,AVFoundation");
    }

    Ok(())
}
