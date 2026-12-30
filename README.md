# SwiftPlay 0.2.0

面向本地视频的 Rust 桌面播放器。Windows x64 提供便携包，Linux 可从源码构建。控制栏与菜单由 Rust 绘制到 mpv 的 OSD 层，视频由 libmpv 原生窗口呈现。

## Windows 快速使用

1. 在 Windows 10 22H2 或 Windows 11 x64 上完整解压便携包，保留 DLL 和字体目录。无需安装 Rust、mpv 或第三方解码包。
2. 双击 `swiftplay.exe` 后点「打开视频」，也可以将视频拖到程序图标上。要让双击 MP4、MKV 等文件直接播放，请在首页点「默认播放器」。
3. 将 `电影.zh.srt` 或 `电影.ass` 放到 `电影.mp4` 旁，打开视频时会自动匹配。字幕菜单可选内嵌轨、加载外挂、关闭字幕。建议使用 UTF-8 字幕。内嵌或外部 ASS 自带的定位和字体可能覆盖默认样式。
4. 移动鼠标显示控制栏。点击进度条跳转。右键或点击倍速按钮可选 0.25× 至 4× 共 12 档，默认保持音高。点击扬声器图标切换静音，滚轮调音量。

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
| 查看分辨率、解码器与丢帧，Windows 还显示 CPU 与内存 | I |
| 管理 Windows 文件关联 | F2 |
| 退出 | Q 或关闭窗口 |

## 设为 Windows 默认播放器

1. 先把解压后的文件夹放在准备长期使用的位置。打开 SwiftPlay 后点「默认播放器」，播放中也可按 F2。
2. 选「是」注册当前用户的视频格式，程序会打开 Windows 的「默认应用」。如果系统没有定位到 SwiftPlay，请在列表中搜索 SwiftPlay 或按扩展名搜索 `.mp4`。
3. 在系统设置确认要用 SwiftPlay 打开的格式。Windows 版本不同，可能需要为各格式分别确认。只注册候选应用不会替换当前默认值，也不需要管理员权限。

支持 23 种扩展名，包括 MP4、MKV、MOV、WebM、AVI、FLV、WMV、M4V、TS、M2TS、MPG、MPEG、3GP、MXF、MTS、VOB、OGV、ASF、RM、RMVB、3G2、F4V、DivX。TS 也可能用于 TypeScript 源码，请按需选择。

移动程序后，在新目录重新注册。删除程序前，先在系统中更换默认应用，再按 F2，选「否」并确认取消注册。程序仅维护当前用户下 SwiftPlay 的能力声明、打开命令和候选应用，不写入 UserChoice。也可单独运行 `swiftplay.exe --register`、`swiftplay.exe --defaults` 或 `swiftplay.exe --unregister`。

## 性能和排查

- Windows 默认使用 D3D11 输出与 D3D11VA 原生硬解。成功时帧保留在 GPU 上。硬解不可用时回退软解，跳过其他复制回系统内存的解码器探测。按 I 查看实际解码方式。Windows 下再等一秒，可看到程序平均 CPU 占用（按可用逻辑处理器总量折算）和进程工作集。工作集包括共享库，不包括全部显存。平时不轮询这些数据。
- 若某个文件或驱动有问题，可单独尝试以下一种启动参数。

| 命令 | 用途 |
| --- | --- |
| `swiftplay.exe --auto-hwdec "D:\Videos\movie.mp4"` | 让 mpv 自动选择更多可用后端，适用于 D3D11VA 不兼容的设备 |
| `swiftplay.exe --software "D:\Videos\movie.mp4"` | 关闭硬解，Windows 改用 OpenGL 输出 |
| `swiftplay.exe --zero-copy "D:\Videos\movie.mp4"` | Windows 实验选项，直接采样 D3D11 解码表面，尝试进一步减少显存内复制。部分驱动可能花屏或出现边缘错误，默认关闭 |

- 直接打开视频会跳过空白窗口，播放引擎准备好后再绘制控制栏。根据容器内的分辨率、帧率和打开时的倍速，在创建解码器前为常见 1080p30 视频选用 2 个软件解码线程，较高帧率使用 4 个。4K、超过 60 帧每秒的负载以及信息不全的视频交由解码器自动选择。切换倍速不会重启解码器。
- Linux 环境检测不到 GPU 且运行在 X11 时直接使用 Xv 或 X11，跳过无效的 GPU 初始化，改用双线性缩放以降低开销。无 GPU 时高频细节可能比高质量缩放略软，亦可用 `--auto-hwdec` 恢复自动探测。
- 不加载用户 mpv 配置或外部脚本。没有后台媒体库、缩略图扫描、常驻服务。仅在控制栏可见时更新播放进度，静止后隐藏控制栏，Rust 事件循环阻塞等待下一条消息。
- 解复用器前向、回看缓冲目标分别为 12 MiB、2 MiB。本地预读目标为 0.5 秒。播放器还需要解码帧、库、音频、字体和显存等空间，总内存会更高。Windows 优先使用系统微软雅黑，缺少时才启用随包的常用简繁体字幕字库。罕见字形可能需要额外系统字体。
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

