# zPlayer · Dev40 RC2 / Windows x64

**仅供实体 GPU 复测。1.5.0 暂缓发布。** 本分支不含更新通道、安装包或发布工作流。请不要替换正在使用的播放器。

1. 先读 [测试交接](HANDOFF.md) 和 [独立复核](REVIEW.md)。
2. 使用本机交互桌面、64 位 Python 3.10+、FFmpeg、FFprobe 和 PowerShell 7。从本目录执行以下命令，逐项检查退出码。

```powershell
pwsh -NoProfile -File ./Run-GPU.ps1 -CheckOnly
pwsh -NoProfile -File ./Run-Reverse.ps1 -Rounds 3
pwsh -NoProfile -File ./Run-GPU.ps1 -Rounds 3
```

[RC1](RC1/zPlayer/) 是同机对照，[RC2](RC2/zPlayer/) 是预览构建，[Plain](Plain/zPlayer/) 是同源码的普通 release 配置对照。三者均为未签名的内部测试程序。每份均有源码和许可。[代码差异](RC1-to-RC2.patch) 可在 RC1 源码包上应用。使用 [SHA-256 清单](payload.sha256) 校验。无需管理员权限，无需登录播放器。
