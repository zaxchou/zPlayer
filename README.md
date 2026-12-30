<div align="center">

[![zPlayer · 快、小、美 · 测试视频约 0.23 秒开播 · Windows 安装包约 13 MB · 明暗双主题](docs/brand/cover-zh.png)](https://github.com/zaxchou/zPlayer/releases/latest)

**zPlayer · 用 Rust 和 libmpv 打造的开源视频播放器**

**[下载 Windows 安装版](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-x64-setup.exe)**　·　[Windows 免安装版](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-x64-portable.zip)　·　[ARM64 和其他版本](#选择下载包)

| 快 · 约 0.23 秒开播 | 小 · 安装包约 13 MB | 美 · 现代简约的双主题 |
| :---: | :---: | :---: |
| 双击打开本地视频，优先使用显卡解码。按 I 就能查看解码方式。 | 免安装版也只需下载 16.4 MB，含解码库，比旧版标准包小约 31%。 | [浅色](docs/brand/prefs-light.png)与[深色](docs/brand/queue-dark.png)一键切换。快进时底栏自动收起，字幕看得清。 |

<sub>以上为 Windows x64 正式版数据。开播时间来自一次 1080p 视频测试，实际速度随电脑和视频而变。</sub>

[下载正式版 0.8.0](https://github.com/zaxchou/zPlayer/releases/latest)　·　[版本记录](CHANGELOG.md)　·　[实测方法](docs/benchmarks/0.8.0.md)　·　[反馈问题](https://github.com/zaxchou/zPlayer/issues/new/choose)

**简体中文**　·　[English](docs/README.en.md)　·　[繁體中文](docs/README.zh-TW.md)　·　[Español](docs/README.es.md)　·　[Deutsch](docs/README.de.md)　·　[日本語](docs/README.ja.md)　·　[한국어](docs/README.ko.md) <br>
[Français](docs/README.fr.md)　·　[Русский](docs/README.ru.md)　·　[Türkçe](docs/README.tr.md)　·　[Português (Brasil)](docs/README.pt-BR.md)　·　[Українська](docs/README.uk.md)　·　[العربية](docs/README.ar.md)

</div>

## 选择下载包

| 0.8.0 | 安装版 | 免安装版 |
| --- | --- | --- |
| **Windows x64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-x64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-x64-portable.zip) |
| **Windows ARM64** | [Setup](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-arm64-setup.exe) | [ZIP](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Windows-arm64-portable.zip) |
| **Linux x64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zplayer_0.8.0_amd64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Linux-x64-portable.tar.xz) |
| **Linux ARM64** | [DEB](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zplayer_0.8.0_arm64.deb) | [TAR.XZ](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/zPlayer-0.8.0-Linux-arm64-portable.tar.xz) |

[SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v0.8.0/SHA256SUMS.txt)

Windows 的安装程序仅为当前用户安装。也可以完整解压 ZIP，双击 `zPlayer.exe`，保留同目录的 `libmpv-2.dll`。按 **F2** 注册后，在系统设置中选择默认格式。Windows 包未签名，请核对校验和。

Linux 推荐 Debian 12 或 Ubuntu 24.04 及以上。使用下方命令安装，ARM64 请将 amd64 改为 arm64。解压版需要系统提供 libmpv2 和 Zenity。

```sh
sudo apt install ./zplayer_0.8.0_amd64.deb
```

Windows 可在后台从 GitHub 下载并校验正式版更新，按 F5 确认安装。按 F4 可关闭自动下载。已安装 0.8.0 预览版的用户可手动换用正式包。

应用界面支持简体中文、繁体中文和英语。ARM64 由交叉编译生成，尚未在实体 ARM64 设备上验证播放。

## 实测对比

**Windows 开播速度**　用正式版默认设置打开一段 1080p MP4，播放器在 0.23 秒后报告开始播放。计时从程序启动开始，未计入系统创建进程和显示器显示画面的时间。[查看 Windows 实测记录](docs/benchmarks/0.8.0.md)

**连续快进和首帧**　下面是另一组 Linux 对照测试，首帧计时包含启动进程和等画面出现的时间。两组时间不能直接对比。

| 实测对比 | 0.6.1 | 0.8.0 | Δ |
| --- | ---: | ---: | ---: |
| 连续快进后的等待 | 872 ms | **606 ms** | 缩短 30.5% |
| 首帧 | 255 ms | 277 ms | +22 ms |
| Windows x64 ZIP | 22.7 MiB | **15.7 MiB** | 减小 31% |

Linux x64 软解，1080p H.264。连按 12 次右键后到播放核心完成定位，每版各测 8 次。启动至屏幕出现首帧各测 20 次。均取中位数。首帧慢了 22 毫秒。体积对比采用旧版标准包和新版免安装包，新版使用系统字体。这里用 MiB 计量，15.7 MiB 约合 16.4 MB。

[实测方法](docs/benchmarks/0.8.0.md) · [D3D11VA / 4K / 8K](docs/benchmark.md)

## 播放与控制

| 浅色设置 | 深色播放列表 |
| :---: | :---: |
| [![浅色设置](docs/brand/prefs-light.png)](docs/brand/prefs-light.png) | [![深色播放列表](docs/brand/queue-dark.png)](docs/brand/queue-dark.png) |

| 快捷键 | 操作 |
| --- | --- |
| **Ctrl+O** | 打开或拖入视频。多选可连续播放。 |
| **L · Ctrl+L · Ctrl+Shift+S** | 显示播放列表、追加文件、导出 M3U8。 |
| **← → · F3** | 单击精确跳转，连按预览关键帧，松手后精确定位。用 F3 切换键盘操作时是否隐藏底栏。 |
| **J · V · A** | 换字幕、开关字幕、换音轨。同目录的同名字幕会自动加载。 |
| **右键 · Z** | 右键选择 0.25× 至 4×，共 12 档。按 Z 回到原速。 |
| **F4 · F6** | 切换浅色与深色，设置自动续播和跳转间隔。修改 skin.ini 后按 F6 重载。 |
| **I** | 查看解码方式和丢帧。Windows 优先使用 D3D11VA，实验性零拷贝需在 F4 开启并重启。 |

[完整操作指南](docs/guide.md) · [参与开发](CONTRIBUTING.md) · [skin.ini](assets/skin.ini) · [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/workflows/check.yml)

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
- 播放截图取自 Windows x64 版在 Wine 下的运行画面，使用 NASA / Bill Anders 的 [Earthrise（地出）](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg)，阿波罗 8 号任务 AS08-14-2383。原图裁为宽屏，字幕为演示用文案。
