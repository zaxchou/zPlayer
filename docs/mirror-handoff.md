# zPlayer 1.5.3 · MSI-PC 镜像任务部署与验收

> 本页只用于第一阶段。已完成独立任务验收的机器请查看[正式任务切换与回滚](mirror-cutover.md)。

请本机 Codex 以现有任务所属账户执行 **第 1～4 步**。本轮只部署独立验证任务。请勿执行正式同步、替换原任务、创建发布、修改任何附件或处理 DMG。禁止重新初始化密钥，禁止输出、复制或上传私钥、令牌、密码及完整环境变量。

## 1. 核对环境与范围

- 源码固定在 [f71b09566a047b654470e2c668327308ad0a7a03](https://github.com/zaxchou/zPlayer/commit/f71b09566a047b654470e2c668327308ad0a7a03)。公钥来自 [MSI-PC 交接](https://github.com/zaxchou/zPlayer/blob/2d1e51ac402cb65733c69efd0777bfc60e61381b/HANDOFF.md)。不要使用旧版交接文件或浮动分支头。
- 使用普通权限的 Windows PowerShell 5.1、Python 3.11+、系统 curl.exe。先查看原任务 zPlayer-Gitee-Mirror 的账户、动作、触发器和状态。保持该任务运行策略不变。新任务 zPlayer-Gitee-Mirror-Verify 只执行一次离线签名自检，放在独立目录，不使用 Gitee 凭据。
- 核对原有密钥目录和文件的所有者、ACL、重解析点。必须仍为该账户独占。若发现冲突、额外授权或旧密钥缺失，停止并报告，禁止直接修改权限或换钥。
- 正式密钥使用 RSA-3072，指数 65537。SHA-256 指纹如下。第一行对应 DER SPKI，第二行对应原始 384 字节模数。

```text
3d45ef33c3e0c68c43486a932c54a17567971419a18330d7227ac6fea8e2254d
48ddf77648ddadd6ab1c73e463fb42d21cc8f8123b94837f4f5bb76827c0fca5
```

## 2. 下载三个经审查的文件并验证

以下脚本在同一 PowerShell 5.1 会话分段运行。使用原始字节下载，避免 Git 自动转换换行。下载出错或哈希不符时停止，不执行未验证文件。

```powershell
$ErrorActionPreference = 'Stop'
$rev = 'f71b09566a047b654470e2c668327308ad0a7a03'
$root = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
$target = Join-Path $root 'candidate'
$name = 'zPlayer-Gitee-Mirror-Verify'
$live = Get-ScheduledTask -TaskName 'zPlayer-Gitee-Mirror' -TaskPath '\'
$prior = Export-ScheduledTask -TaskName $live.TaskName -TaskPath '\'
if (Get-ScheduledTask -TaskName $name -TaskPath '\' -ErrorAction SilentlyContinue) {
    throw 'Inspect the existing verification task before reinstalling.'
}
if (Test-Path -LiteralPath $target) { throw 'Inspect the existing candidate directory first.' }
$src = Join-Path $env:TEMP ('zPlayerMirror-' + [guid]::NewGuid().ToString('N'))
$files = @{
  '.github/local-mirror.ps1' = 'a31bd2e91cd1a2a7a7168f721239b4c1de80f4378703541968f253df55eaa2d1'
  '.github/gitee_mirror.py' = '519918b092e67b47e85295c22cd8975aa105d0cbc9a8021a4fd2fd736eced750'
  'tools/update.ps1' = '8c04639c6e206c4c5cb09dd5f4d73a0d6c21493f832b87d78123ff7312f8df99'
}
function Confirm-ZPlayerFiles([string]$dir) {
    foreach ($rel in $files.Keys) {
        if ((Get-FileHash -LiteralPath (Join-Path $dir $rel) -Algorithm SHA256).Hash -ne $files[$rel]) {
            throw "Hash mismatch: $rel"
        }
    }
}
foreach ($rel in $files.Keys) {
    $out = Join-Path $src $rel
    [void][IO.Directory]::CreateDirectory((Split-Path $out -Parent))
    & "$env:SystemRoot\System32\curl.exe" -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 -o $out "https://raw.githubusercontent.com/zaxchou/zPlayer/$rev/$rel"
    if ($LASTEXITCODE) { throw "Download failed: $rel" }
}
Confirm-ZPlayerFiles $src
$entry = Join-Path $src '.github\local-mirror.ps1'
$ssl = & $entry -Mode OpenSSL
$ssl | Format-List Path,SHA256
```

检查输出确实指向可信的 Git for Windows 或系统 OpenSSL。对照本机受信安装来源确认二进制及其 SHA-256，不要只凭当前文件的自算摘要认定可信。如安装在非标准位置，使用经核实的本地绝对路径和文件哈希调用 `-Mode OpenSSL -OpenSslPath ... -OpenSslSha256 ...`。不需要修改系统 PATH。

## 3. 离线自检与旁路部署

```powershell
$pinned = @{ OpenSslPath=$ssl.Path; OpenSslSha256=$ssl.SHA256 }
& $entry -Mode SelfTest @pinned
$started = Get-Date
& $entry -Mode Install @pinned
Confirm-ZPlayerFiles $target
$t = Get-ScheduledTask -TaskName $name -TaskPath '\'
$argsText = $t.Actions[0].Arguments
if ($t.Actions.Count -ne 1 -or $t.Triggers.Count -ne 1 -or
    $t.Actions[0].Execute -ne "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -or
    $t.Actions[0].WorkingDirectory -ne $target -or
    !$argsText.Contains('"' + (Join-Path $target '.github\local-mirror.ps1') + '" -Mode SelfTest ') -or
    !$argsText.Contains('"' + $ssl.Path + '"') -or !$argsText.Contains($ssl.SHA256)) {
    throw 'Unexpected verification task action.'
}
$limit = (Get-Date).AddMinutes(4)
do {
    Start-Sleep -Seconds 4
    $info = Get-ScheduledTaskInfo -TaskName $name -TaskPath '\'
    $state = (Get-ScheduledTask -TaskName $name -TaskPath '\').State
} until (($info.LastRunTime -ge $started -and $state -notin 'Running','Queued') -or (Get-Date) -gt $limit)
if ($info.LastRunTime -lt $started -or $state -in 'Running','Queued' -or $info.LastTaskResult -ne 0) {
    throw "Verification did not finish successfully: $($info.LastTaskResult)"
}
if ((Export-ScheduledTask -TaskName $live.TaskName -TaskPath '\') -cne $prior) { throw 'Live task changed' }
Confirm-ZPlayerFiles $target
$info | Format-List LastRunTime,LastTaskResult
```

自检只在本机对低版本模拟记录签名，用播放器实际的 PowerShell 验签函数核验 x64 和 ARM64 摘要。检查任务主体、Limited 权限和上次运行结果，不能以注册成功代替验收。若任务未运行，排查账户和登录状态，不要手动启动原任务。保留验证任务和候选文件以便复核，不要使用 Remove 命令。

## 4. 回报给云端

只回报提交号、三个文件校验结果、OpenSSL 版本与二进制摘要、两个公钥指纹核验结果、x64 和 ARM64 验签结果、独立任务最近运行时间与返回码、原任务配置是否保持不变，以及异常摘要。不要上传任何密钥文件、签名样本、任务 XML 或原始日志。无需新建 Git 分支。

**到这里停止。** 可以说明公开镜像是否仍为预发布，但不要补传附件、补签历史版本或将预发布转正。若 GitHub 匿名 API 限流，单独记录，离线自检不依赖这个接口。

## 后续切换条件（本轮不执行）

- 仅在维护者明确授权后，核对同一提交、三份哈希和已验收的 OpenSSL。保存原任务 XML 及原版三个脚本用于回退，备份范围排除密钥、凭据和日志。确认无正在运行的同步后再暂停原任务。正式模式需从审查过的源目录显式指定 Install 和 EnableSync。启用前要确认当前最新正式版允许同步，避免意外处理旧版缺失附件。
- 启用时先跑只读计划，API 异常应停止。切换失败恢复原三个脚本、任务定义和原启用状态。验证任务完成使命后单独核对并注销，切勿误删原任务。
- 有更高版本的正式签名镜像后，在独立 Windows 环境阻断 GitHub 版本、下载及 CDN 域名。用带本公钥的旧版本分别跑自动和手动 Gitee 模式，核对实际验签、两个架构的摘要、x64 安装重启、设置保留和缓存清理。手动 GitHub 模式应报错且不访问 Gitee。禁止用临时密钥结果替代在线验收。
- 本机验收后保存公钥指纹、交接提交号和复测结论。正式合入并核实不再有未纳入的改动后，清理本次 handoff 和 dev 分支。不要把交接分支合入主线。
