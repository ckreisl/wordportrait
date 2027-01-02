#!/usr/bin/env bash
# Builds the disk image and the archive with the command line program for macOS.
# Both run on Intel and Apple silicon.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

export MACOSX_DEPLOYMENT_TARGET=11.0

rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --locked --package wordportrait-cli --package wordportrait-gui \
    --target aarch64-apple-darwin --target x86_64-apple-darwin

# Joins the programs for both processors.
join() {
    local program=$1 output=$2

    lipo -create -output "$output" \
        "$target/aarch64-apple-darwin/release/$program" \
        "$target/x86_64-apple-darwin/release/$program"
}

# Apple silicon refuses programs without a signature. "-" signs without a certificate.
sign() {
    codesign --force --sign - "$1"
    codesign --verify --strict "$1"
}

archive=wordportrait-cli-$version-macos-universal
mkdir "$work/$archive"
join wordportrait "$work/$archive/wordportrait"
sign "$work/$archive/wordportrait"
cp README.md examples/settings.toml "$work/$archive/"
copy_documents "$work/$archive"
check_program "$work/$archive/wordportrait"
tar -C "$work" -czf "$dist/$archive.tar.gz" "$archive"

image=$work/image
app="$image/Word Portrait.app"
icons=$work/icon.iconset
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$icons"
join wordportrait-gui "$app/Contents/MacOS/wordportrait-gui"

# macOS before version 14 lacks this symbol and only starts the program if it is optional.
nm -m "$app/Contents/MacOS/wordportrait-gui" | awk '
    /_AVCaptureDeviceTypeExternal/ && !/weak external/ { strong = 1 }
    END { exit strong }
' || {
    echo "error: the program would not start on macOS $MACOSX_DEPLOYMENT_TARGET" >&2
    exit 1
}

sed -e "s/@VERSION@/$version/" -e "s/@MINIMUM_SYSTEM@/$MACOSX_DEPLOYMENT_TARGET/" \
    packaging/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

for side in 16 32 128 256 512; do
    double=$((side * 2))
    sips -z $side $side packaging/icon.png --out "$icons/icon_${side}x${side}.png" > /dev/null
    sips -z $double $double packaging/icon.png --out "$icons/icon_${side}x${side}@2x.png" > /dev/null
done
iconutil --convert icns --output "$app/Contents/Resources/icon.icns" "$icons"

copy_documents "$app/Contents/Resources"
sign "$app"

ln -s /Applications "$image/Applications"
hdiutil create -volname "Word Portrait" -srcfolder "$image" -format UDZO -ov \
    "$dist/WordPortrait-$version-macos-universal.dmg"
