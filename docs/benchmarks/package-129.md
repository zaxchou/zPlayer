# 1.2.9 打包对照

## 解码库

从 [1.2.4 的两个 Windows 免安装包](https://github.com/zaxchou/zPlayer/releases/tag/v1.2.4) 分别取出 libmpv-2.dll。以相同路径只打包这一份文件，固定为资源管理器可解压的 Deflate。每个结果都解压并与原件逐字节比较。下表记录单文件 ZIP 的总字节数，括号内是本机一次打包的用时，受机器负载影响。这些数据不衡量播放速度。

| 7-Zip 参数 | x64 | ARM64 |
| --- | ---: | ---: |
| -mx=9 | 15,095,518（42 秒） | 14,843,458（33 秒） |
| 另加 -mfb=258 -mpass=15 | 15,092,794（150 秒） | 14,839,195（108 秒） |
| 另加 -mfb=258 -mpass=30 | 15,092,335（335 秒） | 14,837,814（304 秒） |

最慢的一组仅节省 3,183 和 5,644 字节。保留默认的 -mx=9，保留解码库的全部功能。

用 Python 3.11+ 和 7-Zip 复测。先按同一发行页的 SHA256SUMS.txt 核对下载，再运行以下命令。[对照脚本](../../tests/package_size.py) 会逐个检查解压后 DLL 的 SHA-256。

```sh
python3 tests/package_size.py zPlayer-1.2.4-Windows-x64-portable.zip --seven-zip 7za
python3 tests/package_size.py zPlayer-1.2.4-Windows-arm64-portable.zip --seven-zip 7za
```

## 源码、许可证与 Linux 软件包

保持 1.2.4 Windows x64 文件内容不变，对两份内层 ZIP 使用新版打包流程。最终外层 ZIP 从 16,002,337 变为 15,982,605 字节。先对照路径，再逐文件校验解压后的内容，包括全部许可证与源码。

对同版 Linux 软件包解包，使用 dpkg-deb 的 -Zxz -z5 重新构建。amd64 从 322,548 变为 299,708 字节，arm64 从 311,962 变为 270,032 字节。安装后文件仍是原来的大小。新版本的实际下载大小以对应的发行页为准。
