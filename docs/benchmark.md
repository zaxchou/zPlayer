# 如何验证 zPlayer 的播放性能

[Windows 播放器横评](benchmarks/windows-players.md) · zPlayer、PotPlayer 与 VLC

[0.8.0 与 0.6.1 对照实测](benchmarks/0.8.0.md)

<a id="gpu-check"></a>
## 0.9.0 · 在自己的 Windows 电脑上比较四种显卡设置

下载 [Measure-Gpu.ps1](../tools/Measure-Gpu.ps1)。在 Windows PowerShell 5.1 或更高版本运行，替换程序和本地视频路径。每一轮都会分别启动默认、零拷贝、低延迟和两者组合四次，下一轮反转顺序。测试不会修改播放器设置，也不会上传结果。报告不含文件名。

```powershell
.\Measure-Gpu.ps1 -Player 'C:\Apps\zPlayer\zPlayer.exe' -Video 'D:\clips\movie.mp4' -Rounds 3 |
    Export-Csv -NoTypeInformation -Encoding UTF8 .\gpu.csv
```

- `NativeAtAllSamples` 为 True 表示在首次播放重启和随后三个落点都观测到 D3D11VA 及 D3D11 输出表面。加 `-RequireD3D11` 可在任一采样点不符合时终止。驱动是否发生内部复制还需要专门的 GPU 跟踪。
- `RestartMs` 计至首次播放重启事件，和人眼看到画面的时间有差异。三个方向列依次测量跳到 70%、20%、60% 的等待时间。对照 `MaxErrorMs` 与帧间隔，24 fps 一帧约 41.7 ms。
- `CpuSeconds` 和 `PeakMiB` 是整个测试进程的 CPU 时间和峰值工作集，包含启动和三次定位。不要把软件回退和硬解数据合在一起。每种设置用同一文件多测几轮，检查画面边缘、色彩和字幕后再决定是否启用。

### 8K 连续按键测试

[原始记录](benchmarks/keys-090.csv) · [按键脚本](../tests/seek.py)。在 Linux x64、Xvfb 和软件解码下，用同一段 H.264 视频交替运行 0.8.6（v086）与 0.9.0 候选（tune2）。每版四轮，每轮先连按右键五次，再连按左键两次，间隔 30 ms。以下中位数合并前进和后退各四次。CPU 时间是进程各线程累计时间。

| 8K 软解 | 0.8.6 | 0.9.0 候选 |
| --- | ---: | ---: |
| 最后一次按键后等待 | 3054 ms | 2964 ms |
| 每组按键消耗 CPU 时间 | 7.69 s | 7.13 s |
| 八组按键共发起精确定位 | 10 | 8 |
| 最大落点偏差 | 12 ms | 12 ms |

两版单次等待都曾超过 4 秒，样本少、波动大。短时间连按减少了多余的定位请求，仍然需要解码长关键帧间隔内的参考帧。这组测试无法推断 Windows 显卡加速的收益。

## 0.8.4 · 启动、快进快退和硬解验证

