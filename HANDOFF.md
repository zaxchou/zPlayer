# zPlayer 1.5.3 · Windows 镜像签名交接

**正式公钥已就绪，尚未集成到客户端或现网任务。** 本次只交付[公钥模数](handoff/mirror-public-key.txt)和这份说明。请在开发分支完成集成，保留现有签名格式。

## 集成与复核

- 基准为 [dev/1.5.3-update-sources 的 e9f55e7a20353d403e74cf0feb66c5622bfd8807](https://github.com/zaxchou/zPlayer/commit/e9f55e7a20353d403e74cf0feb66c5622bfd8807)。
- 采用 RSA 3072 位，公开指数 65537，签名为 RSASSA-PKCS1-v1_5 + SHA-256。签名对象为一行 ASCII，依次为 `zPlayer-windows-v1`、带 v 的版本号、x64 和 ARM64 便携包的 SHA-256，小写十六进制，字段以单个空格分隔，末尾无换行。
- 将公钥文件的 512 个 Base64 字符原样写入 `tools/update.ps1` 的 `$mirrorModulus` 单引号中。文件无 BOM、无换行。解码得到 384 字节的无符号大端模数。
- **公钥指纹（SHA-256，DER SubjectPublicKeyInfo）** 为 `3d45ef33c3e0c68c43486a932c54a17567971419a18330d7227ac6fea8e2254d`。由模数和指数 65537 构造 RSA 公钥，导出为 DER SPKI，对 DER 字节计算 SHA-256。
- **模数指纹（SHA-256）** 为 `48ddf77648ddadd6ab1c73e463fb42d21cc8f8123b94837f4f5bb76827c0fca5`。计算对象是 Base64 解码后的原始模数字节。云端可用以下命令独立核对两项。

```python
from pathlib import Path
from base64 import b64decode
from hashlib import sha256
from cryptography.hazmat.primitives.asymmetric.rsa import RSAPublicNumbers
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

n = b64decode(Path("handoff/mirror-public-key.txt").read_bytes(), validate=True)
assert len(n) == 384
pub = RSAPublicNumbers(65537, int.from_bytes(n, "big")).public_key()
assert pub.key_size == 3072
print(sha256(pub.public_bytes(Encoding.DER, PublicFormat.SubjectPublicKeyInfo)).hexdigest())
print(sha256(n).hexdigest())
```

## 本机密钥与权限

维护机以当前镜像任务账户首次运行 `.github/prepare-signing.ps1 -Initialize`。随后不带初始化参数重新读取，模数完全一致。私钥只保留在维护机的项目默认密钥目录，未复制到检出目录或云端。请勿重复初始化或更换密钥。

密钥目录已关闭上级 ACL 继承，仅有任务账户的一条完全控制允许规则。私钥文件仅继承这一条规则。目录和文件所有者均为该账户，均无重解析点。

未持久设置 `ZPLAYER_MIRROR_KEY_FILE`。在同一账户的独立进程中执行了基准提交启动脚本的默认密钥路径选择代码，Python 成功从该路径签名。现网旧启动脚本没有这段逻辑，保持原样。Windows PowerShell 5.1 可用。Git for Windows 附带的 OpenSSL 4.1.0 不在默认 PATH，本次只给测试进程指定了搜索路径。

## 离线验证

在仓库外复制基准提交的签名和更新脚本，只在更新脚本副本中注入公钥。构造两个内容不同的模拟 ZIP，使用低于实际发行版本的测试版本号。测试未安装播放器，未访问发布接口，未将模拟记录或签名上传。

| 检查 | 实测结果 |
| --- | --- |
| Python 调用项目签名函数，OpenSSL 独立验签 | 通过，签名长度 384 字节 |
| Windows PowerShell 5.1 运行更新器的 Get-MirrorItem | x64 与 ARM64 均通过，版本、文件名、URL 和对应 ZIP 实算摘要一致 |
| 同时修改外层标签和签名记录中的版本号 | 两个架构均因签名无效而拒绝 |
| 分别改动 x64 摘要、ARM64 摘要、签名中的单个字符 | 两个架构下六项均因签名无效而拒绝 |
| 外层标签不符、重复记录、同版本、旧版本 | 前两项被拒绝，同版不更新，旧版被拒绝 |

ARM64 验证覆盖更新器的架构选择和验签逻辑，未在 ARM64 实机运行。尚未验证正式签名的在线更新、安装或重启。

## 镜像状态与后续步骤

2027-01-02 16:05（UTC+8）只读复查，Gitee 的 v1.5.2 仍为预发布，附件 11/12，缺少 `zPlayer-1.5.2-macOS-x64.dmg`。此前已有 11 个附件匿名下载的 SHA-256 均与 GitHub 相符。本机原任务仍按登录和每 15 分钟触发，16:00 一次返回 1，当时 GitHub 匿名 API 配额已用尽。本轮未触发同步、改动任务、操作 DMG 或变更 Gitee 发布。该状态是时间点快照。

1. 集成后重新检查内置模数与指纹，并跑更新器回归测试。正式密钥始终留在维护机，云端可使用临时测试密钥做隔离回归。
2. 后续部署时，让任务进程优先使用经核实的 OpenSSL 可执行文件。按含相同公钥的新提交复核三个安装文件及哈希，再更新本机任务。旧交接文档固定的工具版本不含新的默认密钥路径逻辑。切换前在任务账户下重新确认路径、签名和公钥一致。
3. 同版本已转正时任务只核对附件清单，不会补写签名。待下一次获准发布时，核对正式镜像的签名记录及全部附件，确认已转正后再作在线验证。
4. 在隔离的 Windows 环境中阻断 GitHub，从内置本公钥的旧客户端更新至更高版本的正式签名包。分别检查自动模式和 Gitee 模式的验签、包摘要、安装、重启、设置保留及缓存清理。另测损坏签名、错误架构及降级拒绝。
