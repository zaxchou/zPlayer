<div align="center">

<img src="assets/icon.svg" width="100" height="100" alt="zPlayer">

# zPlayer

**双击就播的轻量视频播放器，用 Rust 和 libmpv 构建。**

**简体中文**　·　[English](docs/README.en.md)

[![版本](https://img.shields.io/badge/preview-0.8.0-147bb3)](https://github.com/zaxchou/zPlayer/releases)
[![平台](https://img.shields.io/badge/Windows%20%2B%20Linux-x64%20%2F%20ARM64-0078D4)](#快速开始)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B-b55229)](#源码构建)
[![许可](https://img.shields.io/badge/license-AGPL--3.0-5863b1)](LICENSE)

[下载 Preview 7](https://github.com/zaxchou/zPlayer/releases/tag/v0.8.0-preview.7)　·　[最新正式版](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本记录](CHANGELOG.md)　·　[使用指南](docs/guide.md)　·　[性能实测](#性能实测)　·　[反馈问题](https://github.com/zaxchou/zPlayer/issues/new/choose)　·　[参与开发](CONTRIBUTING.md)

<img src="docs/player.png" alt="zPlayer 正在播放地出，画面下方显示中文字幕、进度、音轨和倍速控件" width="100%">

</div>

## 快速开始

从 [GitHub Releases](https://github.com/zaxchou/zPlayer/releases) 选择 **0.8.0 预览版** 对应系统和处理器的包。Intel、AMD 电脑通常选 x64，骁龙 Windows 电脑和运行 64 位 ARM Linux 的设备选 ARM64。Linux 上可用 `uname -m` 查看架构。

| 平台 | 安装版 | 免安装版 |
| --- | --- | --- |
| Windows x64 | `Windows-x64-setup.exe` | `Windows-x64-portable.zip` |
| Windows ARM64 | `Windows-arm64-setup.exe` | `Windows-arm64-portable.zip` |
| Linux x86_64 | `amd64.deb` | `Linux-x64-portable.tar.xz` |
| Linux aarch64 | `arm64.deb` | `Linux-arm64-portable.tar.xz` |

**Windows**　Setup 为当前用户安装并创建开始菜单快捷方式。ZIP 完整解压后打开 **zPlayer.exe**，请将 `libmpv-2.dll` 留在同一目录。按 **F2** 注册，再到系统「默认应用」选择要关联的格式。Windows 构建未签名，可用发行页的 SHA256SUMS.txt 核对下载。

**Linux**　建议使用 Ubuntu 24.04 或 Debian 12 及更新版本。用 `sudo apt install ./zplayer_0.8.0_amd64.deb` 安装并自动解析依赖。ARM64 换用 arm64 包。解压版需系统提供 `libmpv.so.2` 和文件选择器，可先运行 `sudo apt install libmpv2 zenity`，解压后启动 `./zPlayer/zplayer`。

各包都使用系统字体。Windows 可在「可选功能」添加简体中文补充字体，Linux 可安装 `fonts-noto-cjk`。旧版 Mini 和标准版现已合并。

将视频拖进窗口或按 **Ctrl+O** 打开。查看[使用指南](docs/guide.md)或[构建测试](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)。

## 窗口和更新

<table>
<tr>
<td width="50%"><a href="docs/home.png"><img src="docs/home.png" alt="浅色首页"></a><br><strong>浅色</strong> · 常用偏好直接切换</td>
<td width="50%"><a href="docs/dark.png"><img src="docs/dark.png" alt="深色首页"></a><br><strong>深色</strong> · 深色首页和系统字体</td>
</tr>
</table>

**从 0.6.0 开始，Windows 版会自动下载更新。** 启动约一分钟后在后台检查 GitHub Releases，正常情况下每天一次。下载并校验成功后，按 **F5** 确认安装。可在 **F4** 关闭自动下载，或按 **F5** 手动检查。播放时不会自动退出。

若 0.6.0 无法通过更新校验，请手动下载 0.6.1。0.4 和 0.5 需手动升级一次。私有仓库需要已登录且有仓库读取权限的 GitHub CLI，详见[升级与故障处理](docs/guide.md)。仓库公开后可直接访问 GitHub。

**自定义配色**　按 F4 选择「配色文件」，编辑 `skin.ini`，按 F6 刷新。内置浅色和深色可分别调整，分享时只需发送这个文件。查看[完整模板](assets/skin.ini)和[配色指南](docs/guide.md#自定义配色--f6)。

## 播放列表

**Ctrl+O** 多选视频即可按顺序连播。按 **L** 展开列表，点选任意一项即可播放。列表展开时拖入视频会追加，收起时拖入会立即换片。随时可按 **Ctrl+L** 追加，按 **Page Up / Page Down** 切换上一项或下一项。

将鼠标移到文件名上可以调整顺序或移除条目。按 **Ctrl+Shift+S** 将本地视频列表保存为 M3U8，下次用 **Ctrl+O** 打开。详见[列表操作与保存规则](docs/guide.md#播放列表--l)。

<img src="docs/playlist.png" alt="播放列表，蓝色标出当前影片，悬停行显示上下移动和移除按钮" width="100%">

## 接着上次看

正常关闭窗口或切到另一个视频时，zPlayer 会记住当前文件的进度。下次打开直接续播，已看完的影片从头播放。最近 128 个文件的记录保留在本机，记录中没有明文路径。

按 **F4** 打开设置。可切换简体中文、繁體中文、English，选择深色或浅色界面，设置跳转秒数、记住音量、单片循环，也可关闭续播。详见[续播规则和数据清理](docs/guide.md)。

<table>
<tr>
<td width="50%"><a href="docs/settings.png"><img src="docs/settings.png" alt="简体中文设置面板"></a><br><strong>简体中文 · 设置</strong></td>
<td width="50%"><a href="docs/light.png"><img src="docs/light.png" alt="英文浅色设置面板"></a><br><strong>English · Light</strong> · <a href="docs/player-light.png">播放界面</a></td>
</tr>
</table>

## 键盘快进，画面保持干净

**按 ← 或 → 跳转时，底栏会立即隐藏。** 连续按键也不会反复弹出，字幕回到原位。移动鼠标就能重新显示控制栏。按 **F3** 切换这个行为，或按 **F1** 点击「键盘操作时隐藏工具栏」。默认开启，重启后记住选择。

[查看键盘操作时的实际画面](docs/quiet.png)

## 播放体验

打开视频后直接显示画面。移动鼠标唤出底栏，拖动进度条可预览关键帧。松手后精确定位。拖入另一个视频即可在当前窗口换片。

| 打开与换片 | 字幕与音轨 |
| --- | --- |
| 从资源管理器打开本地视频时复用已有窗口。使用 `--new-window` 单独开窗。关闭后没有常驻服务。 | 自动匹配同目录的 `电影.zh.srt` 或 `电影.ass`。按 **J** 换字幕、**V** 切换显隐、**A** 换音轨。 |
| **倍速与跳转** | **硬件解码** |
| 右键切换 0.25× 到 4× 共 12 档，默认保持音高。按 **Z** 回原速，左右键默认跳转 5 秒，也可选 3、10 或 30 秒。 | Windows 优先使用 D3D11VA。按 **I** 确认解码方式，查看输出丢帧、进程 CPU 和工作集，关闭面板即停止采样。 |

<table>
<tr>
<td width="50%"><a href="docs/drag.png"><img src="docs/drag.png" alt="拖动进度条时预览关键帧，松手后精确定位"></a><br><strong>拖动进度条</strong> · 松手后精确定位</td>
<td width="50%"><a href="docs/speed.png"><img src="docs/speed.png" alt="12 档倍速菜单"></a><br><strong>选择倍速</strong> · 右键</td>
</tr>
<tr>
<td><a href="docs/keys.png"><img src="docs/keys.png" alt="快捷键面板"></a><br><strong>快捷键</strong> · F1</td>
<td><a href="docs/info.png"><img src="docs/info.png" alt="暂停时的播放信息面板"></a><br><strong>播放信息</strong> · I</td>
</tr>
</table>

截图来自 Wine，信息面板显示暂停时的示例读数。实际性能见下方测量记录。

## 性能实测

在同一台 Linux 四核配额测试机上，用带 AAC 和外挂中文字幕的 1080p30 H.264 视频交替启动两个版本各六次。下表为中位数，CPU 单核满载为 100%。首帧时间从启动进程前算起，直到虚拟屏幕出现画面。测试关闭续播，未清空文件系统缓存。

| 指标 | 0.5.0 | 0.6.0 |
| --- | ---: | ---: |
| 进程 RSS | 109.10 MiB | **102.65 MiB** |
| 播放 CPU | 39.30% | **35.50%** |
| 屏幕首帧 | 320 ms | 314.5 ms |

[六轮对照](docs/benchmarks/first-frame-06.txt)中内存中位数降低约 5.9%。另做[各 20 次仅测首帧](docs/benchmarks/startup-06.txt)，结果为 265 与 266 ms。目前未观察到稳定的首帧提速。拖入新文件可复用播放器和窗口，两次换片从收到拖放事件到播放引擎就绪分别耗时 96 和 83 ms。

| Linux 软解 · 6 秒样片 | 峰值 RSS | 播放用时 | 输出丢帧 / 估算帧数 |
| --- | ---: | ---: | ---: |
| 1080p H.264 | 66.0 MiB | 5.95 s | 0 / 180 |
| 4K H.264 | 169.9 MiB | 5.94 s | 0 / 180 |
| 4K HEVC 10 位 | 328.5 MiB | 5.99 s | 0 / 144 |
| 8K H.264 | 604.8 MiB | 8.34 s | 111 / 180 |
| 8K HEVC 10 位 | 1271.4 MiB | 16.90 s | 35 / 144 |

测试解码完整分辨率并缩小显示，8K 超出该机器的实时软解能力。Windows 虚拟机的实测结果见[测量指南](docs/benchmark.md)。实体显卡 D3D11VA 硬解性能仍待验证。

[测试环境与复现方法](docs/benchmark.md) · [整段记录](docs/benchmarks/resolutions-06.csv) · [历史数据](docs/history-03.md)

## 常见问题

<details>
<summary><b>怎样知道显卡正在解码？</b></summary>

按 **I** 看解码栏。出现 `d3d11va` 表示正在硬解。Windows 预览版可在 **F4 → D3D11 零拷贝** 中尝试直接采样解码表面，重启生效。出现画面异常时请关闭。是否可用取决于显卡、驱动、编码、分辨率、采样格式和位深。可用 `--auto-hwdec` 让 mpv 选择其他路径，或用 `--software` 排查驱动问题。更多选项见[操作指南](docs/guide.md)。
</details>

<details>
<summary><b>怎样提高缩小画面时的清晰度？</b></summary>

默认双线性缩放可减少中间纹理。大幅缩小后若出现锯齿，请使用 `zPlayer.exe --quality "movie.mp4"` 对比播放库的原始缩放效果。
</details>

<details>
<summary><b>如何迁移或移除文件关联？</b></summary>

升级自 SwiftPlay 时建议先用旧版 F2 取消旧注册。移动 zPlayer 后，在新目录重新注册。删除前先在系统里选择其他默认播放器，再按 F2 选「否」并确认。不会修改 Windows 的 UserChoice。
</details>

## 源码构建

需要 Rust 1.85 或更新版本。运行 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings` 检查代码。

- **Windows** 安装 Windows SDK 和 Visual Studio 的 C++ 工具，运行 `cargo build --release --locked`。在 x64 上构建 ARM64 还需安装 ARM64 C++ 工具并添加 `aarch64-pc-windows-msvc` 目标。将对应架构的 `libmpv-2.dll` 与程序放在一起。
- **Linux** 安装 `libmpv2 zenity`，运行 `cargo build --release --locked` 和 `target/release/zplayer /path/to/movie.mp4`。Linux 上交叉构建 Windows x64 可用 MinGW-w64 和 `x86_64-pc-windows-gnu`，Windows ARM64 则用 LLVM-MinGW 和 `aarch64-pc-windows-gnullvm`。
- **打包** 需要 Python 3.11+ 和 Cargo 本地依赖缓存。Windows 另需 7-Zip 和 NSIS 3，运行 `python tools/package.py target/release/zplayer.exe mpv-dev-x86_64-20261113-git-0b7ed67.7z dist --arch x64`。Linux 需 dpkg-deb，运行 `python3 tools/linux.py target/release/zplayer dist --arch x64`。ARM64 请用对应架构的输入文件和 `--arch arm64`。参见[完整构建流程](.github/workflows/check.yml)。

## 参考与许可

界面的深色导航、蓝色选中标记、按颜色区分的指标和文档布局参考 [Argus](https://github.com/Ray-lea/Argus) 的 [GPUI 布局](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/layout.rs) 和[主题实现](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/theme.rs)。Rust 与 libmpv 集成及交互设计参考 [Lumiere](https://github.com/vgarleanu/lumiere) 和 [RVP](https://github.com/woffko/rvp)。zPlayer 的标志为原创设计。

首页文件夹、导航、工具栏和播放列表使用 [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)（[MIT 许可](assets/Fluent-LICENSE.txt)）。图标已转换为矢量路径，无需安装图标字体。

zPlayer 源码按 [AGPL-3.0-only](LICENSE) 提供。第三方组件保留各自许可。Windows 包的 `licenses.zip` 内有构建信息和许可声明，`source.zip` 包含播放器源码。

- [Windows 后端构建](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) 使用未修改的 [libmpv-2.dll 原始包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/mpv-dev-x86_64-20261113-git-0b7ed67.7z)，对应 [源码包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/libmpv-windows-20261113-2-sources.tar.xz)。两种架构的原始 7z 摘要见[打包脚本](tools/package.py)，打包前会核验 SHA-256 以及程序和 DLL 的架构。
- 播放截图使用 NASA / Bill Anders 的 [Earthrise（地出）](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg)，阿波罗 8 号任务 AS08-14-2383。原图裁为宽屏，字幕为演示用文案。
