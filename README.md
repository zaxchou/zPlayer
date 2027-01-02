# zPlayer · Windows GPU 复测套件

**Dev40 RC1 内测，非正式发行。** 仅供 Windows x64 实体显卡复测。这个独立分支包含两个测试程序、同版 libmpv、配套源码、许可和三个合成片段。请勿合并到 main。

先读 [复测与结果回传说明](HANDOFF.md)。在新目录中下载并校验，勿覆盖已有安装。只运行本套件的脚本不会自动向 GitHub 发送结果。

```powershell
git clone --depth 1 --single-branch --no-tags --branch handoff/dev40-rc1-gpu https://github.com/zaxchou/zPlayer.git zp-rc1
cd zp-rc1
powershell.exe -NoProfile -File .\Run-GPU.ps1 -CheckOnly
```

校验通过后，按交接文档在本机桌面运行。Dev40 目录是 RC1，原 Dev40 的对照数据另见 [上次交接](https://github.com/zaxchou/zPlayer/blob/handoff/dev40/HANDOFF.md)。公开测试记录应只包含脱敏数据。
