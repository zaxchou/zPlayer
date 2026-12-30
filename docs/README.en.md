<div align="center">

[![zPlayer · Earthrise · Rust + libmpv · Windows / Linux](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer** · A lightweight video player built with Rust and libmpv. Skip ahead with the arrow keys and the controls hide so subtitles stay visible.

[Download stable](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Changelog](../CHANGELOG.md)　·　[Methodology](benchmarks/0.8.0.md)　·　[Report an issue](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　**English**　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Choose your download

| 0.8.0 Preview 7 | Installer | Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0-preview.7/SHA256SUMS.txt)

On Windows, install for your account or extract the entire ZIP. Launch `zPlayer.exe` with `libmpv-2.dll` beside it. Press **F2** to register the player, then choose file types in Default apps. Windows builds are unsigned. Check the hashes.

On Linux, use Debian 12 or Ubuntu 24.04 or later. For ARM64, replace amd64 with arm64 below. The portable archive needs system packages libmpv2 and Zenity.

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

On Windows, stable updates download from GitHub in the background. Press F5 to install after verification, or disable automatic downloads in F4. To switch from a 0.8.0 preview, download the stable package manually.

The app supports English, Simplified Chinese and Traditional Chinese. ARM64 packages are cross-compiled. Playback on physical ARM64 hardware remains untested.

## Benchmarks

| Benchmarks | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| Wait after repeated skips | 872 ms | **606 ms** | 30.5% less time |
| First frame | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 31% smaller |

Linux x64, software decoding, 1080p H.264. Medians of eight runs from the end of 12 right-arrow taps to the playback engine reaching the target, and 20 launches to the first visible frame per version. Startup took 22 ms longer. Size compares the old standard ZIP with the new portable ZIP, which uses system fonts.

[Methodology](benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](benchmark.md)

## Playback

| Light settings | Dark playlist |
| :---: | :---: |
| [![Light settings](brand/prefs-light.png)](brand/prefs-light.png) | [![Dark playlist](brand/queue-dark.png)](brand/queue-dark.png) |

| Shortcut | Action |
| --- | --- |
| **Ctrl+O** | Open or drop videos. Select several to play them in order. |
| **L · Ctrl+L · Ctrl+Shift+S** | Show the queue, append files or export M3U8. |
| **← → · F3** | Tap to seek precisely. Hold to preview keyframes, then release to land on target. F3 toggles automatic toolbar hiding on key presses. |
| **J · V · A** | Cycle subtitles, toggle visibility or switch audio tracks. Matching subtitle files load automatically. |
| **Right-click · Z** | Right-click for 12 speeds from 0.25× to 4×. Z restores normal speed. |
| **F4 · F6** | Choose light or dark mode, resume playback and set the skip interval. Reload skin.ini with F6. |
| **I** | Check the decoder and dropped frames. Windows prefers D3D11VA. Enable experimental zero-copy in F4 and restart. |

[Contribute](../CONTRIBUTING.md) · [skin.ini](../assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

## Build from source

Requires Rust 1.85 or later.

```sh
cargo build --release --locked
```

Close the window or switch videos to save your position. The last 128 positions stay on this device without plain-text paths. Disable resume with **F4**. **F1** opens shortcuts. **Page Up / Page Down** changes files.

Windows prefers D3D11VA and falls back to software decoding. Press **I** to verify the selected decoder. Try `--auto-hwdec` for alternative backends, `--software` to disable hardware decoding, or `--quality` to restore libmpv scaling defaults. Use `--low-latency` to test a one-frame D3D11 presentation queue. This may increase drops on busy systems. Enable experimental D3D11 zero-copy in F4 and restart. Turn it off if you see artifacts, or launch once with `--no-zero-copy`. Run `--measure-seek` with and without `--zero-copy` to compare accurate seeks at 70%, 20% and 60%. Verify the actual decoder and hardware surface in the report.

Use Rust 1.85 or newer and `cargo build --release --locked`. Windows needs the Windows SDK resource compiler. Put the [pinned libmpv DLL](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) next to the executable for the corresponding architecture. On Debian 13 install libmpv2, fonts-noto-cjk and zenity.

## Credits and license

The source is licensed under [AGPL-3.0-only](../LICENSE). Third-party components retain their own licenses. The home folder, navigation and playback controls use [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) under the [MIT license](../assets/Fluent-LICENSE.txt). The presentation takes inspiration from [Argus](https://github.com/Ray-lea/Argus). Windows x64 screenshots captured in Wine. Footage uses [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg), NASA / Bill Anders, cropped for widescreen with sample subtitles.
