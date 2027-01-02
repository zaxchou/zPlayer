# zPlayer Dev40 RC1 · Windows 实体 GPU 复测交接

## 本轮目标

在 Windows 本机复核 Dev40 RC1，独立判断是否存在性能或稳定性退步。完成后将脱敏结果交给云端 Codex。**只测试，不开发，不发布。** 本轮唯一允许的写入远端操作是新建后文指定的结果分支并提交本次脱敏结果。不得推送 main、benchmarks、任何既有分支、tag、PR 或 Release，不触发更新。

套件独立于开发主线。Dev37 对应云端 aa3ab01，Dev40 目录对应审查修复后的 RC1 33cf486。两者都是未签名的内部测试构建，使用同一个 libmpv。Dev40 本机原版 09c2bc8 是另一份程序，不在本套件内。源码与许可在两份程序旁的 source.zip、licenses.zip，解压源码时使用另一个空目录。源码包不含完整 Git 历史，无需从 main 重新构建来替代套件。

## 下载与执行

1. 用短路径、全新临时目录，运行 README 所列浅克隆命令，核对提示词指定的完整提交号。用 PowerShell 的 Get-FileHash 核对 payload.sha256 本身，再审阅脚本。校验失败立即停止，不执行未知程序。不要修改全局执行策略，不需要管理员权限。
2. 仅在本机交互式桌面进行，保持电源、驱动、显示器、缩放和刷新率一致。记录是否远程桌面及背景负载。若发现用户正在用 zPlayer，不要结束用户进程。优先等空闲或报告阻塞。禁止覆盖正式安装、改动用户配置、驱动、文件关联或系统设置。手工测试和自编程序也应使用独立的 APPDATA、LOCALAPPDATA 和测试目录。不要干扰用户输入，屏幕检测只在测试窗口可见且未遮挡时采样，避免保存私人画面。
3. 在分支根目录运行以下命令，每步检查退出码。策略允许时也可用 pwsh。脚本只在本地写结果。先跑内置测试，再继续后续专项。

```powershell
powershell.exe -NoProfile -File .\Run-GPU.ps1 -CheckOnly
if ($LASTEXITCODE -ne 0) { throw 'Checksum failed' }
powershell.exe -NoProfile -File .\Run-GPU.ps1 -Rounds 3
$testExit = $LASTEXITCODE
```

4. 查看 Results-* 文件夹中的 runs.csv、summary.csv、gpu.csv（若可用）、status.txt 和 system.json。退出码 2 表示有失败行，保留这些行再诊断。不要只交成功记录。第 0 轮的预热及计数器采样单列。内置测试只测内部计时、播放、定位和资源，不能代替真实可见首帧、拖动、长时压力或关窗竞态。缺失数据记为未测，绝不填零。快速连开默认关闭。

## 请本机 Codex 继续完成

1. **直接回归**　若保留本机 Dev40 09c2bc8，请使用原始测试脚本和同一 DLL，对照本次 Dev40 RC1，优先做此对照。另从源码用原本机工具链构建不开 dev-preview 的 release，在临时 APPDATA、LOCALAPPDATA 下复核。勿以 Dev37→RC 的差值代替 Dev40→RC。
2. **真实首帧**　分别测 1080p AVC、4K 和 8K HEVC。区分首次、预热、同进程重开。每档各轮换至少 10 次，报告中位数、P95、样本量、屏幕检测间隔与失败数。记录屏幕可见帧、进程 restart 和 D3D11 初始化三种时间。首次启动的屏幕结果若较原 Dev40 连续两组慢 5% 以上，先定位原因。
3. **定位**　原生 D3D11VA、强制软件、解码切换。普通及长 GOP 暂停拖动，停稳 0/150/400/850 ms，各重复 5 次。覆盖连续相同目标、解码中反向、节流末端、切片、最小化、缩放、退出续播。保存实际时间、目标、最后显示 PTS、命令次数、松手后等待和总等待。不能吞掉最后一次输入，误差超过一帧单独排查。8K 软件解码在暂停时对敲方向键，记下两次到达间隔和 88 ms 合并窗口。
4. **显存与持续压力**　24/30/60 fps、8/10 bit、低帧率 1.25/1.5 倍、60 fps 半速、未知元数据、4K→8K→1080p。核对默认/低延迟/省显存的合格 HEVC 为 4/3/2 个额外表面，显式省显存模式对其他文件另有 5 帧全局上限。核对质量模式、旧 DLL 拒绝线程选项和软件回退。播放真实长片至少 30 分钟，做 100 次跳转及 30 次换片，监控专用及共享显存、进程私有字节、工作集、CPU、掉帧和设备重置。direct-request 只说明请求，需另证零拷贝。
5. **关窗**　普通关闭、Q、全屏、软解、截图任务和系统退出应直接退出。用 `.\Dev40\zPlayer\zPlayer.exe --quick-reopen .\clips\hevc-7680x4320.mp4` 首次启动，之后用同一路径不带选项打开下一段。在 stop 期间、空闲后、临近 4 秒、超时后分别试，连发两次、文件已删除、路径含中文、旧文件可独占打开。检查卸载、前台焦点、进度、窗口数量、无漏播、无隐藏残留或忙轮询。卸载未完成时允许新进程接管。
6. **发布验证**　Windows x64 MSVC 全量 CI、Windows PowerShell 5.1、空白隔离环境安装卸载和 1.4.4 原包升级回滚，必要时补其他厂商显卡。仅在一次性环境运行系统关联和安装测试。不要触碰主机的安装目录或修改现有用户配置。

