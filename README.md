# SwiftPlay 0.1.0

面向本地视频的 Rust 桌面播放器。Windows x64 提供便携包，Linux 可从源码构建。控制栏与菜单由 Rust 绘制到 mpv 的 OSD 层，视频由 libmpv 原生窗口呈现。

## Windows 快速使用

1. 在 Windows 10 22H2 或 Windows 11 x64 上完整解压便携包，保留 DLL 和字体目录。无需安装 Rust、mpv 或第三方解码包。
2. 双击 `swiftplay.exe`，点「打开视频」。也可以把视频拖到程序图标上，或右键视频，通过「打开方式」选择此程序。把它设为 MP4 的默认程序即可双击播放。
3. 将 `电影.zh.srt` 或 `电影.ass` 放到 `电影.mp4` 旁，打开视频时会自动匹配。字幕菜单可选内嵌轨、加载外挂、关闭字幕。建议使用 UTF-8 字幕。内嵌或外部 ASS 自带的定位和字体可能覆盖默认样式。
4. 移动鼠标显示控制栏。点击进度条跳转。右键或点击倍速按钮可选 0.25× 至 4× 共 11 档，默认保持音高。点击「音量」切换静音，滚轮调音量。

支持的容器、编解码器与字幕以所用 libmpv / FFmpeg 版本为准。常用格式包括 MP4、MKV、MOV、AVI、WebM、TS，以及 SRT、ASS、SSA 和 WebVTT。

| 操作 | 按键 |
| --- | --- |
| 打开视频 / 加载外挂字幕 | Ctrl+O / Ctrl+S |
| 播放、暂停、播完重播 | 空格或单击画面 |
| 进入或退出全屏 | 双击画面、F 或回车 |
| 关闭弹出菜单 / 退出全屏 | Esc |
| 快退 / 快进 5 秒 | ← / → |
| 音量 / 静音 | ↑ ↓、滚轮 / M |
| 减速 / 加速 / 恢复原速 | X / C / Z，也可用 [ / ] / 退格 |
| 切换字幕 / 隐藏或显示字幕 | J / V |
| 字幕提前 / 延后 0.1 秒 | Ctrl+← / Ctrl+→ |
| 切换音轨 | A |
| 查看分辨率、解码器与丢帧 | I |
| 退出 | Q 或关闭窗口 |

## 性能和排查

- 默认使用 mpv 的 auto-safe 硬解选择，失败时允许软件解码。按 I 检查实际使用的解码器。Windows 如果遇到驱动兼容性问题，可在终端尝试 `swiftplay.exe --software "D:\Videos\movie.mp4"`，这会关闭硬解并使用 OpenGL 输出。
- 不加载用户 mpv 配置或外部脚本。没有后台媒体库、缩略图扫描、常驻服务。仅在控制栏可见时更新播放进度，静止后隐藏控制栏，Rust 事件循环阻塞等待下一条消息。
- 解复用器前向、回看缓冲目标分别为 32 MiB、8 MiB。播放器还需要解码帧、库、音频、字体和显存等空间，总内存会更高。Windows 优先使用系统微软雅黑，缺少时才启用随包的常用简繁体字幕字库。罕见字形可能需要额外系统字体。
- 可用 `swiftplay.exe "D:\Videos\movie.mp4" --speed 1.5 --sub "D:\Videos\other.srt"` 指定起始倍速和字幕。一次打开一个视频。可将环境变量 `SWIFTPLAY_LOG` 设为可写日志文件路径来排查问题。日志可能包含本地文件名，分享前请检查。
- 便携版没有代码签名。建议仅使用来源可信的视频与字幕。

### 本机测速

在解压目录打开 PowerShell，替换视频路径。第一轮和后续轮次分开观察。

