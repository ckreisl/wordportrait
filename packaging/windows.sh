#!/usr/bin/env bash
# Builds the archive with both programs for Windows. Runs in Git Bash.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

# Without this, the programs need the Visual C++ runtime, which not every PC has.
export RUSTFLAGS="-C target-feature=+crt-static"
cargo build --release --locked --package wordportrait-cli --package wordportrait-gui

archive=WordPortrait-$version-windows-x86_64
mkdir "$work/$archive"
cp "$target/release/wordportrait.exe" "$target/release/wordportrait-gui.exe" "$work/$archive/"
cp README.md examples/settings.toml "$work/$archive/"
copy_documents "$work/$archive"
check_program "$work/$archive/wordportrait.exe"

# Packed in the empty work folder, because 7z adds to an archive that exists.
(cd "$work" && 7z a -bso0 "$archive.zip" "$archive")
mv -f "$work/$archive.zip" "$dist/"