[首轮对照](https://github.com/zaxchou/zPlayer/actions/runs/52850644933) · [线程数实验](https://github.com/zaxchou/zPlayer/actions/runs/52851406350) · [最终对照](https://github.com/zaxchou/zPlayer/actions/runs/52852248552) · [Windows 脚本](../tests/compare_seek.py)

每轮在同一台 Windows Server 2025 虚拟机上交替测试 0.8.3 x64 和候选程序，使用同一个 libmpv。不同轮次的虚拟机性能有差异，仅比较同轮数据。各轮均为软件解码。首轮的两个版本在有声轨、无声轨两种样片上均为 341.5 ms。

第三轮曾在 4 个逻辑核的机器上将 8K 软解线程数从 4 减至 3。HEVC 精确定位时峰值工作集从 1707.9 降至 1576.1 MiB，但耗时从 1531 增至 1691 ms。Windows 最终保留 4 个线程。下表对应最终播放器代码 `372b523`。

1080p 启动从创建进程前计时，直到桌面上两个采样点显示测试图颜色，每版每个样片预热一次后各测六次取中位数。CPU 和内存在另一次测试中使用 8 秒无声轨视频，各测三次。

| 1080p | 0.8.3 | 0.8.4 |
| --- | ---: | ---: |
| 首帧，无声轨 | 315.0 ms | 309.5 ms |
| 首帧，静音 AAC | 307.5 ms | 316.0 ms |
| 播放 CPU 占整机 | 53.76% | 52.68% |
| 播放峰值工作集 | 122.3 MiB | 122.3 MiB |
| 静置 2 秒的进程 CPU 时间 | 0 ms | 0 ms |

下表均为 0.8.3 → 0.8.4。每组使用 2 秒视频，每版各启动三次，每次暂停后精确跳到 70%、20%、60%，对三次定位的中位数再取三轮中位数。启动和定位都计至 mpv 播放重启事件。进程 CPU 时间与峰值工作集包含启动及三次跳转，均取三轮中位数。

| 输入 | 启动事件 (ms) | 定位 (ms) | CPU 时间 (s) | 峰值工作集 (MiB) |
| --- | ---: | ---: | ---: | ---: |
| 4K H.264 | 260.4 → 251.64 | 266.99 → 203.66 | 2.516 → 2.5 | 259.8 → 258.2 |
| 8K H.264 | 310.63 → 333.5 | 778.44 → 790.81 | 9.328 → 9.438 | 925.5 → 921.0 |
| 4K HEVC 10 位 | 282.9 → 283.78 | 292.47 → 285.55 | 2.844 → 3.188 | 446.0 → 445.3 |
| 8K HEVC 10 位 | 473.73 → 496.99 | 964.26 → 951.46 | 10.969 → 10.688 | 1707.7 → 1706.6 |

以上波动包括虚拟机调度和采样误差。Windows 托管环境播放 4K、8K 动态样片会丢帧。实机 D3D11VA 的速度、CPU 和显存占用仍需单独测量。

### 连续按键

另在 Linux x64 的 Xvfb 1366 × 768 桌面上用 [seek.py](../tests/seek.py) 实际发送按键。软解 H.264，步长 3 秒、按键间隔 30 毫秒，4K 连按右键 11 次、左键 8 次，8K 分别为 5 次和 2 次。每版每个分辨率各测试两轮，合并前进、后退的 4 个样本取中位数。按键命令结束到目标重启事件的等待时间，4K 从 897 降至 685 ms，8K 两版均约 4034 ms。进程 CPU 时间中位数分别从 2.34 降至 1.84 秒、11.97 降至 10.08 秒。所有落点与最终请求的差异都在 15 ms 以内。长关键帧间隔下仍需解码参考帧。

另用 [HEVC 10 位样片](benchmarks/keys-hevc-084.csv) 做了一轮同样的按键测试，最大落点误差约 23.3 ms。8K 快进和快退的最终等待分别为 5795 和 5088 ms，旧版分别为 6892 和 6004 ms。单轮数据仅供排查。

[连续按键原始数据](benchmarks/keys-084.csv) · [整段播放原始数据](benchmarks/playback-084.csv)。表中 base 为 0.8.3，three 为第三轮候选，zplayer 为版本号更新后的 0.8.4。整段播放每个样片各一次，8K 两版都有丢帧，变化方向因编码而异，不能据此判断实时播放能力。

### Windows 实机复测

解压两份 x64 便携包。使用 Python 3 和同一份本地视频运行以下命令。按需换成显卡支持的编码和分辨率，可在末尾追加 `--zero-copy` 或 `--low-latency` 单独对比。默认测试 [fixtures.sh](../tests/fixtures.sh) 生成的四段 4K、8K 样片。

```powershell
python tests/compare_seek.py D:\clips D:\old\zPlayer.exe D:\new\zPlayer.exe --only hevc-3840x2160.mp4 --require-d3d11
```

`--require-d3d11` 要求首帧报告 D3D11 表面，首帧及三次定位后都报告 D3D11VA。软件回退会使本次测试失败。`hwdec_threads` 是硬解线程配置，不能用来证明硬解已生效。仍需单独观察画面边缘、字幕、色彩和实际 GPU 拷贝。

## 0.8.2 · Windows 窗口缩放与资源占用

[原生 Windows 测试 A](https://github.com/zaxchou/zPlayer/actions/runs/52840325046) · [测试 B](https://github.com/zaxchou/zPlayer/actions/runs/52840356814) · [测试脚本](../tests/display.ps1)

两轮分别使用 Windows Server 2025 托管环境，每轮用同一台 4 逻辑核虚拟机、同一份 libmpv，交替运行 0.8.1 发布包和 0.8.2 候选程序各 3 次。下表取每组中位数，同一轮内比较。

| 指标 | A · 0.8.1 | A · 0.8.2 | B · 0.8.1 | B · 0.8.2 |
| --- | ---: | ---: | ---: | ---: |
| 连续调整窗口的进程 CPU 时间 (ms) | 2765.62 | 1281.25 | 2218.75 | 1125.00 |
| 调整窗口时峰值工作集 (MiB) | 327.66 | 245.09 | 328.13 | 246.30 |
| 静置 2 秒的进程 CPU 时间 (ms) | 0 | 0 | 0 | 0 |
| 静置工作集 (MiB) | 262.50 | 207.04 | 262.89 | 206.71 |
| 静置私有内存 (MiB) | 152.98 | 99.65 | 152.77 | 98.11 |
| 播放 CPU 占整机比例 | 52.19% | 52.10% | 47.51% | 46.99% |
| 播放峰值工作集 (MiB) | 122.3 | 122.3 | 125.2 | 125.0 |

- **调整窗口**　每次启动后依次设置 8 种客户区尺寸，从 640×360 到 3840×2160，包括竖屏和超宽屏。系统桌面为 1024×768、96 DPI。测试在无边框窗口中让绘制区域延伸到屏幕外，并对照 Windows 客户区和播放器输出日志。CPU 时间为进程各线程累计用时，静置 2 秒内未测到增量。
- **视频播放**　另起进程，按默认窗口大小播放相同的 [8 秒 1080p30 H.264 无音轨样片](../.github/compare/video-only.mp4)。两版共 12 次播放，解码和输出丢帧计数均为 0。此次为软件解码，结果不代表 D3D11VA 实机表现。播放差异较小，主要收益在窗口缩放。
- **界面缩放**　在 Wine 下另测 Windows x64 程序，覆盖 100%、125%、150%、200%、250% 和 8 种窗口尺寸。比对输出日志、截图尺寸和打开文件按钮范围。可查看 [40 组截图](benchmarks/windows-dpi-082.png) 和 [逐项像素测量](benchmarks/windows-dpi-082.csv)。实体多显示器之间的动态切换仍需单独验证。

另见 [打包程序的 4K 与 8K 回归测试](https://github.com/zaxchou/zPlayer/actions/runs/52840325673/job/163573107133)。在该无硬解的虚拟机上，H.264 两种分辨率、默认和零拷贝请求两种模式共 12 次精确定位，记录的最大误差为 0 ms。播放 4K、8K 动态样片时存在输出丢帧。上表的 1080p 播放数据和无丢帧结论只适用于所列的对照片段。

## Windows x64

先在显卡驱动支持的本地短片上按 `I`。解码栏显示 `d3d11va` 时硬解正在工作。仅看到任务管理器中 GPU 的 3D 占用并不能确认硬解。还可以查看「性能 → GPU → Video Decode」曲线。源帧率来自容器，输出丢帧计数随播放更新。工作集包括映射到内存的库，显卡专用内存需另行查看。

在解压目录启动 PowerShell。将下面的文件路径换成同一组本地短片，测试时保持窗口大小、供电和显示器设置一致。每次会创建独立窗口，完整播放一遍并自动退出。样片较长时可先用 `--probe` 单独测启动。

```powershell
$videos = @('D:\Video\4K HEVC.mp4', 'D:\Video\8K.mp4')
foreach ($file in $videos) {
    $video = (Resolve-Path -LiteralPath $file -ErrorAction Stop).Path
    foreach ($mode in @('', '--software', '--zero-copy', '--low-latency')) {
        $log = New-TemporaryFile
        try {
            Write-Output "$video  $mode"
            $argsLine = "--measure $mode `"$video`""
            $p = Start-Process .\zPlayer.exe -ArgumentList $argsLine -PassThru -Wait -RedirectStandardOutput $log.FullName
            if ($p.ExitCode -ne 0) { Write-Warning "Exit $($p.ExitCode)" }
            Get-Content -LiteralPath $log.FullName
        } finally {
            Remove-Item -LiteralPath $log.FullName
        }
    }
}
```

- 第一组为默认路径。第二组同时切换到软件解码和 OpenGL 输出。第三组尝试从解码表面直接采样，驱动不兼容时请跳过。第四组将 D3D11 呈现队列深度限制为 1。核对起始和结束时的 `hwdec`、`hwdec_end`，以及解码像素格式 `pixel_format`。两次采样无法覆盖中途所有变化。`swapchain_depth` 是配置上限，实际显示延迟需要单独测量。支持情况取决于 GPU 型号、编码、位深、色度采样和分辨率。
- `--measure` 使用有时钟的空音频输出，保留视频窗口、界面与音频解码。请勿手动暂停、跳转或切换文件。用正常播放另行检查真实声卡、字幕同步和倍速。
- `restart_ms` 为从 Rust 主函数开始到首次收到 mpv 播放重启事件的毫秒数。它不含创建进程前的开销，也无法判断显示器何时亮起首帧。`--probe` 在该事件后退出并省略交互控件。`--probe --headless` 的视频输出与音频输出均为空，仅验证文件可解码。
- 将 `play_s` 与 `duration` 对照。即使丢帧数为零，若实际耗时显著长于片长，也未达到实时播放。`frames` 为估算总帧数，`vo_drop` 与 `decoder_drop` 分别为视频输出、解码器报告的丢帧。
- Windows 版在结束前通过系统 API 读取进程累计 `cpu_s` 和峰值工作集 `peak_working_set_mib`。前者为所有线程在用户态和内核态所用 CPU 秒数之和。取多次结果中位数，首次运行单列，并记录 CPU、GPU、驱动及操作系统版本。

在 Windows 0.8.0 及以上版本，`--measure` 从第一次播放重启到文件结束测量进程 CPU。`play_cpu_one_core_pct` 按单核计算，可超过 100%。`play_cpu_pct` 用前者除以进程可用的逻辑处理器数量 `logical_cpus`，与 I 面板口径一致。任务管理器的采样时间和频率折算可能不同。总计 `cpu_s` 仍包含启动开销。请使用同一台机器、同一段足够长的本地视频和相同窗口大小，并检查是否按时播完、是否丢帧。短片的启动耗时可能占很大比例。

## 精确定位和零拷贝

在上方 PowerShell 示例中将 `--measure` 替换为 `--measure-seek`，对同一段可定位的本地视频做对比。程序暂停播放后依次定位到时长的 70%、20%、60%。`seek_ms` 从提交时间点开始，计至 mpv 播放重启事件。用 `target_s`、`landed_s` 和 `error_ms` 核对落点，允许视频帧间隔造成的量化误差。`decoder` 记录每次落点的解码路径。Windows 的 `seek_cpu_total_s` 和峰值工作集包含进程启动。对长关键帧间隔视频，解码器仍需从可用参考帧开始解码。

两种测量模式都忽略已保存的零拷贝偏好。检查 `zero_copy_requested=true`、`surface=d3d11` 及 `hwdec=d3d11va`。第一个值只说明发出了请求，后两项确认当时的输出表面和硬解路径。若出现 `hwdec=no`，请将该次数据归入软件解码组。确认驱动有无内部拷贝还需要 GPU 跟踪，并应另行检查画面边缘、字幕和色彩。

## Linux 复现

环境为 Debian 13，Xeon Platinum 8573C，容器 CPU 配额相当于 4 核，libmpv.so.2.5.0，无可用 GPU。输出为 1366 × 768 独立 Xvfb 上的 X11 窗口。4K 和 8K 表示输入码流的完整分辨率，显示前缩小。数据不代表原生 Windows 硬解或全分辨率显示的性能。

使用下方 `tests/fixtures.sh` 默认的 6 秒样片，运行 `xvfb-run -a -s "-screen 0 1366x768x24" python3 tests/seek.py clips ./old ./new --rounds 4`。可加 `--codec hevc`。脚本在独立显示器中交替启动两个程序，暂停后按 3 秒步长连续前进、后退。`first_restart_ms` 从首次按键消息到第一次播放重启，可能是预览。`settle_ms` 从按键工具退出到日志出现目标位置，轮询间隔约 10 毫秒。`cpu_s` 包含落点后 200 毫秒的观察期。

需要 FFmpeg（libx264 和 10 位 libx265）、Xvfb、xauth、xdotool、libX11 和 Python psutil。首帧脚本会查找测试窗口并发送退出键，仅在独立空白虚拟屏幕中运行。

```sh
cargo build --release --locked
tests/smoke.sh
xvfb-run -a tests/resume.sh
tests/fixtures.sh /tmp/zplayer-fixtures
xvfb-run -a -s "-screen 0 1366x768x24" python3 tests/resolutions.py /tmp/zplayer-fixtures
xvfb-run -a -s "-screen 0 1366x768x24" python3 tests/first_frame.py
```

### 0.2 与 0.3 整段播放

[逐项原始数据](../tests/resolutions.csv)使用 6 秒动态测试图，含 AAC 静音轨。H.264 为 8 位 30 fps，HEVC 为 10 位 24 fps，每个版本每个样片测一次，先运行旧版，后运行新版。文件缓存和虚拟机调度会影响结果。每 25 毫秒读取进程 RSS 和 CPU 时间，短峰值可能遗漏。CPU 秒数包含启动。丢帧较多的记录不适合比较每帧成本。

要复测时，可在独立目录检出 0.2.0（本地提交 `c698e6c`），应用 [测量补丁](../tests/baseline.patch) 后构建。补丁仅加入相同的整段计时、空音频输出和 EOF 退出。将旧版和新版二进制路径依次追加到 `resolutions.py` 的样片目录之后。

### 0.2 与 0.3 屏幕首帧

[首帧原始数据](../tests/first_frame.txt)使用未打补丁的旧版。两版各启动 6 个新进程，每轮交换先后顺序。样片为 12 秒 1080p30 H.264 MP4，带静音 AAC、外挂中文 SRT 和虚拟 ALSA 设备。从启动进程前开始约每 4 ms 读取测试图特定位置的颜色，以首次检测到红色色带的时间为准。首帧出现 2.6 秒后采集 RSS，再测 3 秒 CPU，单核满载为 100%。未清空文件系统缓存。脚本末尾可依次传入两个二进制路径进行交替测试。

## Windows 程序的兼容性测试

[Wine 运行记录](../tests/wine.txt)与上方 Linux 数据分开保存。Wine 10 中的 D3D11 模拟输出曾出现局部黑屏。因此自动识别到 Wine 时使用 OpenGL 和软件解码。本机的 OpenGL 渲染器为 llvmpipe，所有着色器都在 CPU 上执行。`vo=gpu` 只是 mpv 的输出模块名称，`hwdec=no` 表示实际没有硬解。

先用原有缩放设置测试，再用双线性缩放测试，后者启用了调试日志。两次均为 Win64 程序、Xvfb、软件渲染、6 秒样片，每项单次。原缩放的 8K H.264 测试在约 40 秒时手动中止。1080p 输出丢帧由 147 降至 33。4K H.264 峰值工作集由 526 MiB 降至 402 MiB，输出丢帧由 126 增至 140。此环境不适合评估原生 Windows 的播放流畅度。

Windows 的 `--quality` 可恢复库默认缩放。比较画质时请使用同一场景，检查细线、远景、暗部以及移动时的锯齿。字幕由独立图层绘制。

## 0.4.0 预览版记录

在加入 F3 偏好设置前，对提交 `9e36958` 和 0.3.0 进行对照。使用上方相同的 Linux 环境。首帧记录中 v030 为旧版，target/release/zplayer 为新版。

- [六轮带资源采样的交替测试](benchmarks/first-frame-04.txt)中首帧中位数 303 → 345 ms，RSS 119.25 → 109.10 MiB。另一个较早的[线程策略试验](benchmarks/first-frame-04-trial.txt)也出现首帧回退。
- [各 20 次仅测首帧](benchmarks/startup-20.txt)沿用相同像素采样和交替顺序，检测到图案后直接退出，省略 RSS、CPU 采样。中位数 254 → 275 ms。
- [Linux 整段播放](benchmarks/resolutions-04.csv)使用五段 6 秒短片，每段一次。未附带字幕。丢帧结果会受系统负载影响。
- [Windows Server 2025 原始结果](benchmarks/windows-server-2025.txt)来自 [GitHub Actions](https://github.com/zaxchou/zPlayer/actions/runs/52734285359)。每段短片为 2 秒，先无窗口检查分辨率和音轨，再运行有窗口测试。所有样片均为软件解码。虚拟机没有验证实际 D3D11VA 加速，8K 两段视频分别需要 10.25 和 11.35 秒才能播完。

## 0.5.0 预览版记录

测试版本对应提交 `e4b68d8`。测试使用独立的配置目录。`--probe` 和 `--measure` 跳过个人设置、续播和历史写入，避免重复播放时从片中开始。

- [六轮交替启动](benchmarks/first-frame-05.txt)使用与 0.3 相同的带字幕 1080p 测试图和屏幕采样方法。`v030` 为 0.3.0，`target/release/zplayer` 为 0.5.0。该脚本关闭续播和音量记忆，只测从头播放。每轮启动一个新进程，保留文件系统缓存。
- [Linux 整段播放](benchmarks/resolutions-05.csv)使用相同的 5 个 6 秒样片，各播放一次。窗口缩小显示，未模拟硬件加速。
- [续播回归测试](../tests/resume.sh)使用单独的虚拟屏幕和配置目录，启用续播，将跳转设置为 3 秒，暂停后快进一次并退出，检查第二次打开的位置，播完后再打开验证从零开始。

### Windows 便携包交互检查

在 Wine 10 和独立的测试配置目录中运行 0.5.0 x64 便携包，复核以下行为。Windows 原生解码测试单独记录。

| 场景 | 观察结果 |
| --- | --- |
| 播放中切换两部不同的影片 | 分别记住 17.208 秒与 7 秒，回到第一部时从 17.208 秒继续 |
| 选择 English、浅色、10 秒跳转，关窗后重开 | 保留选项和音量，左右键按 10 秒跳转 |
| 显示底栏后连续快退、快进 | 底栏收起，标准版中文字幕回到底部 |
| 指定 1.5 倍速，打开带外挂字幕的 MP4 | 两个包都选中了字幕轨。缺少中文系统字体时仅标准版显示出中文字幕 |
| 连续注册两次再注销两次 | 注册 23 个扩展名，核对 MP4 和打开命令，注销后清除对应条目。实际默认应用需用户在 Windows 中确认 |

### Windows x64 原生构建

[GitHub Actions 构建 52737421697](https://github.com/zaxchou/zPlayer/actions/runs/52737421697)使用 Windows x64 MSVC 编译并解压标准包。五个样片均为 2 秒，每个样片先做无窗口解码检查，再完整运行一次窗口播放。12 项单元测试通过。所有窗口播放均报告 `vo=gpu hwdec=no`，采用软件解码。[原始日志摘录](benchmarks/windows-05.txt)保留了启动事件和进程 CPU 时间。

| 样片 | 实际播放时长 | 输出丢帧 / 估算帧数 | 峰值工作集 |
| --- | ---: | ---: | ---: |
| 1080p H.264 | 1.942 s | 23 / 60 | 112.7 MiB |
| 4K H.264 | 2.273 s | 48 / 60 | 280.4 MiB |
| 4K HEVC 10 位 | 2.838 s | 37 / 48 | 476.4 MiB |
| 8K H.264 | 13.919 s | 40 / 60 | 979.0 MiB |
| 8K HEVC 10 位 | 17.184 s | 27 / 48 | 1695.4 MiB |

虚拟机可完成播放，但输出丢帧明显。4K 和 8K 未达到实时播放要求，仍需在支持 D3D11VA 的实体显卡上复测。

## 0.6.0 测试记录

测试使用同一台四核配额 Linux 主机。0.5.0 的二进制标记为 v050，0.6.0 标记为 target/release/zplayer。各次均保留操作系统的文件缓存。

- [初轮](benchmarks/first-frame-06-trial.txt)的 1080p30 带字幕六轮交替测试，首帧中位数 326.5 → 310 ms，RSS 109.2 → 105.95 MiB，播放 CPU 34.85% → 36.65%。
- 新增空画面检查，直接播放视频且没有控件时，跳过向 libmpv 发送空的 OSD 覆盖层。[最终六轮](benchmarks/first-frame-06.txt)首帧 320 → 314.5 ms，RSS 109.1 → 102.65 MiB，播放 CPU 39.3% → 35.5%。CPU 在两轮的变化方向不一致。
- [首帧专项](benchmarks/startup-06.txt)沿用 first_frame.py 的像素判定和交替顺序，把循环次数改为 20，检测到画面后等待 120 ms 退出，省去资源采样。中位数 265 → 266 ms，差值小于采样间隔。
- [五组整段播放](benchmarks/resolutions-06.csv)使用同一批 6 秒样片，无字幕，软件解码，缩小显示，每个样片测一次。CPU 时间包含启动，真实硬件表现会受显卡、驱动和视频内容影响。
- [单文件拖放](benchmarks/drop-06.txt)在 X11 通过 Xdnd 发送本地文件 URI。交替拖入两段无声 MP4，再拖回第一段。首次从首页打开 163 ms，随后两次换片 96、83 ms。计时起点为 libmpv 收到文件类型，终点为播放重启事件。该小样本不含显示器呈现延迟。
- [拖动进度条](benchmarks/scrub-06.txt)使用 Wine 下的 Windows 版，播放暂停的 50 秒 24 fps 片段。拖到 67.647% 时画面先预览 31.25 秒的关键帧，松手后 72 ms 引擎定位至 33.833 秒，和目标位置的差距不足一帧。自动化回归见 [tests/resume.sh](../tests/resume.sh)。

### 0.6.0 · Windows Server 2025

[原生 MSVC 测试](https://github.com/zaxchou/zPlayer/actions/runs/52742220594)从标准 ZIP 提取播放器，分别验证无窗口解码与 2 秒窗口播放。[日志摘录](benchmarks/windows-06.txt)中五组样片均为 `hwdec=no`。以下首个事件代表 libmpv 首次报告播放重启，屏幕实际出画时间未测量。不同虚拟机的性能不可直接比较。

| 样片 | 引擎首个事件 | 播放时长 | 输出丢帧 / 估算帧数 | 峰值工作集 |
| --- | ---: | ---: | ---: | ---: |
| 1080p H.264 | 307 ms | 1.944 s | 14 / 60 | 105.3 MiB |
| 4K H.264 | 332 ms | 2.652 s | 43 / 60 | 272.7 MiB |
| 4K HEVC 10 位 | 426 ms | 3.243 s | 32 / 48 | 469.9 MiB |
| 8K H.264 | 545 ms | 14.368 s | 36 / 60 | 972.2 MiB |
| 8K HEVC 10 位 | 1095 ms | 14.485 s | 28 / 48 | 1688.5 MiB |

该虚拟机的 4K、8K 软解无法实时播放。需要实体显卡和对应驱动才能评价 Windows D3D11VA 性能。更新测试还检查了错误地址、摘要不符、版本错误、被占用的程序文件、回滚以及两种便携版的字体保留行为。

## 0.6.1 · 自动更新验证

[发布流水线](https://github.com/zaxchou/zPlayer/actions/runs/52743183227)在两台独立的 Windows Runner 上运行 0.6.1 内置更新器。测试用 0.5.0 作为版本比较的输入，在临时目录放置占位程序，使用只读权限从私有仓库获取正式版。实际的 0.5.0 程序没有更新入口，需要手动升级。

| 阶段 | 读取的 GitHub 最新正式版 | 验证 |
| --- | --- | --- |
| [发布前](https://github.com/zaxchou/zPlayer/actions/runs/52743183227/job/163241283244) | 0.6.0 | 下载、校验、安装、重启通过 |
| [发布后](https://github.com/zaxchou/zPlayer/actions/runs/52743183227/job/163242370893) | 0.6.1 | 下载、校验、安装、重启通过 |

测试核对了下载缓存、目标版本、替换后可执行文件和新进程启动日志。测试直接调用更新助手，跳过等待 60 秒和手动确认框。独立的 [Windows 脚本测试](../tests/update.ps1)覆盖了错误的下载地址、损坏文件、错误版本、程序被占用后的回滚和 Mini 字体保留策略。
