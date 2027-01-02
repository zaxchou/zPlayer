"""Production public pin and isolated OpenSSL -> Windows updater compatibility."""
import base64
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile
from unittest.mock import patch

import gitee_mirror as m


def rejected(action):
    try:
        action()
    except ValueError:
        return
    raise AssertionError("Expected rejection")


def main():
    m.check_pin()
    assets = [dict(name=f"zPlayer-1.5.3-Windows-{arch}-portable.zip", digest="sha256:" + digit*64)
              for arch, digit in (("arm64", "a"), ("x64", "b"))]
    tag = "v1.5.3"
    with tempfile.TemporaryDirectory(prefix="zPlayer fixture ") as tmp:
        folder = Path(tmp)
        path = folder / "temporary.pem"
        subprocess.run(["openssl", "genrsa", "-out", str(path), "3072"], check=True)
        modulus = subprocess.check_output(["openssl", "rsa", "-in", str(path), "-noout", "-modulus"])
        raw = bytes.fromhex(modulus.decode().split("=")[1])
        spki = subprocess.check_output(["openssl", "pkey", "-in", str(path), "-pubout", "-outform", "DER"])
        helper = folder / "test.ps1"
        helper.write_text(re.sub(r"(?m)^\$mirrorModulus = .*",
                                   "$mirrorModulus = '" + base64.b64encode(raw).decode() + "'",
                                   m.UPDATER.read_text(encoding="ascii")), encoding="ascii")
        with patch.dict(os.environ, ZPLAYER_MIRROR_KEY_FILE="", ZPLAYER_MIRROR_KEY="dummy"):
            rejected(lambda: m.signature(tag, assets, folder))
        with patch.dict(os.environ, ZPLAYER_MIRROR_KEY_FILE=str(path), GITEE_TOKEN="dummy"):
            assert "GITEE_TOKEN" not in m.child_env() and "ZPLAYER_MIRROR_KEY_FILE" not in m.child_env()
            rejected(lambda: m.signature(tag, assets, folder))
            with patch.object(m, "UPDATER", helper):
                rejected(m.check_pin)
                with patch.object(m, "MODULUS_SHA256", hashlib.sha256(raw).hexdigest()), \
                     patch.object(m, "SPKI_SHA256", hashlib.sha256(spki).hexdigest()):
                    line = m.signature(tag, assets, folder)
                    release = dict(tag_name=tag, prerelease=False, body=m.metadata(tag, True, line)["body"])
                    m.verify_record(release, tag, assets)
                    for bad in [line + "\n" + line, line.replace(tag, "v1.5.4"),
                                line.replace("a"*64, "c"*64), line.replace("b"*64, "d"*64),
                                line[:-1] + ("A" if line[-1] != "A" else "B")]:
                        rejected(lambda: m.verify_record(dict(release, body=bad), tag, assets))
                    rejected(lambda: m.verify_record(release, tag, [assets[0], dict(assets[1], digest="sha256:"+"f"*64)]))
            rejected(lambda: m.verify_record(release, tag, assets))
    print("Verified production pin, isolated signatures, both architectures and invalid records.")


if __name__ == "__main__":
    main()
