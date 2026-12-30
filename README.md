<div align="center">

<img src="assets/icon.svg" width="100" height="100" alt="zPlayer">

# zPlayer

**双击就播的轻量视频播放器，用 Rust 和 libmpv 构建。**

**简体中文**　·　[English](docs/README.en.md)

[![版本](https://img.shields.io/badge/release-0.6.1-147bb3)](https://github.com/zaxchou/zPlayer/releases/latest)
[![平台](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4)](#快速开始)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B-b55229)](#源码构建)
[![许可](https://img.shields.io/badge/license-AGPL--3.0-5863b1)](LICENSE)

[下载播放器](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本记录](CHANGELOG.md)　·　[使用指南](docs/guide.md)　·　[性能实测](#性能实测)　·　[反馈问题](https://github.com/zaxchou/zPlayer/issues/new/choose)　·　[参与开发](CONTRIBUTING.md)

<img src="docs/player.png" alt="zPlayer 正在播放地出，画面下方显示中文字幕、进度、音轨和倍速控件" width="100%">

</div>

## 快速开始

1. 打开 [GitHub Releases 最新版](https://github.com/zaxchou/zPlayer/releases/latest)，在 Assets 中下载 ZIP 或 Mini 7z。首次使用推荐标准 ZIP。
2. 完整解压到固定目录，双击 **zPlayer.exe**。把视频拖进窗口，或按 <kbd>Ctrl</kbd> + <kbd>O</kbd> 打开。无需安装 Rust、mpv 或额外的解码包。
3. 想用双击打开 MP4 或 MKV，按 <kbd>F2</kbd> 注册，再在 Windows「默认应用」中为需要的格式选择 **zPlayer**。支持 23 种扩展名，仅注册当前用户。

| Windows x64 便携包 | 适合谁 |
| --- | --- |
| **Mini · 7z** | 系统已有中文字体，希望下载体积更小 |
| **标准 · ZIP** | 希望直接用资源管理器解压，或需要备用中文字幕字体 |

两包的播放核心相同。Mini 版依赖系统字幕字体，若已选中字幕但中文未显示，请使用标准版。程序未签名，每版附 SHA256SUMS.txt。可查看 [历史版本](https://github.com/zaxchou/zPlayer/releases) 或 [持续集成](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)。

## 窗口和更新

<table>
<tr>
<td width="50%"><a href="docs/home.png"><img src="docs/home.png" alt="浅色首页"></a><br><strong>浅色</strong> · 常用偏好直接切换</td>
<td width="50%"><a href="docs/dark.png"><img src="docs/dark.png" alt="深色首页"></a><br><strong>深色</strong> · 窄窗口自动收起侧栏</td>
</tr>
</table>

**从 0.6.0 开始，Windows 版会自动下载更新。** 启动约一分钟后在后台检查 GitHub Releases，正常情况下每天一次。下载并校验成功后，按 **F5** 确认安装。可在 **F4** 关闭自动下载，或按 **F5** 手动检查。播放时不会自动退出。

若 0.6.0 无法通过更新校验，请手动下载 0.6.1。0.4 和 0.5 需手动升级一次。私有仓库需要已登录且有仓库读取权限的 GitHub CLI，详见[升级与故障处理](docs/guide.md)。仓库公开后可直接访问 GitHub。

## 播放列表 · 0.7.0 预览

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

按 **I** 看解码栏。出现 `d3d11va` 表示正在硬解。是否可用取决于显卡、驱动、编码、分辨率、采样格式和位深。可用 `--auto-hwdec` 让 mpv 选择其他路径，或用 `--software` 排查驱动问题。更多选项见[操作指南](docs/guide.md)。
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

- **Windows x64** 在装有 Windows SDK 和 rc.exe 的 VS 开发者终端中运行 `cargo build --release --locked`。将 Cargo 生成的 `target\release\zplayer.exe` 以 `zPlayer.exe` 的名称放到已解压的发行目录，或在同级放置下方指定的 `libmpv-2.dll`、`ui-fonts\zplayerUI.otf` 和可选的 `sub-fonts\zplayerText.otf`。源码包中的字体文件在 assets 中。便携包附带的源码共用 ui-fonts 和 sub-fonts 中的字体。
- **Linux 交叉构建** 安装 MinGW-w64、windres 和 Rust 的 x86_64-pc-windows-gnu 目标，运行 `cargo build --release --locked --target x86_64-pc-windows-gnu`。
- **Linux 本地构建** 在 Debian 13 上安装 `libmpv2 zenity fonts-noto-cjk`，运行 `cargo build --release --locked` 和 `target/release/zplayer /path/to/movie.mp4`。zenity 用于文件选择器。

组装便携包需要 Python 3.11+、7-Zip 和 Cargo 本地依赖缓存。在源码根目录运行 `python tools/package.py target/release/zplayer.exe mpv-dev-x86_64-20261113-git-0b7ed67.7z dist`。脚本检查后端原始压缩包哈希，并收集许可证、源代码和两种字体配置。

## 参考与许可

界面的深色导航、蓝色选中标记、按颜色区分的指标和文档布局参考 [Argus](https://github.com/Ray-lea/Argus) 的 [GPUI 布局](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/layout.rs) 和[主题实现](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/theme.rs)。Rust 与 libmpv 集成及交互设计参考 [Lumiere](https://github.com/vgarleanu/lumiere) 和 [RVP](https://github.com/woffko/rvp)。zPlayer 的标志和界面独立绘制。

zPlayer 源码按 [AGPL-3.0-only](LICENSE) 提供。第三方组件保留各自许可。便携包中的 licenses 目录包含构建信息和许可声明。

- [Windows 后端构建](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) 使用未修改的 [libmpv-2.dll 原始包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/mpv-dev-x86_64-20261113-git-0b7ed67.7z)，对应 [源码包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/libmpv-windows-20261113-2-sources.tar.xz)。原始 7z 的 SHA-256 为 `c774ffc6b8891e3891cfc62550c9553e402881311ee44751f06691e5b869aeaf`。
- zplayer UI 和 zplayer Text 是 [Noto Sans CJK SC](https://github.com/notofonts/noto-cjk) 的改名子集，遵循 SIL OFL 1.1。生成脚本见 [assets/font.py](assets/font.py)。
- 播放截图使用 NASA / Bill Anders 的 [Earthrise（地出）](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg)，阿波罗 8 号任务 AS08-14-2383。原图裁为宽屏，字幕为演示用文案。
