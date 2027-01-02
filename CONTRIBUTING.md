# 参与 zPlayer

请先阅读[构建说明](README.md#源码构建)。报告播放问题时，请写明程序版本、操作系统、显卡驱动、编码、位深、帧率和可复现步骤。按 **I** 可查看实际解码方式及输出丢帧。请移除日志中的用户名、文件路径和私人内容，仅分享有权分发的样片。

## 提交前验证

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Linux 上用 `tests/smoke.sh` 验证中文路径、音频、字幕、倍速和损坏文件。在装有 Xvfb、xauth 和 xdotool 的环境运行 `xvfb-run -a tests/resume.sh`，检查跳转、退出后续播及片尾重开。用 `xvfb-run -a tests/playlist.sh` 检查自动连播、追加、排序、移除和 M3U8 保存重开。Windows 改动请测试双击换片、退出、暂停重播、F2 注册与移除、F3 键盘控制和 F4 设置持久化。确认默认应用需要用户手动在系统设置中操作。

## 性能数据

按照[测量指南](docs/benchmark.md)固定文件、输出窗口大小和电源模式。说明是新进程首帧、引擎启动事件还是同一窗口的换片耗时。请同时记录实际播放时长、输出丢帧、解码丢帧、进程 CPU 时间及峰值内存。保留明显的回退数据，记录切换缩放算法带来的画质差异。

## 设计约定

保持 UI 事件驱动。新增持续采样功能时说明何时停用。可点击控件的绘制区域和命中区域应共享坐标，检查 660 和 880 两个布局边界。中文文案变更后检查便携字体是否含有所需字形。Rust 和 C 交界处需要说明数据所有权与有效期。

提交的代码应可按仓库中 [AGPL-3.0](LICENSE) 条款分发。新增第三方依赖时请附原始来源和许可证，更新打包脚本并检查随包声明。

## Stable release checklist

1. Update Cargo.toml and Cargo.lock, append the version to `.github/check-roadmap.py` and record the three reviews in `docs/roadmap.md`. Pin the previous portable ZIP checksum in `tests/update.ps1`.
2. Edit `src/changes.tsv`. Its first row is the current and preceding version. Each remaining row is a locale, title and concrete change relative to that prior tag. Include migration, defaults, platform limits and privacy implications when relevant. Run `python3 .github/notes.py` with Python 3.11+ to refresh GitHub notes, CHANGELOG and Windows versions. Review the generated diff and commit it with the code.
3. On main, **Build and test** produces the only release binaries. **Publish zPlayer** accepts the version and defaults to preview. For an approved stable release disable preview. It waits for the same SHA, checks the previous public version, verifies draft asset digests, publishes, then tests the live updater. If artifacts expired, run **Build and test** on main again. Inspect any failed draft before retrying.
4. Verify all public downloads and update the 13 README tables only after the files exist. Include both macOS DMGs. All platforms use the same SHA256SUMS.txt. See [macOS build instructions](macos/README.md) for mounted image tests.