```powershell
$video = 'D:\Videos\movie.mp4'
1..6 | ForEach-Object {
    $log = New-TemporaryFile
    Start-Process .\swiftplay.exe -ArgumentList "--probe `"$video`"" -Wait -RedirectStandardOutput $log.FullName
    Get-Content $log.FullName
    Remove-Item -LiteralPath $log.FullName
}
```

`restart_ms` 从程序进入 main 到首个 MPV_EVENT_PLAYBACK_RESTART 事件，包含加载播放库和初始化输出的时间。此模式会在播放启动时退出，省略交互控件。屏幕实际显示首帧的时间还受桌面合成与显示器影响。`--probe --headless` 仅供无窗口解码验证。

### 实测记录

在 Debian 13 的 Xvfb 独立虚拟屏幕上运行 Linux release 版，用 FFmpeg 生成 12 秒的 1080p30 H.264 MP4，带 AAC 静音轨和外挂中文 SRT。软件解码，X11 输出，ALSA 虚拟音频。每次新建进程，从启动前到测试图红色色带首次出现在屏幕上计时，约每 4 ms 采样一次。文件可能已在系统缓存中。

| 测试 | 首次启动 | 随后 5 次的中位数 | 播放时 RSS | CPU（单核为 100%） |
| --- | ---: | ---: | ---: | ---: |
| 第一组 | 329 ms | 371 ms | 185.9 MiB | 46.7% |
| 第二组 | 463 ms | 523 ms | 182.6 MiB | 48.0% |

每组最后一次首帧出现 2.6 秒后读取 RSS，随后 3 秒取 CPU 使用率。两组共 12 次，范围 329–599 ms。上述结果只代表这次 Linux 虚拟显示测试，未与 PotPlayer 作同机对比。Windows x64 包在 Wine 10 中验证了视频画面、原生选文件、外挂与内嵌中文 SRT、鼠标选择倍速。Wine 的图形驱动模拟有额外耗时。没有原生 Windows GPU、扬声器或真实高码率 4K 测试条件。

## 源码构建

需要 Rust 1.85 或更新版本。推荐使用锁定依赖构建。

- Windows x64 在 VS 开发者环境执行 `cargo build --release --locked`，将生成的 `target\release\swiftplay.exe` 放到便携目录，保留同目录下的 `libmpv-2.dll` 和 `vulkan-1.dll`。也可使用下文的原始发行包和 assets 中的字体自行组装。将 SwiftPlayUI.otf 放入 ui-fonts，SwiftPlayText.otf 放入 sub-fonts。Linux 交叉构建需 MinGW-w64 GCC，安装 Rust 的 x86_64-pc-windows-gnu 目标后执行 `cargo build --release --locked --target x86_64-pc-windows-gnu`。
- Linux 以 Debian 13 为例，安装 `libmpv2 zenity fonts-noto-cjk`，执行 `cargo build --release --locked` 和 `target/release/swiftplay /path/to/movie.mp4`。文件选择器用 zenity，音频按 PipeWire、PulseAudio、ALSA 顺序尝试。测试版本为 libmpv.so.2.5.0。
- 测试可执行 `cargo test` 和 `cargo clippy --all-targets -- -D warnings`。Linux 构建 release 后，用 `tests/smoke.sh` 验证 MP4、MKV、音频、字幕、中文路径、倍速及坏文件，需 FFmpeg。用 `xvfb-run -a -s "-screen 0 1366x768x24" python3 tests/first_frame.py` 测首帧，需 Xvfb、xauth、xdotool、libX11、FFmpeg 和 Python psutil。仅在独立空白虚拟屏幕运行此脚本。

## 设计参考与依赖

阅读了 [Lumiere](https://github.com/vgarleanu/lumiere) 的 Rust / libmpv 集成示例及 [RVP](https://github.com/woffko/rvp) 的桌面播放器交互设计。此项目独立实现，未直接复制这两个项目的代码。Rust 调用 libmpv 客户端 API 2.x，媒体数据始终由播放引擎处理。后端只在程序启动时动态加载。

SwiftPlay 源码按 GPL-3.0-or-later 提供。第三方组件保留各自许可证。便携包中 licenses 目录包含相关声明。

- [mpv 源码](https://github.com/mpv-player/mpv/tree/afd386480c) 及 [Windows 构建工程](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210)，使用未修改的 [mpv-dev-x86_64 压缩包](https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-dev-x86_64-20261210-git-afd386480c.7z) 内的 libmpv-2.dll，含 FFmpeg 等依赖。压缩包 SHA-256 为 `9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5`。
- [Khronos Vulkan Loader](https://github.com/KhronosGroup/Vulkan-Loader) 由 [MSYS2](https://repo.msys2.org/mingw/mingw64/mingw-w64-x86_64-vulkan-loader-1~1.4.370.0-1-any.pkg.tar.zst) 提供。包 SHA-256 为 `af736b3a5b1fa4d97fc6543ef3e294635c13fbb359939b969c467f8dff942e05`。
- SwiftPlay UI 和 SwiftPlay Text 是 [Noto Sans CJK SC](https://github.com/notofonts/noto-cjk) 的改名子集，遵循 SIL OFL 1.1。生成脚本见 assets/font.py。
