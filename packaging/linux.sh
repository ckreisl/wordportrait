#!/usr/bin/env bash
# Builds the AppImage and the archive with the command line program for Linux.
#
# The packages only run on systems whose glibc is as new as the one used here, so
# releases are built on an old system.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

readonly TOOL_URL=https://github.com/AppImage/appimagetool/releases/download/1.9.1
readonly RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108

arch=$(uname -m)
case $arch in
    x86_64)
        tool_checksum=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
        runtime_checksum=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
        ;;
    aarch64)
        tool_checksum=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
        runtime_checksum=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
        ;;
    *)
        echo "error: there is no AppImage runtime for $arch here" >&2
        exit 1
        ;;
esac

cargo build --release --locked --package wordportrait-cli --package wordportrait-gui

archive=wordportrait-cli-$version-linux-$arch
mkdir "$work/$archive"
cp "$target/release/wordportrait" README.md examples/settings.toml "$work/$archive/"
copy_documents "$work/$archive"
check_program "$work/$archive/wordportrait"
tar -C "$work" -czf "$dist/$archive.tar.gz" "$archive"

app=$work/AppDir
documents=$app/usr/share/doc/wordportrait
mkdir -p "$app/usr/bin" "$documents"
cp "$target/release/wordportrait-gui" "$app/usr/bin/"
ln -s usr/bin/wordportrait-gui "$app/AppRun"
cp packaging/wordportrait.desktop "$app/"
cp packaging/icon.png "$app/wordportrait.png"
ln -s wordportrait.png "$app/.DirIcon"
copy_documents "$documents"

download "$TOOL_URL/appimagetool-$arch.AppImage" "$tool_checksum" "$work/appimagetool"
download "$RUNTIME_URL/runtime-$arch" "$runtime_checksum" "$work/runtime"
chmod +x "$work/appimagetool"

# Unpacks the tool instead of mounting it, which containers do not allow.
ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$work/appimagetool" --no-appstream \
    --runtime-file "$work/runtime" "$app" "$dist/WordPortrait-$version-linux-$arch.AppImage"
