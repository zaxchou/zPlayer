<div align="center">

[![zPlayer · 快、小、美 · 测试视频约 0.3 秒看到画面 · Windows 安装包约 13 MB · 明暗双主题](docs/brand/cover-zh.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer · 用 Rust 和 libmpv 打造的开源影音播放器**

**[下载 Windows 安装版](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe)**　·　[Windows 免安装版](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip)　·　[ARM64 和其他版本](#选择下载包)

| 快 · 约 0.25 秒看到画面 | 小 · 安装包约 13 MB | 美 · 现代简约的双主题 |
| :---: | :---: | :---: |
| 同一段无音轨视频，zPlayer 用了约 0.25 秒，PotPlayer 用了约 1.64 秒。 | Windows 安装包约为 PotPlayer 的四分之一，已包含解码库。 | [浅色](docs/brand/prefs-light.png)与[深色](docs/brand/queue-dark.png)一键切换。 |

**单手快进快退，工具栏不挡字幕。** 点按 ← 或 → 跳一步，按住连续预览，松开精确定位。移动鼠标就能唤回工具栏。

<sub>封面取自 0.8.0，上表为 1.4.0 在 Windows x64 虚拟机上的实测数据。测试视频为 1080p，预热后各测 6 次，取中位数，实际速度随电脑和视频而变。</sub>

[下载正式版 1.4.2](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本记录](CHANGELOG.md)　·　[实测方法](docs/benchmarks/1.4.0.md)　·　[反馈问题](https://github.com/zaxchou/zPlayer/issues/new/choose)

**简体中文**　·　[English](docs/README.en.md)　·　[繁體中文](docs/README.zh-TW.md)　·　[Español](docs/README.es.md)　·　[Deutsch](docs/README.de.md)　·　[日本語](docs/README.ja.md)　·　[한국어](docs/README.ko.md) <br>
[Français](docs/README.fr.md)　·　[Русский](docs/README.ru.md)　·　[Türkçe](docs/README.tr.md)　·　[Português (Brasil)](docs/README.pt-BR.md)　·　[Українська](docs/README.uk.md)　·　[العربية](docs/README.ar.md)

</div>

## 选择下载包

| 1.4.2 | 安装版 | 免安装版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zplayer_1.4.2_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/zPlayer-1.4.2-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.4.2/SHA256SUMS.txt)

Windows 的安装程序仅为当前用户安装。也可以完整解压 ZIP，双击 `zPlayer.exe`，保留同目录的 `libmpv-2.dll`。Windows 包未签名，请核对校验和。

**关联格式**　安装或升级后，按 **F2 → 添加或修复**（0.8.2 选「是」），关联 23 种视频、20 种音频格式。在 Windows 10 的「默认应用」里，分别为「音乐播放器」和「视频播放器」选择 zPlayer。Windows 11 可以按文件类型选择。系统会保留你的选择，直到你手动更改。

Linux 推荐 Debian 12 或 Ubuntu 24.04 及以上。使用下方命令安装，ARM64 请将 amd64 改为 arm64。解压版需要系统提供 libmpv2 和 Zenity。

```sh
sudo apt install ./zplayer_1.4.2_amd64.deb
```

首次使用时，界面默认跟随系统语言。悬停查看操作提示，按 **F1** 查看快捷键，按 **F12** 打开「关于与更新」查看更新日志。

按 **F4** 在 13 种界面语言、三档字号和两种布局密度之间切换。Windows 可在后台下载和校验更新，按 **F5** 手动检查。更新就绪后，点击首页的「重启更新」即可安装。在 F4 中开启「空闲时重启 zPlayer」可免去这一步。倒计时 10 秒内按 Esc 即可推迟，播放或暂停时不会自动重启。

ARM64 由交叉编译生成，尚未在实体 ARM64 设备上验证播放。

## Windows 播放器横评

**启动到看到画面** · **[1.4.0 · 实测详情](docs/benchmarks/1.4.0.md)**

同机对照 1.3.0，两台 Windows 虚拟机预热后打开无音轨 1080p 视频的等待时间都缩短了约 39%。首次编译着色器时没有提速。下表是单独的横向测试。

| Windows x64 | 安装包大小 | 带音轨 | 无音轨 |
| --- | ---: | ---: | ---: |
| **zPlayer 1.4.0** | **13.0 MB** | **226 ms** | **249.5 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1637.5 ms |
| VLC 3.0.24 | 46.3 MB | 573 ms | 763.5 ms |

<details>
<summary>0.8.0 · 1080p</summary>

| Windows x64 | 安装包大小 | 带音轨 | 无音轨 |
| --- | ---: | ---: | ---: |
| **zPlayer 0.8.0** | **12.8 MB** | **348 ms** | **275 ms** |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

两轮都用同一段 1080p 视频，分别保留和移除音轨。每轮在同一台 Windows 虚拟机上轮流启动播放器，预热后各测 6 次，取中位数。PotPlayer 在带音轨的测试中未能播放，因此这一格留空。

[测试方法与下载来源](docs/benchmarks/windows-players.md) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [D3D11VA / 4K / 8K](docs/benchmark.md)
</details>

## 播放与控制

[首页](docs/brand/home.png) · [快捷键](docs/brand/shortcuts.png) · [查看 Windows 硬解状态](docs/guide.md#硬件解码) · [1.4.0 的迭代记录](docs/roadmap-1.4.md)

| 浅色设置 | 深色播放列表 |
| :---: | :---: |
| [![浅色设置](docs/brand/prefs-light.png)](docs/brand/prefs-light.png) | [![深色播放列表](docs/brand/queue-dark.png)](docs/brand/queue-dark.png) |

| 快捷键 | 操作 |
| --- | --- |
| **Ctrl+O** | 打开或拖入视频和音乐，多选可连续播放。 |
| **L · Ctrl+L · Ctrl+Shift+S** | 显示播放列表、追加文件、导出 M3U8。 |
| **Ctrl+Shift+L** | 按自然顺序追加同一文件夹里的后续媒体。 |
| **Ctrl+J · Ctrl+B** | 切换第二字幕、切换文字字幕底色。 |
| **F1 · Tab · F8** | 按 F1 查看快捷键，Tab 翻页。按 F8 切换迷你窗口。 |
| **← → · F3** | 单击精确跳转，连按预览关键帧，松手后精确定位。用 F3 切换键盘操作时是否隐藏底栏。 |
| **, · . · Home** | 用英文逗号和句号后退、前进一帧，按 Home 回到开头。 |
| **Ctrl+↑ ↓ · Ctrl+← → · Ctrl+0** | 用 Ctrl+↑/↓ 调整字幕大小，Ctrl+←/→ 校准时间，Ctrl+0 重置。调整只对当前文件生效。 |
| **J · V · A** | 换字幕、开关字幕、换音轨。同目录的同名字幕会自动加载。 |
| **右键 · Z** | 右键选择 0.25× 至 4×，共 12 档。按 Z 回到原速。 |
| **F4 · F6** | 切换浅色与深色，设置自动续播和跳转间隔。修改 skin.ini 后按 F6 重载。 |
| **I** | 分别查看片源、窗口尺寸和系统缩放比例。查看解码方式和丢帧。Windows 优先使用 D3D11VA，实验性零拷贝需在 F4 开启并重启。 |

[完整操作指南](docs/guide.md) · [参与开发](CONTRIBUTING.md) · [skin.ini](assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

**保留播放列表**　按 **F4** 关闭「退出时清空列表」。正常退出时会把本地文件路径以明文保存在 `playlist.txt` 中。下次单独打开 zPlayer 时会选中上次播放的条目，按空格继续。直接双击文件会优先播放新文件。重新打开清空选项即可删除自动保存的列表。

正常关窗或切换视频时会保存进度。最近 128 个视频的记录只保留在本机，不记录明文路径。按 **F4** 可关闭续播。按 **F1** 查看快捷键，按 **Page Up / Page Down** 切换影片。

## 常见问题

<details>
<summary><b>怎样知道显卡正在解码？</b></summary>

按 **I** 看解码栏。出现 `d3d11va` 表示正在硬解。Windows 版可在 **F4 → D3D11 零拷贝** 中尝试直接采样解码表面，重启生效。出现画面异常时请关闭。是否可用取决于显卡、驱动、编码、分辨率、采样格式和位深。可用 `--auto-hwdec` 让 mpv 选择其他路径，或用 `--software` 排查驱动问题。更多选项见[操作指南](docs/guide.md)。
</details>

<details>
<summary><b>怎样提高缩小画面时的清晰度？</b></summary>

默认双线性缩放可减少中间纹理。大幅缩小后若出现锯齿，请使用 `zPlayer.exe --quality "movie.mp4"` 对比播放库的原始缩放效果。
</details>

<details>
<summary><b>如何迁移或移除文件关联？</b></summary>

升级自 SwiftPlay 时建议先用旧版 F2 取消旧注册。移动 zPlayer 后，在新目录按 F2 选「添加或修复」。删除前先在系统里选择其他默认播放器，再按 F2 选「移除关联」（0.8.2 选「否」）并确认。不会修改 Windows 的 UserChoice。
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
- 播放截图取自 Windows x64 版在 Wine 下的运行画面，使用 NASA / Bill Anders 的 [Earthrise（地出）](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg)，阿波罗 8 号任务 AS08-14-2383。原图裁为宽屏，字幕为演示用文案。
