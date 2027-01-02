### 下载 / Downloads

| | 安装版 · Installer | 免安装版 · Portable |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zplayer_@VERSION@_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zplayer_@VERSION@_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-Linux-arm64-portable.tar.xz) |
| **macOS Apple Silicon** | [DMG · ARM64](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-macOS-arm64.dmg) | — |
| **macOS Intel** | [DMG · x64](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/zPlayer-@VERSION@-macOS-x64.dmg) | — |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v@VERSION@/SHA256SUMS.txt)

**Windows**　从旧版升级时按 F5，按原有提示确认安装。ZIP 请完整解压。Windows 构建未签名，可核对以上校验和。Windows-x64.zip 供旧版自动更新使用。

To upgrade from a previous Windows release, press **F5** and follow its prompts. Extract the entire portable ZIP. Windows builds are unsigned. Verify downloads with SHA256SUMS.txt. The extra Windows-x64.zip is for older updaters. ARM64 packages are cross-compiled.

**Linux** · Debian 12+ / Ubuntu 24.04+ · `sudo apt install libmpv2 zenity` (TAR.XZ)


**macOS 13+**　按芯片选择 DMG，核对 SHA-256 后打开，将 zPlayer 拖到「应用程序」。仅有本地签名，未经 Apple 公证，系统可能拦截首次启动。后续手动更新。

Choose the DMG for your Mac, verify SHA-256 and drag zPlayer into Applications. The app is ad hoc signed and has no Apple notarization. Gatekeeper may block first launch. Updates are manual. [Build and verification](https://github.com/zaxchou/zPlayer/blob/v@VERSION@/macos/README.md)
