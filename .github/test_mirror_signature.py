"""Check cross-runtime interoperability with a disposable signing key, never a production one."""
import base64
import os
from pathlib import Path
import subprocess
import tempfile
from unittest.mock import patch

import gitee_mirror as m


def main():
    pem = subprocess.check_output(["openssl", "genrsa", "3072"], stderr=subprocess.DEVNULL)
    modulus = subprocess.check_output(["openssl", "rsa", "-noout", "-modulus"], input=pem)
    pinned = base64.b64encode(bytes.fromhex(modulus.decode().split("=")[1])).decode()
    assets = [dict(name=f"zPlayer-1.5.2-Windows-{arch}-portable.zip", digest="sha256:" + digit*64)
              for arch, digit in (("arm64", "a"), ("x64", "b"))]
    with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, ZPLAYER_MIRROR_KEY=pem.decode()):
        with patch.object(Path, "read_text", return_value=f"$mirrorModulus = '{pinned}'"):
            signed = m.signature("v1.5.2", assets, Path(tmp))
        body = m.metadata("v1.5.2", True, signed)["body"]
    env = dict(os.environ, ZP_ARCH="x64", ProgramFiles=tmp, RECORD=body, PUBLIC=pinned)
    subprocess.run(["pwsh", "-NoProfile", "-Command", """
        . ./tools/update.ps1
        $mirrorModulus=$env:PUBLIC
        $r=@{tag_name='v1.5.2';prerelease=$false;body=$env:RECORD}
        $item=Get-MirrorItem $r '1.5.1'
        if ($item.Hash -cne ('b'*64)) { throw 'Bad x64 digest' }
        $arch='arm64'
        $item=Get-MirrorItem $r '1.5.1'
        if ($item.Hash -cne ('a'*64)) { throw 'Bad ARM64 digest' }
        Write-Host 'Verified OpenSSL release record in PowerShell for both architectures.'
    """], check=True, env=env)


if __name__ == "__main__":
    main()
