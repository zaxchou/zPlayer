<div align="center">

<img src="../assets/icon.svg" alt="zPlayer" width="100">

# zPlayer

**A lightweight local video player built with Rust and libmpv.**

[简体中文](../README.md)　·　**English**

[![Release](https://img.shields.io/badge/preview-0.8.0-147bb3)](../CHANGELOG.md)
![Platform](https://img.shields.io/badge/Windows%20%2B%20Linux-x64%20%2F%20ARM64-0078D4)
[![License](https://img.shields.io/badge/license-AGPL--3.0-5863b1)](../LICENSE)

[Downloads](https://github.com/zaxchou/zPlayer/releases) · [Measurements](benchmark.md) · [Issues](https://github.com/zaxchou/zPlayer/issues/new/choose) · [Contributing](../CONTRIBUTING.md)

<img src="player-light.png" alt="zPlayer playing Earthrise with the light theme and English controls" width="100%">

</div>

## Start watching

1. Choose your architecture on [Preview 7](https://github.com/zaxchou/zPlayer/releases/tag/v0.8.0-preview.7) or [the latest stable release](https://github.com/zaxchou/zPlayer/releases/latest). Intel and AMD PCs use x64 (amd64). Windows on Snapdragon and 64-bit ARM Linux use arm64 (aarch64).
2. Windows Setup installs for the current user and adds a Start menu shortcut. Alternatively, extract the portable ZIP and keep the DLL beside **zPlayer.exe**. Select English in **F4**. Open a video with **Ctrl+O** or drag it into the window.
3. For Explorer integration, press **F2**, select Yes and choose zPlayer for the extensions you want in Windows Default Apps. Registration is per-user and the builds are unsigned. To remove it, choose another default and then press F2 and select No.

On Debian 12 or Ubuntu 24.04 and later, install the matching DEB with `sudo apt install ./zplayer_0.8.0_amd64.deb` (use arm64 on ARM). The portable tar.xz needs glibc 2.35+, libmpv.so.2 and Zenity. Install `libmpv2 zenity`, extract the archive and run `./zPlayer/zplayer`. Linux upgrades are manual.

All editions use system fonts. Install the corresponding language fonts on Windows or `fonts-noto-cjk` on Linux if CJK text is missing.

## Windows updates

Starting with 0.6.0, Windows checks GitHub Releases about a minute after launch and then daily. It automatically downloads newer stable builds and checks the SHA-256 digest supplied by GitHub. Press **F5** to check manually or confirm installation when the update is ready. Turn off automatic downloads in **F4**. Installation closes the player, rechecks the archive, replaces the packaged files and restarts the player. Setup and portable editions download the ZIP matching the player architecture.

Upgrade manually once from 0.4 or 0.5, or if 0.6.0 cannot verify the download. Use a dedicated writable folder and close other instances before installing. Private releases require the official GitHub CLI installed in its default Windows location and signed in with read access to the repository. Public releases use the GitHub API directly. The Windows PowerShell helper runs under your account. The player does not send video paths or playback history.

## Playlist

Select multiple videos with **Ctrl+O** to play them in sequence. Press **L** to toggle the playlist. Dropping videos appends them while the playlist is open and replaces the queue when it is closed. **Ctrl+L** adds files, and **Page Up / Page Down** switches between items.

Hover over a row to move it or remove it. Shuffle the queue, loop the entire list or keep only the current item. **Ctrl+Shift+S** saves the local files as a UTF-8 M3U8 playlist with absolute paths. Reopen it with **Ctrl+O**. The queue is only saved on request. Per-file resume works independently.

## Pick up where you left off

zPlayer saves your position when you close the window normally or switch videos. It skips the first three seconds and the last 5% (up to ten seconds). Finished videos start over. The history keeps up to 128 file identifiers and timestamps locally, without plain-text paths. To clear it, quit the player and delete `%APPDATA%\zPlayer\positions` on Windows or `$XDG_CONFIG_HOME/zPlayer/positions` on Linux (default `~/.config/zPlayer/positions`).

Press **F4** to change the language (English, Simplified Chinese or Traditional Chinese), switch between light and dark themes, adjust the seek interval, remember volume, loop the current video or turn off resume. Preferences are stored in `settings.ini` alongside the history.

<img src="light.png" alt="zPlayer settings in English with the light theme" width="100%">

![Dark playlist with row actions](playlist-dark.png)

## Colors

Press **F4 → Skin folder** to create or locate [skin.ini](../assets/skin.ini). Edit the `[light]` and `[dark]` sections separately using `#RRGGBB` values. Save as UTF-8 (up to 16 KiB) and press **F6** to reload. Use `folder` to color the folder outline. The old `folder_bottom` key remains supported. Remove a key to restore its default, or move the file away to reset both themes. To share your colors, send only `skin.ini`. The file lives in `%APPDATA%\zPlayer` on Windows and `$XDG_CONFIG_HOME/zPlayer` or `~/.config/zPlayer` on Linux.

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

Move the pointer to reveal the toolbar. Drag the timeline for keyframe previews and release for a precise seek. Seeking with the keyboard immediately hides the toolbar, including during repeated jumps. Move the mouse to bring it back. The F1 panel also has a switch that persists across restarts.

Place `movie.zh.srt` or `movie.ass` next to `movie.mp4` for automatic matching. Opening another local video in Explorer usually reuses the running player. Use `--new-window` for a separate instance.

## Playback and performance

Windows prefers D3D11VA and falls back to software decoding. Press **I** to verify the selected decoder. Try `--auto-hwdec` for alternative backends, `--software` to disable hardware decoding, or `--quality` to restore libmpv scaling defaults. Use `--low-latency` to test a one-frame D3D11 presentation queue. This may increase drops on busy systems. Enable experimental D3D11 zero-copy in F4 and restart. Turn it off if you see artifacts, or launch once with `--no-zero-copy`. Run `--measure-seek` with and without `--zero-copy` to compare accurate seeks at 70%, 20% and 60%. Verify the actual decoder and hardware surface in the report.

On a CPU-only Linux host we alternated six starts each of versions 0.5 and 0.6 with a subtitled 1080p H.264 clip. Median RSS fell from 109.10 to 102.65 MiB. Median CPU fell from 39.3% to 35.5% of one core. Time to a visible frame was 320 vs. 314.5 ms. Another 20 launches per build yielded 265 vs. 266 ms, so startup gains are inconclusive. 8K software decoding exceeded the host's real-time capacity. See [individual runs](benchmarks/first-frame-06.txt), [startup samples](benchmarks/startup-06.txt) and [whole-file tests](benchmarks/resolutions-06.csv). Physical GPU performance remains unverified.

## Build

Use Rust 1.85 or newer and `cargo build --release --locked`. Windows needs the Windows SDK resource compiler. Put the [pinned libmpv DLL](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) next to the executable for the corresponding architecture. On Debian 13 install libmpv2, fonts-noto-cjk and zenity.

The source is licensed under [AGPL-3.0-only](../LICENSE). Third-party components retain their own licenses. The home folder, navigation and playback controls use [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) under the [MIT license](../assets/Fluent-LICENSE.txt). The presentation takes inspiration from [Argus](https://github.com/Ray-lea/Argus). Screenshot footage uses [Earthrise](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg), NASA / Bill Anders, cropped for widescreen with sample subtitles.
