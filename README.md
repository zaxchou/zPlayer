<div align="center">

<img src="assets/icon.svg" width="80" alt="zplayer 标志">

# zplayer

**面向本地视频的轻量 Rust 播放器**

Windows x64 · 0.3.0 预览版 · Rust 2024 · GPL-3.0-or-later

[快速开始](#快速开始) · [性能实测](#性能实测) · [快捷键](#快捷键) · [硬件解码](#硬件解码) · [源码构建](#源码构建)

</div>

![zplayer 首页](docs/home.png)

## 快速开始

1. 在 Windows 10 22H2 或 Windows 11 x64 上完整解压，保留 `libmpv-2.dll` 和字体目录。双击 `zplayer.exe`，点击「打开视频」或拖入文件。便携版尚未签名。
2. 要接管双击播放，先把目录放到长期使用的位置。按 **F2** 选「是」，在 Windows「默认应用」中找到 **zplayer**，确认 MP4、MKV 等所需格式。注册仅对当前用户生效，最终由你在系统中选择。升级自 SwiftPlay 时，建议在删除旧目录前用旧版 F2 取消旧注册。
3. 同目录的 `电影.zh.srt` 或 `电影.ass` 会与 `电影.mp4` 自动匹配。也可以用字幕菜单选择内嵌轨、加载外挂或关闭字幕。建议使用 UTF-8。
4. 播放时移动鼠标显示控制栏，右键打开 12 档倍速，范围为 0.25× 到 4×，默认保持音高。按 **I** 查看实际解码路径，按 **F1** 查看常用按键。

ZIP 标准包带有常用简繁体字幕字体，系统缺少微软雅黑时才加载。7z 精简包保留中文界面，中文字幕使用系统字体。两者使用相同的可执行文件和播放库。

![播放信息、中文字幕和倍速菜单](docs/player.png)

*上图为 Wine 兼容性测试中的 2 fps 渐变样片。资源读数包含软件图形渲染开销。*

## 性能实测

### Windows 文件大小

| 文件 | SwiftPlay 0.2 | zplayer 0.3 |
| --- | ---: | ---: |
| Rust 主程序 | 461 KiB | 442 KiB |
| 播放库 | 117.6 MiB | 36.9 MiB |

新版选用保留 D3D11、OpenGL 和 libass 的精简 libmpv 构建，播放库缩小约 69%。不再额外捆绑 Vulkan Loader。DLL 的磁盘大小与播放时的工作集是两项独立指标。

### 本地软解

在同一个 Linux 虚拟屏幕上，播放带中文字幕的 1080p30 视频。每版各启动 6 次，检测画面像素，取中位数。首帧由 **282.5 ms 降至 252.5 ms**（约 11%），RSS 从 119.30 MiB 增至 120.55 MiB，单核口径 CPU 占用从 40.85% 降至 38.15%。两版的首帧范围有重叠，样本量小，且未清空文件缓存。

以下为 Linux 四核配额下的 6 秒 MP4 测试，X11 窗口缩放显示，使用有时钟的空音频输出。每组先旧版后新版，各一次。启动耗时从进入程序计到 mpv 报告播放启动，屏幕首帧另测。箭头左侧为 0.2，右侧为 0.3。

| 视频 | 启动 ms | 峰值 RSS MiB | 进程 CPU 秒 | 输出丢帧 | 播放耗时 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1080p H.264 30 fps | 364 → 369 | 85 → 86 | 2.62 → 2.38 | 0 → 0 | 5.94 → 5.94 |
| 4K H.264 30 fps | 732 → 300 | 257 → 182 | 7.60 → 5.99 | 6 → 0 | 5.94 → 5.94 |
| 4K HEVC 10 位 24 fps | 823 → 469 | 441 → 340 | 12.75 → 11.40 | 0 → 0 | 5.89 → 5.92 |
| 8K H.264 30 fps | 2636 → 602 | 815 → 619 | 27.82 → 25.64 | 136 → 120 | 6.99 → 7.33 |
| 8K HEVC 10 位 24 fps | 4241 → 1349 | 1568 → 1283 | 57.98 → 53.02 | 65 → 42 | 14.23 → 15.51 |

两段 4K 样片在新版中实时播完且无报告丢帧。8K 的启动和内存有改善，整段耗时却有所增加，两版都无法在这台机器上实时播放 8K。以上为合成短片，未覆盖长时间播放、HDR 显示、真实声卡或原生 Windows GPU。Windows 版在 Wine 下验证了窗口、字幕、倍速、换片和注册表操作。尚未验证原生 Windows 默认应用设置页面及硬解性能。

[完整测量方法及 Windows 复测命令](docs/benchmark.md) · [原始数据](tests/resolutions.csv) · [首帧记录](tests/first_frame.txt)

## 快捷键

| 操作 | 按键 | 操作 | 按键 |
| --- | --- | --- | --- |
| 打开视频 | Ctrl+O | 载入字幕 | Ctrl+S |
| 暂停、继续或重播 | 空格 | 全屏 | F、回车或双击 |
| 前后跳转 5 秒 | ← / → | 音量、静音 | ↑ / ↓、滚轮、M |
| 减速、加速、原速 | X / C / Z | 切换音轨 | A |
| 切换、显隐字幕 | J / V | 字幕提前、延后 0.1 秒 | Ctrl+← / Ctrl+→ |
| 播放信息 | I | [快捷键面板](docs/keys.png) | F1 |
| 关闭面板或退出全屏 | Esc | 退出 | Q |

**Windows 文件关联** 支持 MP4、MKV、MOV、WebM、AVI、FLV、WMV、M4V、TS、M2TS、MPG、MPEG、3GP、MXF、MTS、VOB、OGV、ASF、RM、RMVB、3G2、F4V、DivX 共 23 种扩展名。TS 也可能是 TypeScript 文件，请按需选择。具体解码能力取决于码流和后端。

移动后在新位置重新注册。删除前先在系统中选择其他默认应用，再按 F2 选「否」并确认。命令行可用 `--register`、`--defaults` 和 `--unregister`。程序不写入 UserChoice。

## 硬件解码

原生 Windows 默认使用 D3D11 输出及 D3D11VA 硬解，解码器和渲染器共享同一设备，尽量避免视频帧回传系统内存。若硬解不支持当前文件，则交由软件解码。按 I 查看路径、输出丢帧及资源占用。打开面板时每秒读取一次当前进程的 CPU 和工作集，关闭后停止采样。

| 启动方式 | 用途 |
| --- | --- |
| `zplayer.exe "D:\Video\movie.mp4"` | 同一安装目录下已运行的普通实例可直接换片。首次播放跳过空白首页 |
| `zplayer.exe --new-window "movie.mp4"` | 创建独立窗口 |
| `zplayer.exe --speed 1.5 --sub "other.srt" "movie.mp4"` | 指定起始倍速和外挂字幕 |
| `zplayer.exe --quality "movie.mp4"` | 使用播放库原有的高质量缩放。Windows 默认走双线性缩放，减少中间纹理和渲染步骤。大幅缩小画面时可能损失细节或产生锯齿 |
| `zplayer.exe --auto-hwdec "movie.mp4"` | 使用 mpv 自动选择兼容的解码路径 |
| `zplayer.exe --software "movie.mp4"` | 关闭硬解，Windows 改用 OpenGL 输出。Wine 默认使用此路径 |
| `zplayer.exe --zero-copy "movie.mp4"` | 实验性直接采样 D3D11 解码表面，部分驱动可能出现花屏或边缘错误 |

### 资源控制

- Rust 在 mpv 原生窗口上画一层控制栏。进度可见时每秒更新 4 次，静止后隐藏。没有常驻后台服务、媒体库扫描或独立 UI 渲染线程。正常退出后释放播放引擎。
- 从解复用器已有的轨道信息选择解码线程数。在最多 6 核的设备上，常规 30 fps 视频的 1080p、4K、8K 分别选择 2、3、4 个线程。较高负载和元数据缺失时可交给解码器自动决定。打开文件后改变倍速不会重启解码器。
- 前向、回看缓冲目标为 12 MiB 和 2 MiB，本地预读目标为 0.5 秒。总占用还包括解码帧、字体、音频、渲染资源及动态库。
- Linux X11 环境缺少可用显卡时跳过 GPU 初始化，使用 Xv 或 X11 和双线性缩放。细节可能略软。可用 `--auto-hwdec` 重新启用自动探测。
- 不读取用户 mpv 配置或外部脚本。排查问题时可将环境变量 `ZPLAYER_LOG` 指向可写的日志文件。日志可能含有文件路径，请在分享前检查。

## 源码构建

需要 Rust 1.85 或更新版本。运行 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings` 检查代码。

- **Windows x64** 在装有 Windows SDK 和 rc.exe 的 VS 开发者终端中运行 `cargo build --release --locked`。把 `target\release\zplayer.exe` 放到已解压的发行目录，或在同级放置下方指定的 `libmpv-2.dll`、`ui-fonts\zplayerUI.otf` 和可选的 `sub-fonts\zplayerText.otf`。源码包中的字体文件在 assets 中。便携包附带的源码共用 ui-fonts 和 sub-fonts 中的字体。
- **Linux 交叉构建** 安装 MinGW-w64、windres 和 Rust 的 x86_64-pc-windows-gnu 目标，运行 `cargo build --release --locked --target x86_64-pc-windows-gnu`。
- **Linux 本地构建** 在 Debian 13 上安装 `libmpv2 zenity fonts-noto-cjk`，运行 `cargo build --release --locked` 和 `target/release/zplayer /path/to/movie.mp4`。zenity 用于文件选择器。

组装便携包需要 Python 3.11+、7-Zip 和 Cargo 本地依赖缓存。在源码根目录运行 `python tools/package.py target/release/zplayer.exe mpv-dev-x86_64-20261113-git-0b7ed67.7z dist`。脚本检查后端原始压缩包哈希，并收集许可证、源代码和两种字体配置。

## 参考与许可

界面的深色导航、蓝色选中标记、按颜色区分的指标和文档布局参考 [Argus](https://github.com/Ray-lea/Argus)。Rust 与 libmpv 集成及交互设计参考 [Lumiere](https://github.com/vgarleanu/lumiere) 和 [RVP](https://github.com/woffko/rvp)。zplayer 的标志和界面独立绘制。

zplayer 源码按 [GPL-3.0-or-later](LICENSE) 提供。第三方组件保留各自许可。便携包中的 licenses 目录包含构建信息和许可声明。

- [Windows 后端构建](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) 使用未修改的 [libmpv-2.dll 原始包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/mpv-dev-x86_64-20261113-git-0b7ed67.7z)，对应 [源码包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/libmpv-windows-20261113-2-sources.tar.xz)。原始 7z 的 SHA-256 为 `c774ffc6b8891e3891cfc62550c9553e402881311ee44751f06691e5b869aeaf`。
- zplayer UI 和 zplayer Text 是 [Noto Sans CJK SC](https://github.com/notofonts/noto-cjk) 的改名子集，遵循 SIL OFL 1.1。生成脚本见 [assets/font.py](assets/font.py)。
