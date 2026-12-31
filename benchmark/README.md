# zPlayer Benchmark · 1.3.1-dev.1

独立的 Rust 测试工具，适配 zPlayer v1.3.0。此开发版提供 Windows 文件选择框和控制台菜单。无需安装 Rust、Python、PowerShell 脚本或额外解码器。播放器仍使用自己的 libmpv。工具本身没有联网、写入播放器偏好或上传报告的功能。

## Windows 快速开始

1. 下载并完整解压 [官方 Windows x64 便携版](https://github.com/zaxchou/zPlayer/releases/download/v1.3.0/zPlayer-1.3.0-Windows-x64-portable.zip)。保留同一目录中的 zPlayer.exe 与 libmpv-2.dll。用 [官方 SHA256SUMS.txt](https://github.com/zaxchou/zPlayer/releases/download/v1.3.0/SHA256SUMS.txt) 核对。
2. 解压 Benchmark 到自己的目录，双击 zplayer-benchmark.exe。选择可信的官方 zPlayer.exe，再选本地测试视频。也可将工具放在可信的便携版目录中，省去第一个选择框。仅使用可信程序和本地视频，勿选择网络播放列表。
3. 首次建议选 2，对同一个 8K HEVC Main 10 片段对比默认和省显存模式。每档三轮，第二轮逆序。请让播放窗口正常显示，测试时不要操作窗口。
4. 完成后自动打开本地报告目录。若没有弹出，请在文件资源管理器的 %LOCALAPPDATA% 下找 zPlayer-report- 开头的新目录。report.md 便于阅读，runs.csv 包含每轮原始耗时，报告不写入视频路径。分享前请复核其中的硬件信息。

菜单 1 测默认定位，2 测 Default 和 Lean，3 测六种定位配置，4 测默认播放，5 测六种播放配置。播放会运行到文件末尾，仅用于短片。各子进程测量上限 210 秒，探测上限 60 秒。每次运行都会打开多个播放器进程，逐一完成。可在测试开始前取消选片，或在菜单输入 Q 退出。意外中断后请确认播放器已退出，已完成的轮次保存在报告中。

## 命令行

以下示例在工具、播放器及 DLL 所在目录执行，替换样片路径。输出目录必须是新的，避免覆盖旧报告。

```powershell
.\zplayer-benchmark.exe --mode seek --profiles memory --rounds 3 --out hevc8k-seek D:\clips\hevc-7680x4320.mp4
.\zplayer-benchmark.exe --mode seek --profiles default --rounds 3 --out avc8k-seek D:\clips\avc-7680x4320.mp4
.\zplayer-benchmark.exe --mode play --profiles all --rounds 3 --out hevc8k-play D:\clips\hevc8k-8s.mp4
```

使用 --player 指定其他位置的播放器。--mode both 先测定位，再独立测播放。--profiles all 运行 Default、Direct、LowLatency、DirectLowLatency、Lean、DirectLean 六档。默认 seek、default、3 轮，支持 1 至 10 轮。软解回退时只需要默认档。Linux 仅支持命令行的 default，需提供显示环境和可运行的 zplayer。

## 如何解读结果

- --probe --headless 用于探测画面尺寸。此阶段主动关闭硬解，不参与路径判断。
- --measure-seek 在暂停后跳转 70%、20%、60%。先取单进程三次的中位数，再取跨轮中位数。每轮保留三次耗时、最大偏差、内部重启时间、进程 CPU 总秒数及峰值工作集。
- --measure 单独运行到结尾，报告播放 CPU 占整机比例、播放时长与两类丢帧。首次重启事件不代表可见首帧。缺失计数器留空。工作集以 MiB 为单位，不能当作专用显存。
- Windows 记录系统枚举的显示设备和可能取得的驱动版本，不推断当前渲染卡。定位检查首次与三个落点，播放检查起止点。路径变化单列为 changed，direct-request 只表示已请求直接采样。零拷贝仍需 GPU 跟踪。只对照同机、同文件、同路径的结果。
- 异常轮次写入报告，工具返回非零退出码。检查 status 列中的 drops、check-path、error-over-40ms 和错误原因。超时或缺少定位数据的轮次不计入中位数。40 ms 用于延续旧版样片检查，不是所有帧率的精度目标。
- 当前尚未检测可见首帧、活动适配器、显存或 GPU 负载。定位对照只能测出 Lean 对时间与工作集的影响。复核显存还需 [外部按进程采样](https://github.com/zaxchou/zPlayer/blob/v1.3.0/tools/Measure-VideoMemory.ps1)。后续计划见 [路线图](../docs/roadmap-1.4.md)。

## 复现与开发

[实机基线和样片摘要](https://github.com/zaxchou/zPlayer/tree/5b90c3f69cdd1c75a2095ae63c4763796e6f82d5/results/1.3.0/windows-x64/2026-12-31)保存在 benchmarks。正式对比固定机器、libmpv、驱动、电源、显示器、缩放、窗口与样片。定位用 2 秒片段，播放用去音轨重复封装至 8 秒的片段。自选视频可以用于诊断，请单独记录编码、帧率、样片哈希和运行设置。

在 benchmark 目录中独立构建，不改变播放器的 Cargo 清单。

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
```

Windows x64 开发包使用 GNU 交叉编译目标 x86_64-pc-windows-gnu，未签名。源代码采用 AGPL-3.0-only。Windows 依赖许可随开发包提供。
