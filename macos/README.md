# zPlayer 1.4.4 for macOS

This branch starts at the original [v1.4.4](https://github.com/zaxchou/zPlayer/tree/c1dde1e75984710a282b3cf8c94bb0f7cfb80da8) source. The Mac app shares the Rust playback, UI and preference code. The AppKit host handles windows, keyboard and pointer input, document events, menus, native file panels and libmpv rendering.

## Install and play

Use the ARM64 image on an Apple chip or the x64 image on an Intel processor. Both require macOS 13 or newer. Check the DMG against SHA256SUMS-macOS.txt, open it and drag zPlayer to Applications. The app has an ad hoc signature. It has no Developer ID signature or Apple notarization, so Gatekeeper may block the first launch. See [Apple's app security guidance](https://support.apple.com/102445).

- Press **⌘O** or drop local media into the window. Space pauses playback. Hold an arrow key to scan and release to seek.
- Press **⌘S** to add a local subtitle file. Embedded tracks and matching sidecar files are supported. This build excludes online subtitle search.
- Use **⌘L** for the playlist, **⌘,** for settings and **⌃⌘F** for full screen.
- Preferences live in `~/Library/Application Support/zPlayer`. Get updates manually from [Releases](https://github.com/zaxchou/zPlayer/releases).

## Build and test

Use a clean checkout on a Mac with Xcode command line tools, stable Rust, Python 3 and an active desktop session. Build separately on each architecture. The scripts download a checksum-pinned media runtime and package its native dependencies. See [runtime notices](NOTICE.md). Use a disposable test account because the interactive smoke test starts the app with its regular preferences.

```sh
export MPV_PREFIX="$PWD/mpv"
export GITHUB_SHA="$(git rev-parse HEAD)"
export RUNNER_TEMP="$(mktemp -d)"
export MACOSX_DEPLOYMENT_TARGET=13.0
mkdir -p "$MPV_PREFIX"
bash macos/runtime.sh
cargo build --release --locked
DYLD_LIBRARY_PATH="$MPV_PREFIX/lib" cargo test --locked
cp tests/mac/sample.* .
bash macos/build.sh
```

The packaging script checks the Mach-O architecture and library links, verifies the signature on a mounted read-only image and runs playback, subtitle, speed, seek and Launch Services checks. The small synthetic test video can be regenerated with FFmpeg using `sh tests/mac/fixture.sh`. It is excluded from the application.