两个版本交替先后顺序，每版 6 次，表中采用中位数。每次在首帧后 2.6 秒读取 RSS，再取 3 秒 CPU 使用率。CPU 百分比在此以单个逻辑核心为 100%，与程序在 Windows 上显示的整机比例不同。

| 版本 | 首帧 | RSS | CPU |
| --- | ---: | ---: | ---: |
| 0.1.0 | 429 ms | 182.9 MiB | 47.5% |
| 0.2.0 | 246 ms | 119.35 MiB | 37.7% |

0.2.0 六次的首帧范围为 229–434 ms。结果按未四舍五入的中位数计算，首帧耗时降低约 43%，RSS 降低约 35%，CPU 降低 9.8 个百分点。逐次数据见 tests/benchmark.csv。

上述结果来自 Linux 虚拟屏幕，涵盖无 GPU 环境下的初始化和缩放优化。Windows 便携包使用 Wine 10 检查了 D3D11VA 失败后的软件回退、显示菜单、字幕、打开文件和当前用户注册表的写入与移除。Wine 依赖软件模拟图形和驱动，额外开销很大。本次 Win64 版在 Wine 上打开 1080p 视频，日志约 2.3 秒后进入播放。尚未在原生 Windows 上验证实际硬解负载、默认应用设置页的确认过程、真实声卡和高码率 4K 播放。

## 源码构建

需要 Rust 1.85 或更新版本。推荐使用锁定依赖构建。

- Windows x64 在安装了 Windows SDK（含 rc.exe）的 VS 开发者环境执行 `cargo build --release --locked`，将生成的 `target\release\swiftplay.exe` 放到便携目录，保留同目录下的 `libmpv-2.dll` 和 `vulkan-1.dll`。也可使用下文的原始发行包和 assets 中的字体自行组装。将 SwiftPlayUI.otf 放入 ui-fonts，SwiftPlayText.otf 放入 sub-fonts。Linux 交叉构建需 MinGW-w64 GCC 和 windres，安装 Rust 的 x86_64-pc-windows-gnu 目标后执行 `cargo build --release --locked --target x86_64-pc-windows-gnu`。
- Linux 以 Debian 13 为例，安装 `libmpv2 zenity fonts-noto-cjk`，执行 `cargo build --release --locked` 和 `target/release/swiftplay /path/to/movie.mp4`。文件选择器用 zenity，音频按 PipeWire、PulseAudio、ALSA 顺序尝试。测试版本为 libmpv.so.2.5.0。
- 测试可执行 `cargo test` 和 `cargo clippy --all-targets -- -D warnings`。Linux 构建 release 后，用 `tests/smoke.sh` 验证 MP4、MKV、音频、字幕、中文路径、倍速及坏文件，需 FFmpeg。用 `xvfb-run -a -s "-screen 0 1366x768x24" python3 tests/first_frame.py` 测首帧，需 Xvfb、xauth、xdotool、libX11、FFmpeg 和 Python psutil。仅在独立空白虚拟屏幕运行此脚本。可把新旧两个可执行文件路径作为脚本参数进行交替对照。

## 设计参考与依赖

阅读了 [Lumiere](https://github.com/vgarleanu/lumiere) 的 Rust / libmpv 集成示例及 [RVP](https://github.com/woffko/rvp) 的桌面播放器交互设计。此项目独立实现，未直接复制这两个项目的代码。Rust 调用 libmpv 客户端 API 2.x，媒体数据始终由播放引擎处理。后端只在程序启动时动态加载。

SwiftPlay 源码按 GPL-3.0-or-later 提供。第三方组件保留各自许可证。便携包中 licenses 目录包含相关声明。

- [mpv 源码](https://github.com/mpv-player/mpv/tree/afd386480c) 及 [Windows 构建工程](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210)，使用未修改的 [mpv-dev-x86_64 压缩包](https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-dev-x86_64-20261210-git-afd386480c.7z) 内的 libmpv-2.dll，含 FFmpeg 等依赖。压缩包 SHA-256 为 `9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5`。
- [Khronos Vulkan Loader](https://github.com/KhronosGroup/Vulkan-Loader) 由 [MSYS2](https://repo.msys2.org/mingw/mingw64/mingw-w64-x86_64-vulkan-loader-1~1.4.370.0-1-any.pkg.tar.zst) 提供。包 SHA-256 为 `af736b3a5b1fa4d97fc6543ef3e294635c13fbb359939b969c467f8dff942e05`。
- SwiftPlay UI 和 SwiftPlay Text 是 [Noto Sans CJK SC](https://github.com/notofonts/noto-cjk) 的改名子集，遵循 SIL OFL 1.1。生成脚本见 assets/font.py。
