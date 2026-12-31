# zPlayer 实机测试交接

## 1.4.0 云端对照

[Windows 逐次记录与报告](https://github.com/zaxchou/zPlayer/blob/benchmarks/results/1.4.0/windows-x64/2026-12-31/README.md) · [Linux 解码线程实验](https://github.com/zaxchou/zPlayer/blob/benchmarks/results/1.4.0/linux-x64/2026-12-31/README.md) · [源码 91a00d7](https://github.com/zaxchou/zPlayer/commit/91a00d73e5e1f5b3f09186224f9587294872fffb)

两台 Windows Server 2025 虚拟机上，1.3.0 → 1.4.0 的 1080p 无音轨预热启动中位数分别为 396 → 241 ms、373 → 227 ms。空着色器目录下分别为 389.5 → 405 ms、371 → 371 ms。两组均为软件解码，不能和下面的实体显卡测试横向计算收益。

## 1.3.0 实体 GPU 基线

**当前实体机基线为 [v1.3.0](https://github.com/zaxchou/zPlayer/releases/tag/v1.3.0) · Windows x64 · 2026-12-31**

[完整测量报告和 CSV](https://github.com/zaxchou/zPlayer/blob/benchmarks/results/1.3.0/windows-x64/2026-12-31/README.md) · [报告纯文本](https://raw.githubusercontent.com/zaxchou/zPlayer/benchmarks/results/1.3.0/windows-x64/2026-12-31/README.md)

本分支保存性能数据。开发请基于 [main](https://github.com/zaxchou/zPlayer/tree/main)，测试对象为正式版 927b0f8。记录阶段尚未实施 1.3.1。以下为实体机的观测，不能与 [云端虚拟机记录](https://github.com/zaxchou/zPlayer/blob/v1.3.0/docs/benchmarks/1.3.0.md) 直接计算版本收益。

## 实机结论

Windows 11，i7-11700K，32 GiB，RTX 3070 8 GiB（621.47）为默认 GPU，另核验 Intel UHD 750（31.0.101.3616）。两张卡都在 8K HEVC 10 位样片上保持 D3D11VA/P010，在 8K H.264 样片上回退到软件解码。下列性能结果使用默认 GPU。

| 8K HEVC 24 fps | 专用显存 MiB | 播放 CPU | 定位 ms |
|---|---:|---:|---:|
| 默认 | 2802.1 | 0.11% | 180.93 |
| 直接采样请求 | 2706.9 | 0.77% | 180.50 |
| 省显存 | 2506.1 | 0.05% | 172.43 |
| 两者组合 | 2402.3 | 0.35% | 172.50 |

- 省显存模式固定表面池由 24 张降到 21 张，专用显存少约 296 MiB。单独请求直接采样只减少约 95 MiB，CPU 波动明显。尚未通过 GPU 跟踪验证驱动内部复制，暂不建议改变默认配置。
- 8K AVC 软解的播放峰值工作集为 1479.8 MiB，精确定位为 403.67 ms。正式 4K/8K 定位共 171 个落点，最大偏差 16.67 ms。定位用 2 秒样片，播放用重复封装的 8 秒样片，长 GOP、8K60、HDR 和长期稳定性待测。
- 1080p 可见首帧中位数和 P90 分别为无音轨 437.5 / 474 ms、静音 AAC 459 / 492 ms。每组预热一次、测 12 次。首帧以窗口两个像素出现目标颜色为准，与 mpv 重启事件分开统计。

## 后续协作建议

1.4.0 优先优化打开速度。实体机下一次复测请将空缓存和预热分开，检查 D3D11VA/P010、画质、持续播放丢帧和长 GOP 定位。高核心数 CPU 的 8K H.264 回退增加默认档和省显存档对照。独立 Benchmark 保留开发版。

1. 云端可先复用现有 `--probe`、`--measure`、`--measure-seek`，验证输出解析、软解回退分类、缺失计数器与 Markdown/CSV 导出。参考 [测量说明](https://github.com/zaxchou/zPlayer/blob/main/docs/benchmark.md)、[路线图](https://github.com/zaxchou/zPlayer/blob/main/docs/roadmap.md) 和 [历史改动](https://github.com/zaxchou/zPlayer/blob/main/CHANGELOG.md)。
2. 候选版交回提交号、Windows x64 构建及哈希、复测命令和未验证项。在实体机上使用相同 libmpv、样片、窗口与电源设置，交替测正式版和候选版。
3. 新结果按版本、平台、日期存入独立目录，再更新本页。保留旧记录以便复核。核对版本和日期后再引用数字。

## 读取方法

固定入口为 https://raw.githubusercontent.com/zaxchou/zPlayer/benchmarks/LATEST.md 。已有仓库的云端环境可直接读取分支，无需切换当前工作区。

```sh
git fetch origin refs/heads/benchmarks
git show FETCH_HEAD:LATEST.md
```
