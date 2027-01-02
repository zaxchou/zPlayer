# zPlayer 1.5.3 正式镜像任务切换 · MSI-PC

这是第二阶段的操作单。仅在用户交办正式切换时，由 MSI-PC 原任务所属账户执行。不要重跑[第一阶段独立部署](mirror-handoff.md)。本次只切换计划任务，不发布、创建草稿、操作标签、上传附件或补签旧版本。整个窗口暂停其他发布操作，完成后停在验收回执。

## 1. 确认环境

- 使用非管理员 Windows PowerShell 5.1，启动时加 -NoProfile。要求 Python 3.11+、系统 curl.exe、已验收的 OpenSSL 4.1.0。无需设置任何令牌环境变量。原用户须保持登录，若已注销，交互式任务不会运行。
- 原任务 zPlayer-Gitee-Mirror 须启用且空闲。核对其账户、执行程序、参数、工作目录及触发器，记录本机原状态和脚本哈希。验证任务 zPlayer-Gitee-Mirror-Verify 应保留、已完成且上次返回 0。比对其 OpenSSL 绝对路径和 SHA-256 与先前官方包验收记录。检查镜像目录、候选目录、密钥目录及其文件无可疑重解析点、无非授权写入权限，密钥仍为原账户独占。缺少原凭据、ACL 异常或出现配置提示时立即停止。
- 私钥永久留在原机原路径。禁止导出、复制、上传、展示私钥、令牌、DPAPI 文件、原始日志、任务 XML 和环境变量。不要执行 Configure、Remove、初始化密钥或手动 Once。
- 三个部署文件与 f71b09566a047b654470e2c668327308ad0a7a03 一致。独立交接记录见 b5c9f372e69239b954e9e858501b1963bcdd2c18。RSA-3072 公钥 DER SPKI 的 SHA-256 为 3d45ef33c3e0c68c43486a932c54a17567971419a18330d7227ac6fea8e2254d，模数为 48ddf77648ddadd6ab1c73e463fb42d21cc8f8123b94837f4f5bb76827c0fca5。

## 2. 固定下载与只读预检

每段单独在同一会话运行，任何错误即停止。下列第四个文件是本次的切换工具，不装入计划任务。仅从指定提交按原始字节下载，禁止按浮动分支执行。

~~~powershell
$ErrorActionPreference = 'Stop'
$rev = 'c34b78578dd64e78dfcd3a9f98b15146a9ef5728'
$root = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
$name = 'zPlayer-Gitee-Mirror'
$src = Join-Path $env:TEMP ('zPlayerCutover-' + [guid]::NewGuid().ToString('N'))
$files = @{
    '.github/local-mirror.ps1' = 'a31bd2e91cd1a2a7a7168f721239b4c1de80f4378703541968f253df55eaa2d1'
    '.github/gitee_mirror.py' = '519918b092e67b47e85295c22cd8975aa105d0cbc9a8021a4fd2fd736eced750'
    'tools/update.ps1' = '8c04639c6e206c4c5cb09dd5f4d73a0d6c21493f832b87d78123ff7312f8df99'
    '.github/switch-mirror.ps1' = 'e2f0355e5465767361286766cccd51ef406e9468789717e1b5c29565e3afa497'
}
foreach ($rel in $files.Keys) {
    $out = Join-Path $src $rel
    [void][IO.Directory]::CreateDirectory((Split-Path $out -Parent))
    & "$env:SystemRoot\System32\curl.exe" -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 --max-time 90 -o $out "https://raw.githubusercontent.com/zaxchou/zPlayer/$rev/$rel"
    if ($LASTEXITCODE -or (Get-FileHash -LiteralPath $out -Algorithm SHA256).Hash -ne $files[$rel]) {
        throw "Download or hash mismatch: $rel"
    }
}
$entry = Join-Path $src '.github\switch-mirror.ps1'
& $entry -Mode Preflight
~~~