请给出具体失败档位、复现步骤及 CSV/JSONL。首帧回退、错帧、丢文件、卡死、设备重置、持续内存增长或升级失败，均先暂缓。5% 等阈值是本轮建议的调查线，不能替代人工观察。

第 6 项仅允许在已有、可丢弃的独立测试环境离线验证。不得在个人主系统安装或卸载，不启动 GitHub 工作流。若无原版、旧脚本、长片、其他显卡或隔离环境，注明缺口，继续可执行项目。不得将模拟结果或进程内部的 restart_ms 当作屏幕首帧。真实片源仅用本机明确可用于测试的素材，报告用匿名样本编号。

## 把结果交回云端

仓库是公开的。只在独立空目录建立结果 Git 仓库，不能从套件分支派生，不能重用用户工作区。优先使用新分支 handoff/dev40-rc1-results。若已存在，追加 UTC 时间戳（如 -20270102T120000Z），不要覆盖。只提交下列明确审阅过的文件。

- 根目录 HANDOFF.md，中文结论、套件完整 SHA 和两个 EXE 的 SHA-256、系统版本与 CPU/GPU 型号、驱动、内存、测试条件、样本数、失败数、P50/P95、差异、误差、复现步骤、未测项、发布建议，附相对数据链接。注明每项基线，清楚区分观测、推测和建议。
- data/ 内按白名单保留脱敏后的 CSV 或 JSONL。拆开可见首帧、进程内部、同进程复用、拖动、跳转、GPU 及长测结果。每个原始试次保留状态及匿名编号。可另附 SHA256SUMS.txt。
- 不提交 Results ZIP、未筛选的 system.json、完整日志、内存转储、屏幕截图、媒体、配置、二进制或测试套件。删掉用户名、计算机名、绝对路径、序列号、设备唯一标识、账号、私有文件名、令牌等。检查 Git 作者信息并使用已配置的 GitHub 隐私邮箱或本人 GitHub noreply 地址。检查 git diff --cached 的全部内容，无法确认隐私安全时保留本地，说明阻塞。

核对当前 GitHub 账号有写入权限。以下是结果目录里的操作示例。只暂存实际存在且逐项审阅过的文件，按需调整 CSV 清单。远端分支须为新建，禁止强推或自动合并。

```powershell
$repo = 'https://github.com/zaxchou/zPlayer.git'
$branch = 'handoff/dev40-rc1-results'
$exists = git ls-remote --heads $repo "refs/heads/$branch"
if ($LASTEXITCODE -ne 0) { throw 'Remote unavailable' }
if ($exists) { $branch += '-' + [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssZ') }
git init -b $branch
git remote add origin $repo
git add -- HANDOFF.md data/runs.csv data/summary.csv
git diff --cached --stat
git diff --cached
```

人工审阅暂存区无隐私泄露后再执行

```powershell
git commit -m "Return sanitized zPlayer Dev40 RC1 GPU results"
if ($LASTEXITCODE -ne 0) { throw 'Commit failed' }
git push origin "HEAD:refs/heads/$branch"
if ($LASTEXITCODE -ne 0) { throw 'Push failed' }
$sha = git rev-parse HEAD
$ref = git ls-remote --heads origin "refs/heads/$branch"
if (!$ref -or ($ref -split '\s+')[0] -ne $sha) { throw 'Verify failed' }
```

验证 GitHub 上 HANDOFF.md 和所有相对链接可读。最后给用户一行可直接复制给云端 Codex 的消息，填入真实分支名和提交号。

> Windows 实体 GPU 复测已完成。请读取 https://github.com/zaxchou/zPlayer/blob/完整提交号/HANDOFF.md 以及所链接数据，结果分支为实际分支名。独立复核结果、定位回归并给出下一步建议。未经确认不发布。

没有写权限或网络不可用时，不要请求用户粘贴令牌。保留脱敏交接目录，返回本地路径与具体阻塞，不能声称已推送。
