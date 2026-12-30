<div align="center">

<img src="../assets/icon.svg" alt="zPlayer" width="100">

# zPlayer

**A lightweight local video player built with Rust and libmpv.**

[简体中文](../README.md)　·　**English**

[![Preview](https://img.shields.io/badge/preview-0.5.0-147bb3)](../CHANGELOG.md)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4)
[![License](https://img.shields.io/badge/license-AGPL--3.0-5863b1)](../LICENSE)

[Windows builds](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml) · [Measurements](benchmark.md) · [Issues](https://github.com/zaxchou/zPlayer/issues/new/choose) · [Contributing](../CONTRIBUTING.md)

<img src="player-light.png" alt="zPlayer playing Earthrise with the light theme and English controls" width="100%">

</div>

## Start watching

1. Open the latest successful **Build and test** run, then download **zPlayer-Windows-x64** under Artifacts. Sign in with repository access. Extract the outer archive and pick the standard ZIP or Mini 7z. Mini relies on your system for subtitle fonts. Use the standard ZIP if Chinese subtitles appear blank. Both editions include the same player.
2. Unpack the chosen folder and start **zPlayer.exe**. Keep the DLL and fonts alongside the program. Press **F4** and choose **English** in the first row to switch from Simplified Chinese. Drag in a movie or press **Ctrl+O**.
3. For Explorer integration, press **F2**, select Yes and choose zPlayer for the extensions you want in Windows Default Apps. Registration is per-user and the preview builds are unsigned. To remove it, choose another default and then press F2 and select No.

## Pick up where you left off

zPlayer saves your position when you close the window normally or switch videos. It skips the first three seconds and the last 5% (up to ten seconds). Finished videos start over. The history keeps up to 128 file identifiers and timestamps locally, without plain-text paths. To clear it, quit the player and delete `%APPDATA%\zPlayer\positions` on Windows or `$XDG_CONFIG_HOME/zPlayer/positions` on Linux (default `~/.config/zPlayer/positions`).

Press **F4** to change the language (English, Simplified Chinese or Traditional Chinese), switch between light and dark themes, adjust the seek interval, remember volume, loop the current video or turn off resume. Preferences are stored in `settings.ini` alongside the history.

<img src="light.png" alt="zPlayer settings in English with the light theme" width="100%">

## Controls

| Action | Shortcut |
| --- | --- |
| Hide the toolbar on keyboard input (on by default) | F3 |
| Play, pause or replay | Space |
| Jump 3, 5 (default), 10 or 30 seconds | Left / Right |
| Fullscreen | F or double-click |
| Speed menu, slower, faster, reset | Right-click, X, C, Z |
| Load, cycle or hide subtitles | Ctrl+S, J, V |
| Switch audio, mute | A, M |
| Show decoder, source frame rate, drops and process usage | I |
| Keyboard reference | F1 |

Seeking with the keyboard immediately hides the toolbar, including during repeated jumps. Move the mouse to bring it back. The F1 panel also has a switch that persists across restarts.

Place `movie.zh.srt` or `movie.ass` next to `movie.mp4` for automatic matching. Opening another local video in Explorer usually reuses the running player. Use `--new-window` for a separate instance.

## Playback and performance

Windows prefers D3D11VA and falls back to software decoding. Press **I** to verify the selected decoder. Try `--auto-hwdec` for alternative backends, `--software` to disable hardware decoding, or `--quality` to restore libmpv scaling defaults. The optional `--zero-copy` can cause visual artifacts on some drivers.

We alternated six starts each of versions 0.3 and 0.5 on a CPU-only Linux host with a subtitled 1080p H.264 clip. Median RSS fell from 119.15 to 109.05 MiB and median CPU from 42.65% to 37.50% of one core. Median time to a visible frame increased from 339.5 to 359 ms. The 8K samples exceeded the host's real-time decoding capacity. See [per-run measurements](benchmarks/first-frame-05.txt) and [whole-file tests](benchmarks/resolutions-05.csv). Physical GPU performance remains unverified.

## Build

Use Rust 1.85 or newer and `cargo build --release --locked`. Windows needs the Windows SDK resource compiler. Put the [pinned libmpv DLL](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) next to the executable and copy the UI and optional subtitle fonts from assets to ui-fonts and sub-fonts respectively. On Debian 13 install libmpv2, fonts-noto-cjk and zenity.

The source is licensed under [AGPL-3.0-only](../LICENSE). Third-party components retain their own licenses. The presentation takes inspiration from [Argus](https://github.com/Ray-lea/Argus). Screenshot footage uses [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg), NASA / Bill Anders, cropped for widescreen with sample subtitles.