预期输出 Preflight OK. No task changes. 工具会复核 candidate、验证任务的 OpenSSL 固定值，在本机离线签名自检，再核对只读计划。GitHub 和 Gitee 最新正式版必须都是 v1.5.2，12 个附件名称、大小齐全，计划仅含元数据检查，无待传包。旧版没有签名记录是预期状态。若遇 403、超时或版本变化，保留原任务，稍后重新预检，不跳过检查。

## 3. 备份和切换

仅在预检通过后执行一次。工具先备份三个旧脚本、task.xml 和 manifest.json 到原镜像目录下的 rollback-<32位标识>，核对旧文件，输出 Rollback reference。立即在本机单独记下 BackupId 与 BackupHash，不要从待恢复的文件重算期望值。备份不包含密钥和凭据。

~~~powershell
$start = Get-Date
& $entry -Mode Switch
~~~

工具暂停旧任务，独占 running.lock，重新检查原脚本并安装已验收的三个文件。锁冲突会尝试恢复启用，安装出错会尝试自动恢复。失败时先核实旧任务与脚本是否已经还原，禁止直接再次 Switch。

## 4. 验收

从刚才的本机输出填入标识。等待首次自动触发，通常约一分钟。仅检查这次新运行，不用旧的返回值代替。超时先检查任务状态，不强行终止进行中的同步。

~~~powershell
$id = Read-Host 'BackupId'
$h = Read-Host 'BackupHash'
$limit = (Get-Date).AddMinutes(5)
do {
    Start-Sleep -Seconds 5
    $task = Get-ScheduledTask -TaskPath '\' -TaskName $name
    $info = Get-ScheduledTaskInfo -TaskPath '\' -TaskName $name
    $fresh = $task.State -eq 'Ready' -and $info.LastRunTime -gt $start
} until ($fresh -or (Get-Date) -ge $limit)
if (!$fresh -or $info.LastTaskResult -ne 0) { throw 'No successful new run.' }
if ($id -notmatch '^[a-f0-9]{32}$' -or $h -notmatch '^[a-f0-9]{64}$' -or
    (Get-FileHash -LiteralPath (Join-Path $root "rollback-$id\manifest.json")).Hash -ne $h) {
    throw 'Backup reference mismatch.'
}
& $entry -Mode Verify -BackupId $id
~~~

必须看到 Verified v1.5.2 metadata-only run and pinned schedule. 核实登录触发、每 15 分钟触发、下次运行有效、LastTaskResult 为 0。last-run.log 只检查本机摘要，应出现 v1.5.2 already published. Metadata only, no packages transferred. 和 Finished，不能有上传、下载或失败。这里调用 switch-mirror.ps1 的 Verify。local-mirror.ps1 的 Verify 是正式发布后的远端签名检查，当前不能代用。

## 5. 回滚与回执

若切换后未通过验收且未自动恢复，待任务空闲后，使用保存的同一份标识和摘要。若发生在上一步输入前，先赋值 $id 和 $h。恢复工具将核对清单、XML 和每个旧脚本后，在锁内还原。

~~~powershell
& $entry -Mode Rollback -BackupId $id -BackupHash $h
~~~

核对恢复后的原任务账户、动作、触发器、启用状态及三个旧文件的哈希，复查下一次空跑。若恢复失败，保持异常任务停用，保留本地备份和现场，不改权限、不换钥、不强制覆盖，报告阻断。验收成功则不执行回滚，暂留备份和验证任务。

回传脱敏摘要即可，包括固定提交、四个下载哈希与三个部署哈希是否相符、OpenSSL 和公钥指纹检查、备份是否校验通过、切换前后状态、首次自动运行时间及返回码、下次运行时间、远端版本及附件数、零传输、是否回滚。明确写“切换通过”或“未通过”。不要发送凭据、机器路径或备份。到此结束，禁止合并或发布。
