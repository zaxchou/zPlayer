<div align="center">

[![zPlayer · Windows · 0.3 s · 13 MB · Light & dark](brand/cover.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**Fast, small and beautifully simple.** A Rust video player for Windows. Our test video started in **0.25 s**. The x64 installer is **about 13 MB**. Choose a light or dark theme. <sup>[↗ 1.4.0](benchmarks/1.4.0.md)</sup>

Seek with one hand. Hold ← or → to preview, then release for an accurate jump. Use F3 to toggle automatic toolbar hiding and keep subtitles in view.

[Download stable 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[Changelog](../CHANGELOG.md)　·　[Methodology](benchmarks/1.4.0.md)　·　[Report an issue](https://github.com/zaxchou/zPlayer/issues/new/choose)

[简体中文](../README.md)　·　**English**　·　[繁體中文](README.zh-TW.md)　·　[Español](README.es.md)　·　[Deutsch](README.de.md)　·　[日本語](README.ja.md)　·　[한국어](README.ko.md) <br>
[Français](README.fr.md)　·　[Русский](README.ru.md)　·　[Türkçe](README.tr.md)　·　[Português (Brasil)](README.pt-BR.md)　·　[Українська](README.uk.md)　·　[العربية](README.ar.md)

</div>

## Choose your download

| 1.4.2 | Installer | Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

On Windows, install for your account or extract the entire ZIP. Launch `zPlayer.exe` with `libmpv-2.dll` beside it. Press **F2** after upgrading and choose **Add or repair** (**Yes** in 0.8.2). Select zPlayer separately for music and video in Windows Default apps. Windows builds are unsigned. Check the hashes.

Turn off **Clear list on exit** in F4 to save local file paths and restore your playlist without autoplay.

On Linux, use Debian 12 or Ubuntu 24.04 or later. For ARM64, replace amd64 with arm64 below. The portable archive needs system packages libmpv2 and Zenity.

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

On first launch, zPlayer follows your system language. Hover over a button for a hint, press **F1** for shortcuts or **F12** for release notes.

Press **F4** to choose from 13 interface languages, three text sizes and two layouts. Windows downloads and verifies updates in the background. Press **F5** to check manually. Click **Restart to update** on the home screen, or enable **Restart app when idle** in F4. Press Esc during the 10-second countdown to postpone. Playing or paused media prevents an automatic restart.

ARM64 packages are cross-compiled. Playback on physical ARM64 hardware remains untested.

## Windows players compared

**Launch to visible video** · **[1.4.0 · Test results](benchmarks/1.4.0.md)**

After warm-up, the same 1080p clip without audio opened about 39% sooner than in 1.3.0 on each of two Windows VMs. An empty shader cache showed no speedup. The table below is a separate comparison.

| Windows x64 | Installer size | With audio | Video only |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | Installer size | With audio | Video only |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

Each test used one Windows VM and the same 1080p video, with or without an audio track. Medians of six launches per player after warm-up, in balanced order. PotPlayer did not play the audio-track version on the test VM.

[Method and sources](benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](benchmark.md)
</details>

## Playback

| Light settings | Dark playlist |
| :---: | :---: |
| [![Light settings](brand/prefs-light.png)](brand/prefs-light.png) | [![Dark playlist](brand/queue-dark.png)](brand/queue-dark.png) |

| Shortcut | Action |
| --- | --- |
| **Ctrl+O** | Open or drop videos. Select several to play them in order. |
| **L · Ctrl+L · Ctrl+Shift+S** | Show the queue, append files or export M3U8. |
| **Ctrl+Shift+L** | Append the remaining media in this folder in natural order. |
| **Ctrl+J · Ctrl+B** | Cycle the second subtitle or toggle the text backdrop. |
| **F1 · Tab · F8** | Open shortcuts with F1, change pages with Tab and toggle mini mode with F8. |
| **← → · F3** | Tap to seek precisely. Hold to preview keyframes, then release to land on target. F3 toggles automatic toolbar hiding on key presses. |
| **, · . · Home** | Use comma and period to step back and forward one frame. Home returns to the start. |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | Ctrl+↑/↓ resizes subtitles. Ctrl+←/→ adjusts timing. Ctrl+0 resets both. Changes apply only to the current file. |
| **J · V · A** | Cycle subtitles, toggle visibility or switch audio tracks. Matching subtitle files load automatically. |
| **Right-click · Z** | Right-click for 12 speeds from 0.25× to 4×. Z restores normal speed. |
| **F4 · F6** | Choose light or dark mode, resume playback and set the skip interval. Reload skin.ini with F6. |
| **I** | Compare source and window sizes and check display scaling. Check the decoder and dropped frames. Windows prefers D3D11VA. Enable experimental zero-copy in F4 and restart. |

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
