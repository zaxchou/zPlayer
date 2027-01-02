# zPlayer 国内下载镜像

[镜像发布页](https://gitee.com/zaxchou/z-player/releases) · [GitHub 正式版](https://github.com/zaxchou/zPlayer/releases/latest) · [同步任务](https://github.com/zaxchou/zPlayer/actions/workflows/gitee.yml)

## 下载

选择已完成校验的正式版，跳过标有「镜像正在同步」的预发布。选择带有平台名的附件。Gitee 自动生成的源码 ZIP 和 tar.gz 仅包含镜像仓库说明，完整源码请查看 GitHub 对应的版本标签。下载后可使用 PowerShell 的 `Get-FileHash 文件名 -Algorithm SHA256` 核对同版 `SHA256SUMS.txt`。能访问 GitHub 时优先用原始发布页的校验清单。

1.5.2 已发布的客户端仍只通过 GitHub 更新。切换镜像的逻辑需要随新版客户端分发。旧版无法连接 GitHub 时，请手动下载新版。

## 1.5.3 开发版的 Windows 更新来源

在 **关于与更新（F12）→ 更新来源** 中选择，切换后会自动保存。更新来源和「自动下载更新」是两个独立选项。手动点击「检查更新」也会使用选中的来源。

| 来源 | 行为 |
| --- | --- |
| 自动（默认） | 优先查 GitHub。版本接口不可达时查 Gitee 的签名记录。若只是下载失败，则向 Gitee 请求 GitHub 已确认的同版本、同架构、同摘要文件。 |
| GitHub | 只使用 GitHub，不会切换到 Gitee。 |
| Gitee | 只使用 Gitee，不需要 GitHub 连接、账号或令牌。 |

切换来源会取消旧下载与重启倒计时。正在手动检查时改用新来源重新检查。Gitee 的最新版接口出错时，会再从同一仓库的版本列表查找正式版。镜像同步中、未完成签名验证或网络失败时会提示重试。自动模式下若 GitHub 暂时无法访问且镜像还没同步，请稍后重试。

> 开发阶段尚未登记正式公钥。只有在内置公钥、镜像已转为正式版且签名有效后，Gitee 才可独立提供自动更新。已安装的 1.5.2 无法通过修改服务器设置获得这个功能。

## 维护

常开 Windows 电脑为主，GitHub Actions 为手动备用。首次配置请按 [本机 Codex 交接](mirror-handoff.md) 操作。每 15 分钟检查一次，版本相同只比较附件名称和大小。首次上传或主动 Verify 会匿名重下并校验每个附件。新版本必须是正式版且对应提交的发布、升级测试全部成功。运行中的 GitHub 镜像任务会让本机任务延后。手动启用云端备用前，请先确认本机同步已暂停。

在 GitHub 项目的 Actions Secrets 中保存具备镜像仓库写权限的 `GITEE_TOKEN`。建议使用仅能写入该仓库的专用账号。不要放进代码、Issues、仓库变量或客户端。备用任务复用 GitHub 已发布文件。镜像失败不撤回 GitHub 正式版。每次只同步当前最新正式版。

可在 **Actions → Gitee release mirror → Run workflow** 手动选择模式。

- `check` 仅读取 GitHub 最新版并下载核对包名、大小、GitHub 摘要和 SHA256SUMS.txt，同时确认 Gitee 公开仓库身份。此模式不证明附件可下载。
- `sync` 初始化空仓库，创建预发布并上传附件。已存在的同名文件会重新下载验证。只有匿名下载与 GitHub 逐个匹配后才转正。网络中断后可以重跑。如有同名异包，停止并人工排查，不自动删除或覆盖。
- `verify` 不接触令牌，复核 Gitee 最新正式版、所有公开附件和 GitHub 摘要。

## 在常开 Windows 电脑上启用签名

1. 用镜像任务所属账户运行 Windows PowerShell 5.1，确认 `openssl.exe` 可用。在经过审查的源码仓库根目录执行 `powershell.exe -NoProfile -File .github\prepare-signing.ps1 -Initialize`。如果已有签名密钥，请先将 `ZPLAYER_MIRROR_KEY_FILE` 指向原文件并省略 `-Initialize`。已有密钥绝不能随意更换。
2. 新建的私钥在 `%LOCALAPPDATA%\zPlayerMirror\keys\windows.pem`，只允许当前账户访问。离线备份，禁止发到聊天或提交仓库。脚本只输出可公开的模数。将其写进 `tools/update.ps1` 内的 `$mirrorModulus`，核对后重新构建。正式版工作流会拒绝缺少公钥的构建。
3. 正式启用同步前，按 [本机交接](mirror-handoff.md) 从同一份带公钥的源码更新本机任务。旧任务不会自动取得新脚本。Windows 默认读取上述文件，云端备用任务如需签名也必须使用同一把密钥。仅生成密钥不会启动上传。
4. 发布前在隔离环境验证签名和安装。首次公开镜像签名后，在阻断 GitHub 的 Windows 环境中，以含正式公钥的旧版本检查新版，核对版本、摘要、安装重启、设置保留和缓存清理。此项不得用临时签名测试代替。

### 不发布版本的回归测试

- `powershell.exe -NoProfile -File tests\mirror.ps1` 检查来源、架构、损坏文件、签名、标签和降级保护。
- 在 Windows 临时测试机运行 `powershell.exe -NoProfile -File tests\mirror-install.ps1 -Live -SourceHelper`，可另加 `-GiteeOnly` 测试手动模式。也可在开发分支运行 **Test local mirror**，勾选 `live_mirror`。测试进程阻断 GitHub API 和文件下载域名，先验证真实 latest 的可信状态，再用临时签名记录和固定摘要下载真实的 1.5.2 x64 包。只替换临时目录的文件，不上传、不发布。测试会启动校验通过的播放器。
- **Build and test** 在 Windows x64 上用本次打包的便携版和内嵌升级脚本验证安装、重启与清理。临时密钥不会打入构建产物。

## Windows 更新信任边界

GitHub 版本接口正常、安装包下载失败时，只允许从固定 Gitee 仓库下载相同版本和架构的便携包。仍以 GitHub 给出的 SHA-256 验证。未通过验证的文件不会进入安装流程。

GitHub 版本接口也不可用时，必须验证独立的发布签名。未配置公钥时这一条路径关闭。Gitee 访问令牌只可用于发布，不可用于签名。启用前由维护者在受控环境中生成单独的 RSA 签名密钥，妥善备份，公钥指数为 65537。以下命令需要 OpenSSL 和已登录项目管理员账号的 gh，私钥目录应位于仓库之外。

```sh
umask 077
mkdir zplayer-release-signing && cd zplayer-release-signing || exit 1
openssl genrsa -out signing.pem 3072
openssl rsa -in signing.pem -noout -modulus | cut -d= -f2 | xxd -r -p | openssl base64 -A
gh secret set ZPLAYER_MIRROR_KEY -R zaxchou/zPlayer < signing.pem
```

Windows 本机签名时请通过 ZPLAYER_MIRROR_KEY_FILE 指向受当前用户权限保护的签名私钥文件，并安装 OpenSSL。将上述输出的公钥模数写入 `tools/update.ps1` 中的 `$mirrorModulus`，随客户端一起构建。先发布带公钥的客户端，再验证它可以在 GitHub 不可达时安装下一个带签名的版本。切换密钥前需制定兼容旧客户端的轮换计划。签名记录绑定版本号及 x64、ARM64 两个 Windows 便携包的摘要，不替代可执行文件签名或 Apple 公证。
