# zPlayer Dev40 · 云端代码复审与发布准备

2027-01-02（本机日期） · 写给没有上文的接手会话。先恢复实际测试过的代码，再独立复审、修复、验证，交付候选版本及发布判断。**本次只准备发布，未经维护者确认不推主线、不打标签、不上传发行物、不触发发布或更新。**

## 项目与任务

维护者 zaxchou，仓库 [zaxchou/zPlayer](https://github.com/zaxchou/zPlayer)。产品强调快、小、美，保持 Rust、libmpv、Fluent UI、系统字体、深浅主题和低资源。当前工作集中在 Windows 播放器。保留原仓库其他平台、翻译、发布脚本和历史。此分支 `handoff/dev40` 是按维护者授权公开的补丁和脱敏证据，根目录源代码继承自公开 main。**不要直接在这个分支编译 Dev40 或将此分支合入 main。**

## 最近完成的工作

- Dev40 在暂停高分辨率硬解拖动停稳后提前精确定位，复用松手时相同请求，细分 HEVC 额外缓冲。说明见应用补丁后的 `docs/dev40.md`。
- Dev39 增加可选 `--quick-reopen` 和暂停相同目标合并。普通关闭立即退出，快速连开在符合条件时隐藏并最多等待约 4 秒。见 `docs/dev39.md`。
- Dev38 调整低帧率 UHD HEVC 硬解队列和拖动预览节流。见 `docs/dev38.md`。
- 未采用长期后台驻留、强制堆整理、默认强制零拷贝和只留 1 个额外缓冲的方案。前两项资源代价或收益不理想，后两项缺少跨驱动稳定性证据。

## 当前状态与还原方法

交接时公开 main 为 `03c53ca1d8706a8d4f41ac195bbbb5213f332609`，已有 `v1.4.4` 标签。公开 main 与内测包的 Cargo 版本同为 1.4.4，源码不同。GPU Kit 指向原云端 Dev37 `aa3ab01`，交接时公开 GitHub 未解析到它。本地导入的是套件所附 source.zip，其中可能没有原开发仓库的 CI、其他语言文档或分支历史。下表是本地独立历史，提交未推送，不能用这些短哈希在 GitHub 直接 checkout。本机工作树干净。

|阶段|本地提交|套件范围内的 Git tree|
|---|---|---|
|Dev37 导入|ac96fb7|c5b0f0c5bf2ead22563d179b40328d3d1a49170c|
|Dev38|9702bd2|47d3f872082ed60d289da45dada67c96de2bb68c|
|Dev39|439aba7|36c418651c8e4b29f5719f11ee6b877768c7cd9a|
|Dev40|09c2bc8|d0b90c6c0d411ec163b307a2a20d021cd3fbfbb6|

在**原云端开发仓库**执行以下 Bash 命令。先读工作区说明、`git status -sb`、历史、现有开发分支、发布流程和标签。新建临时目录读取交接资料，保留当前工作区和用户改动。

```bash
set -euo pipefail
T=$(mktemp -d)
git fetch --no-tags https://github.com/zaxchou/zPlayer.git refs/heads/handoff/dev40
H=$(git rev-parse FETCH_HEAD)
git archive "$H" HANDOFF.md review/dev40 | tar -x -C "$T"
D="$T/review/dev40"
(cd "$T" && sha256sum --quiet -c review/dev40/SHA256SUMS)
git log --all --oneline --grep='Dev37' -i -n 12
git rev-parse --verify 'aa3ab01^{commit}' || echo "请查找原云端 Dev37 或 GPU Kit 源码包" || echo "请查找原云端 Dev37 或 GPU Kit 源码包"
```

优先找回原云端 Dev37。也可从原有 `zPlayer-Dev37-GPU-Kit.zip` 内的 `Dev37/zPlayer/source.zip` 还原到独立空目录，该源码包 SHA-256 为 `4df80e944693d9b2f0ace111beb49c0984315c22f6a6778c7b25fe11da59bf3e`。如从源码包恢复，先在空目录初始化 Git 并提交该基线，再从该提交执行下列步骤。原仓库若有更新工作，先在独立 worktree 复核，再把经过审查的改动移植到真实开发分支。若基线缺失，先做补丁及证据审查并说明缺口，不要凭空补齐 Dev37，或把公开 main 当作该基线。

```bash
# 在有 Dev37 的仓库执行，沿用上方 T 和 D。若在新 shell，先重新设置这两个绝对路径。
BASE=aa3ab01  # 从套件恢复时改为新建的本地基线提交
git -c core.autocrlf=false worktree add --detach "$T/rc" "$BASE"
cd "$T/rc"
sha256sum --quiet -c "$D/Dev37.sha256"
for p in "$D"/0[123]-*.patch; do
  git -c core.autocrlf=false apply --index --check "$p"
  git -c core.autocrlf=false apply --index "$p"
done
git diff --cached --check
git diff --cached --stat
sha256sum --quiet -c "$D/Dev40.sha256"
```

核对正常时应为 12 个文件，新增 561 行、删除 54 行。已在本机从 138 个基线文件逐步重放，最终 141 个文件均匹配。清单按 Git 原始字节生成，Windows 打包目录可能为 CRLF，建议在 Linux 用 LF 检查。云端多出的文件应完整保留，完整仓库的 tree 可以不同。遇到差异逐项核实，禁止强制覆盖。若已有 Dev40，直接校验终点，避免重复应用。创建本地审查分支并保留还原点，再将审查修复单独提交。

## 关键文件与审查重点

|位置|优先检查|
|---|---|
|`src/main.rs`、`src/seek.rs`|停稳 150 ms 的一次性计时、节流期间的最后位置、跳转中松手、反向拖动、切片、软解回退、暂停切换、窗口缩放与最小化。检查过期事件、误吞请求和空转 CPU，验证帧时间戳。|
|`src/platform/instance.rs`、`src/platform.rs`、`src/mpv.rs`、`src/input.conf`|区分关闭、Q 和系统退出。核查 stop 与新文件到达的先后顺序、多请求和超时边界、单实例转发、播放记录、文件锁、隐藏窗口资源及失败恢复。|
|`src/playback.rs`|确认只在适用硬解路径调整额外帧。检查分辨率、源帧率、有效帧率、倍速、切换文件、未知元数据、画质优先、软件解码、旧 DLL 选项失败以及低延迟和省显存组合。|
|`src/ui/about.rs`、`src/strings.tsv`、`Cargo.toml`、`build.rs`|检查正式版与内测版展示、语言、配置隔离、更新通道和特性开关。留意声明 Rust 1.85 与代码中 let 链等语法的实际兼容性。|
|`tools/package.py`、`tests/package_source.py`、原仓库发布流程|检查 source.zip 文件清单、许可、所有支持架构、安装升级、版本信息和回滚。确认文件不夹带测试配置、样片、日志或交接资料。|

### 性能证据

从 [Dev40 报告](review/dev40/Dev40/REPORT.md) 开始，再读 [Dev39](review/dev40/Dev39/REPORT.md) 和 [Dev38](review/dev40/Dev38/REPORT.md)。各目录附 summary.csv、qa.txt 和 build.json。报告中引用的原始完整归档保留在本机，公开分支只放选定数据。Dev40 的 JSONL 去除了完整日志和事件原文，engine.csv 去掉进程实例、适配器标识和绝对时间。补丁统一位于 `review/dev40/`。

- `scrubs.jsonl` 的 after 是松手后的剩余等待，offset 是相对松手的有符号时间。8K 暂停拖动停稳 400 ms，三次中位数为 486 → 242 ms。立即松手 475 → 485 ms，独立长 GOP 精确定位仍约 490 ms。提前完成不等于零解码时间。
- `cold.jsonl` 和 `reopen.jsonl` 是屏幕检测，`probes.jsonl` 是进程内部。约 200 ms 的 D3D11 初始化仍在。不得把连开数据写成首次启动，不能用 restart 代替桌面可见帧。
- `gpu-summary.csv` 和 `engine.csv` 按进程采样。8K 默认和省显存分别少约 96 和 287 MiB 专用显存。单机 RTX 3070、短合成片，不推断其他显卡或真实长片。direct-request 仅表明请求路径，掉帧计数为零不能证明所有帧上屏。不要宣称所有视频零延迟或已解决冷启动。

## 待决定事项

无须为常规检查反复询问。先调查已有标签、原开发分支和发布规范，提出版本号、平台范围、仍需实机复核的项目及发布建议。最终请维护者确认是否发布、目标版本和平台，保留快速连开默认关闭，除非另有决定。

## 环境、验证与交付

- 本地测试为 Windows 11 x64、Rust 1.101.0 GNU、RTX 3070 和同一 libmpv。Dev40 两种构建各通过 256 项、各默认忽略 31 项，另跑了 2 项 libmpv 测试。不要把历史通过数当成本轮验证结果。先核查当前工具链和仓库 CI。
- 在隔离配置下按平台执行下列基础检查。另按原仓库运行 Windows 构建、兼容性、打包及更新测试。对跨平台 cfg 单独检查。不能执行的项目注明原因和复测步骤，云端无实体 GPU 时不要给出新的 GPU 测试结论。

```bash
cargo fmt --check
cargo test --locked
cargo test --locked --features dev-preview
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --features dev-preview -- -D warnings
cargo build --locked --release
cargo build --locked --release --features dev-preview
python3 tests/package_source.py
```

- 输出按严重度排序的发现、文件行号、复现条件和影响。先保存独立审查结论，再最小化修复明确问题、添加回归测试，列出实际执行的命令和结果。区分新引入问题和原有问题。提供修复 diff、候选版本号、更新日志草稿、剩余风险、Windows 复测清单及发布或暂缓的建议。设备复用、帧池、渲染或定位代码若改动，发版前回本机复测。
- 正式构建不启用 dev-preview。避免覆盖原有 1.4.4 发行物，先核对更新源、安装包、免安装包、授权文件与校验值。不要把本机未签名内测包直接发布。

## 可选技能

本机有 `open-code-review` 和 `handoff`，云端未必安装。优先遵循原开发仓库的审查说明，缺少技能时直接按上述步骤进行。

## 协作偏好

使用中文。维护者希望自主完成复审和验证，少做跨窗口文件转移。保留原始证据，说明收益和代价。不要改动无关文件、正式版配置、系统关联或驱动。

