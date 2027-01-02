# 本机 Codex 一次性交接 · Windows 自动同步 Gitee

请在这台常开的 Windows 电脑上为当前登录用户安装 zPlayer 镜像任务，完成安装和验证。以后由 Windows 任务计划程序执行，无需 Codex 常驻。只同步 zaxchou/zPlayer 已发布的最新正式包到 zaxchou/z-player，不构建、不发布 GitHub 新版本、不注册 Actions runner。不要改动用户原有工作区。

## 1. 获取并核对工具

使用 Windows PowerShell 5.1、系统 curl.exe、Python 3.11 或更高版本。先确认当前用户有 Python 和 curl。用下面的命令获取固定版本，或在干净独立的检出目录验证相同提交和文件。脚本只安装下列三个文件，不自动更新自身。

```powershell
$ErrorActionPreference = 'Stop'
$rev = 'fc9f0f6404df2b67680f9b9111c2d8a7d88e161a'
$src = Join-Path $env:TEMP ('zPlayerMirror-' + [guid]::NewGuid().ToString('N'))
$files = @{
  '.github/local-mirror.ps1' = '29f4fa22eb3a5b74ba082dc679b3b0b9f1a1ced0ecb873031dd1157fc9bee5e3'
  '.github/gitee_mirror.py' = '5e4d1fe74d5aad9db91d347943d4b93810511c73508b23a04d7ebbdeb66df228'
  'tools/update.ps1' = '6072d226c092dde61179679091a229081ae5eff67bd7dd1f51011ef4665748c3'
}
foreach ($rel in $files.Keys) {
  $out = Join-Path $src $rel
  [void][IO.Directory]::CreateDirectory((Split-Path $out -Parent))
  curl.exe -q -fsSL --proto '=https' --retry 3 -o $out "https://raw.githubusercontent.com/zaxchou/zPlayer/$rev/$rel"
  if ($LASTEXITCODE -ne 0 -or (Get-FileHash $out -Algorithm SHA256).Hash -ne $files[$rel]) { throw "Check failed for $rel" }
}
$entry = Join-Path $src '.github\local-mirror.ps1'
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File $entry -Mode Plan
if ($LASTEXITCODE -ne 0) { throw 'Preflight failed' }
```

检查三个文件后再安装。Plan 是只读的。已有云端任务时显示 Deferring 属于正常情况，不要并行强制上传。镜像已完成时显示 Metadata only，不再传包。

## 2. 安装一次

在用户能直接输入的独立 PowerShell 窗口启动安装。需要本人在隐藏输入提示中粘贴一次有该仓库项目写入权限的 Gitee 私人令牌。建议为本机单独创建最小权限令牌。GitHub Actions Secret 不能读回。禁止索取聊天明文、打印、写入命令行或代为录入令牌。不要在无人值守的工具终端里等待密码。

```powershell
$p = Start-Process powershell.exe -ArgumentList ('-NoProfile -ExecutionPolicy RemoteSigned -File "' + $entry + '" -Mode Install') -PassThru
```

等用户在窗口输入后，检查进程退出码。安装只使用当前用户的权限，将凭据以 Windows DPAPI 加密保存到 `%LOCALAPPDATA%\zPlayerMirror\gitee.dpapi`。任务名 `zPlayer-Gitee-Mirror`，用户登录后及每隔 15 分钟执行。锁屏可运行，关机、睡眠、注销期间不能上传。无需管理员权限或开着 Codex。

## 3. 验收与回报

安装后约一分钟首次运行。使用以下命令检查任务和日志。不要回传任何凭据或敏感环境变量。

```powershell
$installed = Join-Path $env:LOCALAPPDATA 'zPlayerMirror\.github\local-mirror.ps1'
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File $installed -Mode Status
```

核对任务登录用户、下次运行、最近一次运行结果、`last-run.log`。尚未执行时不要把注册成功当成同步成功。若显示等待 GitHub 发布验证、已有云端任务或版本相同，报告对应状态即可，不要强制重传。若确实需要上传，跟进到 12 个附件匿名下载验证通过。只回报版本、耗时、附件数量、校验结果或具体失败步骤。不要生成新的 GitHub Release。

维护时可用同一命令的 Configure 安全更新令牌，Verify 只读完整校验，Remove 注销任务并删除本机加密令牌（保留脚本和日志）。手动备用流程见 [镜像维护](gitee.md)。
