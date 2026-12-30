# zPlayer 操作指南

## 键盘操作时隐藏工具栏

默认开启。按左右键快进、快退时会立即收起底栏，连续按键不会把它唤回，字幕也会回到原位。空格、音量、倍速、全屏等键盘操作遵循同一规则。移动鼠标即可调出控制栏，右键仍打开倍速菜单。

按 **F3** 切换，或按 **F1** 点击面板底部的开关。蓝色代表开启。设置会保存在当前用户的配置目录。Windows 为 `%APPDATA%\zPlayer\keyboard-toolbar`，Linux 为 `$XDG_CONFIG_HOME/zPlayer/keyboard-toolbar`，未设置时使用 `~/.config/zPlayer/keyboard-toolbar`。若无法保存，选项在本次运行中仍然有效。

## 快捷键

| 操作 | 按键 | 操作 | 按键 |
| --- | --- | --- | --- |
| 打开视频 | Ctrl+O | 载入字幕 | Ctrl+S |
| 暂停、继续或重播 | 空格 | 全屏 | F、回车或双击 |
| 前后跳转 5 秒 | ← / → | 音量、静音 | ↑ / ↓、滚轮、M |
| 减速、加速、原速 | X / C / Z | 切换音轨 | A |
| 切换、显隐字幕 | J / V | 字幕提前、延后 0.1 秒 | Ctrl+← / Ctrl+→ |
| 播放信息 | I | [快捷键面板](keys.png) | F1 |
| 关闭面板或退出全屏 | Esc | 退出 | Q |

**Windows 文件关联** 支持 MP4、MKV、MOV、WebM、AVI、FLV、WMV、M4V、TS、M2TS、MPG、MPEG、3GP、MXF、MTS、VOB、OGV、ASF、RM、RMVB、3G2、F4V、DivX 共 23 种扩展名。TS 也可能是 TypeScript 文件，请按需选择。具体解码能力取决于码流和后端。

移动后在新位置重新注册。删除前先在系统中选择其他默认应用，再按 F2 选「否」并确认。命令行可用 `--register`、`--defaults` 和 `--unregister`。程序不写入 UserChoice。

## 硬件解码

原生 Windows 默认使用 D3D11 输出及 D3D11VA 硬解，解码器和渲染器共享同一设备，尽量避免视频帧回传系统内存。若硬解不支持当前文件，则交由软件解码。按 I 查看路径、输出丢帧及资源占用。打开面板时每秒读取一次当前进程的 CPU 和工作集，关闭后停止采样。

| 启动方式 | 用途 |
| --- | --- |
| `zPlayer.exe "D:\Video\movie.mp4"` | 同一安装目录下已运行的普通实例可直接换片。首次播放跳过空白首页 |
| `zPlayer.exe --new-window "movie.mp4"` | 创建独立窗口 |
| `zPlayer.exe --speed 1.5 --sub "other.srt" "movie.mp4"` | 指定起始倍速和外挂字幕 |
| `zPlayer.exe --quality "movie.mp4"` | 使用播放库原有的高质量缩放。Windows 默认走双线性缩放，减少中间纹理和渲染步骤。大幅缩小画面时可能损失细节或产生锯齿 |
| `zPlayer.exe --auto-hwdec "movie.mp4"` | 使用 mpv 自动选择兼容的解码路径 |
| `zPlayer.exe --software "movie.mp4"` | 关闭硬解，Windows 改用 OpenGL 输出。Wine 默认使用此路径 |
| `zPlayer.exe --zero-copy "movie.mp4"` | 实验性直接采样 D3D11 解码表面，部分驱动可能出现花屏或边缘错误 |

### 资源控制

- Rust 在 mpv 原生窗口上画一层控制栏。进度可见时每秒更新 4 次，静止后隐藏。没有常驻后台服务、媒体库扫描或独立 UI 渲染线程。正常退出后释放播放引擎。
- 从解复用器已有的轨道信息选择解码线程数。普通 1080p H.264 视频在起始负载不超过每秒 30 帧时使用一个解码线程，其他同帧率编码使用两个。最多 6 核时，常规 4K、8K 分别使用 3、4 个线程。较高负载和元数据缺失时可交给解码器自动决定。打开文件后改变倍速不会重启解码器。
- 前向、回看缓冲目标为 12 MiB 和 2 MiB，本地预读目标为 0.5 秒。总占用还包括解码帧、字体、音频、渲染资源及动态库。
- Linux X11 环境缺少可用显卡时跳过 GPU 初始化，使用 Xv 或 X11 和双线性缩放。细节可能略软。可用 `--auto-hwdec` 重新启用自动探测。
- 不读取用户 mpv 配置或外部脚本。排查问题时可将环境变量 `ZPLAYER_LOG` 指向可写的日志文件。日志可能含有文件路径，请在分享前检查。
