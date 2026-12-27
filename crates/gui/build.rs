//! Gives the Windows program its icon. Explorer reads it from the file itself.

fn main() -> std::io::Result<()> {
    println!("cargo::rerun-if-changed=../../packaging/icon.ico");

    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("../../packaging/icon.ico").compile()?;

    Ok(())
}
