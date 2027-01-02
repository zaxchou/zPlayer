#!/bin/bash
# Extract only the open-source media libraries. Never run the donor application.
set -euo pipefail
cd "$MPV_PREFIX"
mkdir -p include/mpv lib mounted
curl --retry 3 -fsSL https://github.com/iina/iina/releases/download/v1.5.2/IINA.v1.5.2.dmg -o deps.dmg
echo '59f72c0ce3d70f929ced4e4343124705db55fb2aa1acf46d7c8dd1e5b7134b17  deps.dmg' | shasum -a 256 -c -
hdiutil attach -nobrowse -readonly -mountpoint "$PWD/mounted" deps.dmg
trap 'hdiutil detach "$PWD/mounted"' EXIT
base=https://raw.githubusercontent.com/iina/iina/ac79c17c27c090f1347f913ce14733e290bbc258
for file in client.h render.h render_gl.h; do
  curl --retry 3 -fsSL "$base/deps/include/mpv/$file" -o "include/mpv/$file"
done
curl --retry 3 -fsSL "$base/LICENSE" -o GPL.txt
arch=$(uname -m)
for file in mounted/IINA.app/Contents/Frameworks/*.dylib; do
  dest="lib/${file##*/}"
  if [[ $(lipo -archs "$file") == "$arch" ]]; then
    cp "$file" "$dest"
  else
    lipo "$file" -thin "$arch" -output "$dest"
  fi
  chmod u+w "$dest"
done
otool -L lib/libmpv.2.dylib
ln -s libmpv.2.dylib lib/libmpv.dylib
