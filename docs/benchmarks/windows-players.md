# Windows x64 · zPlayer / PotPlayer / VLC

| 播放器 / Player | 安装包 / Installer | 带音轨 / AAC | 无音轨 / Video only |
| --- | ---: | ---: | ---: |
| zPlayer 0.8.0 | 12.8 MB | 348 ms | 275 ms |
| PotPlayer 26.10.21 | 51.3 MB | — | 1104.5 ms |
| VLC 3.0.24 | 46.3 MB | 608 ms | 434 ms |

**从启动到看到画面**　每轮都在同一台 Windows Server 2025 虚拟机上，用同一段 1080p 本地视频。各预热一次，再轮换顺序，各测 6 次取中位数。计时包括创建进程，直到屏幕上出现指定图案。两轮分别使用独立虚拟机，只在同一列内对比。

- [带音轨](https://github.com/zaxchou/zPlayer/actions/runs/52829346801)　zPlayer 比 VLC 少等 260 毫秒。PotPlayer 的两个启动程序在这台测试机上都报播放错误，未取得有效时间。没有把超时算作启动用时。
- [无音轨](https://github.com/zaxchou/zPlayer/actions/runs/52829553438)　移除音轨，视频流保持不变。三款播放器都能显示画面。zPlayer 比 PotPlayer 少等约 0.83 秒，比 VLC 少等约 0.16 秒。
- **海报上的约 0.3 秒** 来自上述两组结果，各自四舍五入到小数点后一位。另一个 [0.23 秒的早期记录](0.8.0.md) 只计到播放器内部报告开播，未用于横评。

**Launch to visible video.** Each column uses a separate Windows Server 2025 runner. Within each run, all players shared one desktop and one local clip. After one warm-up each, the script rotated through all launch orders, measuring six launches per working player. The timer includes process creation. Compare only within a column.

- [With silent AAC](https://github.com/zaxchou/zPlayer/actions/runs/52829346801) · [script](https://github.com/zaxchou/zPlayer/blob/77314f7/.github/compare/first_frame.py). Both PotPlayer launchers reported an error on this VM. No timeout was substituted for a measurement.
- [Video only](https://github.com/zaxchou/zPlayer/actions/runs/52829553438) · [script](https://github.com/zaxchou/zPlayer/blob/db453a5/.github/compare/first_frame.py). Removing audio without re-encoding the video allowed all three players to display the clip. The two jobs do not establish a cause for the earlier failure.
- The cover rounds the two zPlayer medians to one decimal place. This benchmark says nothing about other files, physical GPUs or cold starts.

## 安装包 / Installers

| Windows x64 EXE | Bytes | Source |
| --- | ---: | --- |
| zPlayer 0.8.0 | 12,848,751 | [GitHub Release](https://github.com/zaxchou/zPlayer/releases/tag/v0.8.0) |
| PotPlayer 26.10.21.0 | 51,257,600 | [WinGet · Daum.PotPlayer](https://github.com/microsoft/winget-pkgs/blob/master/manifests/d/Daum/PotPlayer/26.10.21.0/Daum.PotPlayer.installer.yaml) |
| VLC 3.0.24 | 46,269,360 | [WinGet · VideoLAN.VLC](https://github.com/microsoft/winget-pkgs/blob/master/manifests/v/VideoLAN/VLC/3.0.24/VideoLAN.VLC.installer.yaml) |

均为 Windows 64 位 EXE 安装包的实际下载大小，1 MB = 1,000,000 字节。zPlayer 安装包约为 PotPlayer 的 25.1%。安装包大小与安装后占用、播放时内存用量是不同指标。

The [workflow](../../.github/workflows/compare.yml) checks the SHA-256 of each download before extraction. Sizes are for full Windows x64 EXE installer downloads. They do not represent installed sizes or working sets. PotPlayer's vendor URL points to the latest version and can change. A hash mismatch stops the job.

## 测量方法 / Protocol

[Run the workflow](https://github.com/zaxchou/zPlayer/actions/workflows/compare.yml) once per mode. Select **Include the silent AAC track** for the audio column. Leave it unchecked for video only.

用同一台 Windows Server 2025 虚拟机，分别启动 zPlayer 免安装版和从官方安装包中解压的 PotPlayer、VLC。每次新建进程，打开同一个本地 MP4 文件。窗口中出现测试图案才停止计时。VLC 关闭首次启动时的隐私询问和更新提示。

这段合成短片便于检测屏幕颜色。测试反映的是这台机器上打开简单文件的时间，无法推断其他电脑、复杂影片、冷启动、硬件解码或长时间播放的表现。

The [measurement script](../../.github/compare/first_frame.py) uses a monotonic timer starting just before creating the process. It enumerates windows owned by that process and polls two green pixels at the center of the largest visible window, 40 pixels apart, with a 5 ms sleep between samples. The script stops each process after detection. VLC's privacy and update prompts are disabled. The local [8-second clip](../../.github/compare/first.mp4) is a synthetic 1920 × 1080 H.264 pattern at 30 fps with silent AAC. No filesystem cache flush is performed.

Recreate the clip with FFmpeg

```sh
ffmpeg -f lavfi -i color=0x00ff00:s=1920x1080:r=30 -f lavfi -i anullsrc=r=48000 \
  -vf "drawbox=x=0:y=0:w=iw/6:h=ih:color=magenta:t=fill,drawbox=x=iw*5/6:y=0:w=iw/6:h=ih:color=magenta:t=fill,drawbox=x=0:y=0:w=iw:h=ih/9:color=blue:t=fill" \
  -t 8 -c:v libx264 -preset veryfast -pix_fmt yuv420p -c:a aac -movflags +faststart first.mp4
ffmpeg -i first.mp4 -c:v copy -an -movflags +faststart video-only.mp4
```

[Earlier internal measurements / 历史测试](0.8.0.md) · [Hardware testing / 硬件测试](../benchmark.md)
