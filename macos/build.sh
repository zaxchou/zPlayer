#!/bin/bash
set -euo pipefail
mkdir -p zPlayer.iconset
for size in 16 32 128 256 512; do
    sips -s format png -z "$size" "$size" assets/zplayer.ico --out "zPlayer.iconset/icon_${size}x$size.png" >/dev/null
    n=$((size*2))
    sips -s format png -z "$n" "$n" assets/zplayer.ico --out "zPlayer.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns zPlayer.iconset
python3 macos/bundle.py
plutil -lint dist/zPlayer.app/Contents/Info.plist
arch=arm64
if [[ $(uname -m) == x86_64 ]]; then arch=x64; fi
ln -s /Applications dist/Applications
version=$(plutil -extract CFBundleShortVersionString raw dist/zPlayer.app/Contents/Info.plist)
name="zPlayer-$version-macOS-$arch.dmg"
hdiutil create -volname zPlayer -srcfolder dist -format UDZO -o "$name"
hdiutil verify "$name"
mkdir -p "$RUNNER_TEMP/test image"
hdiutil attach -nobrowse -readonly -mountpoint "$RUNNER_TEMP/test image" "$name"
trap 'hdiutil detach "$RUNNER_TEMP/test image"' EXIT
app="$RUNNER_TEMP/test image/zPlayer.app"
codesign --verify --deep --strict "$app"
python3 macos/test.py "$app/Contents/MacOS/zPlayer"
shasum -a 256 "$name" > "$name.sha256"
