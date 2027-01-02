"""Mirror only the current public zPlayer stable release. No rebuilds or deletions."""
import argparse
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlencode

GITHUB = "https://github.com/zaxchou/zPlayer"
GH_API = "https://api.github.com/repos/zaxchou/zPlayer"
LATEST = GH_API + "/releases/latest"
GITEE = "https://gitee.com/zaxchou/z-player"
API = "https://gitee.com/api/v5/repos/zaxchou/z-player"
REPO_ID = 52519402
SUMS = "SHA256SUMS.txt"
README = f"""# zPlayer 国内下载镜像

[下载正式版]({GITEE}/releases) · [源代码与使用说明]({GITHUB}) · [问题反馈]({GITHUB}/issues)

Windows、macOS 和 Linux 安装包来自 [GitHub Releases]({GITHUB}/releases)。
请选择已完成校验的正式版，并使用同版本的 SHA256SUMS.txt 核对下载文件。
本仓库只存放发布附件。请通过原项目的版本标签获取对应源码。
"""


def request(url, *, method="GET", fields=None, file=None, dest=None, limit=4*1024*1024):
    # Never put credentials in a URL, argv, a redirect or a child environment.
    env = os.environ.copy()
    token = env.pop("GITEE_TOKEN", "")
    env.pop("ZPLAYER_MIRROR_KEY", None)
    github_token = env.pop("GH_TOKEN", "")
    args = ["curl", "-q", "-sS", "--proto", "=https", "--proto-redir", "=https",
            "--connect-timeout", "20", "--max-time", "4500" if file else "900" if dest else "90",
            "--speed-limit", "1024", "--speed-time", "300" if file else "75", "--max-filesize", str(limit),
            "--user-agent", "zPlayer-release-mirror", "-w", "%{http_code}"]
    data = None
    if method == "GET":
        args += ["--retry", "1" if dest else "2", "--retry-max-time", "120"]
        if url.startswith(GH_API + "/") and github_token:
            args += ["--header", "@-"]
            data = ("Authorization: Bearer " + github_token + "\n").encode()
        else:
            args += ["-L", "--max-redirs", "5"]
    else:
        if not token or not url.startswith(API + "/"):
            raise ValueError("Missing GITEE_TOKEN or invalid write target")
        args += ["-X", method]
        if file:
            args += ["--http1.1", "-H", "Expect:", "-F", "access_token=<-", "-F", f"file=@{file.name};type=application/octet-stream"]
            data = token.encode()
        else:
            args += ["--data-binary", "@-"]
            data = urlencode(dict(fields, access_token=token)).encode()
    if dest:
        args += ["--output", str(dest)]
    result = subprocess.run([*args, url], input=data, capture_output=True, env=env,
                            cwd=file.parent if file else None)
    code = result.stdout[-3:].decode("ascii", "replace")
    if result.returncode or not code.startswith("2"):
        raise RuntimeError(f"{method} {url} HTTP {code}, curl {result.returncode}")
    if dest or file:
        return None
    return json.loads(result.stdout[:-3])


def package_names(version):
    names = [f"zPlayer-{version}-Windows-x64.zip"]
    for arch, deb in (("x64", "amd64"), ("arm64", "arm64")):
        names += [f"zPlayer-{version}-Windows-{arch}-portable.zip",
                  f"zPlayer-{version}-Windows-{arch}-setup.exe",
                  f"zPlayer-{version}-Linux-{arch}-portable.tar.xz",
                  f"zplayer_{version}_{deb}.deb", f"zPlayer-{version}-macOS-{arch}.dmg"]
    return names


def inventory(release):
    tag = release["tag_name"]
    if (release["draft"] or release["prerelease"] or
            not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag)):
        raise ValueError("Expected a public stable tag")
    names = package_names(tag[1:]) + [SUMS]
    assets = {a["name"]: a for a in release["assets"]}
    if set(assets) != set(names) or len(release["assets"]) != len(names):
        raise ValueError("Incomplete or unexpected GitHub asset set")
    for name, a in assets.items():
        if (a["state"] != "uploaded" or not 0 < a["size"] <= 128 * 1024**2 or
                not re.fullmatch("sha256:[0-9a-f]{64}", a.get("digest") or "") or
                a["browser_download_url"] != f"{GITHUB}/releases/download/{tag}/{name}"):
            raise ValueError(f"Invalid source: {name}")
    return tag, [assets[n] for n in names]


def check_file(path, asset):
    with path.open("rb") as f:
        digest = "sha256:" + hashlib.file_digest(f, "sha256").hexdigest()
    if path.stat().st_size != asset["size"] or digest != asset["digest"]:
        raise ValueError("Size or SHA-256 mismatch: " + asset["name"])


def stage(folder, assets):
    def download(a):
        path = folder / a["name"]
        request(a["browser_download_url"], dest=path, limit=a["size"])
        check_file(path, a)
    with ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(download, assets))
    expected = [a["digest"][7:] + "  " + a["name"] for a in assets if a["name"] != SUMS]
    if sorted((folder / SUMS).read_text("ascii").splitlines()) != sorted(expected):
        raise ValueError("Checksum manifest differs from GitHub digests")
    print(f"Verified all {len(assets)} GitHub files", flush=True)


def repository():
    repo = request(API)
    if repo["id"] != REPO_ID or not repo["public"] or repo["private"]:
        raise ValueError("Wrong or non-public Gitee repository")
    return repo.get("default_branch")


def initialize():
    branch = repository()
    if branch:
        return branch
    if request(API + "/branches") or request(API + "/releases"):
        raise ValueError("No default branch on non-empty repository")
    request(API + "/contents/README.md", method="POST", fields={
        "branch": "main", "content": base64.b64encode(README.encode()).decode(),
        "message": "Initialize zPlayer release mirror"})
    branch = repository()
    if not branch:
        raise RuntimeError("Gitee has no default branch after initialization")
    return branch


def signature(tag, assets, folder):
    # Only a public modulus checked into the updater may activate signed feeds.
    helper = (Path(__file__).resolve().parents[1] / "tools/update.ps1").read_text()
    pinned = re.search(r"(?m)^\$mirrorModulus = '([A-Za-z0-9+/=]*)'$", helper)
    if not pinned:
        raise ValueError("Missing updater public key declaration")
    keyfile = os.environ.get("ZPLAYER_MIRROR_KEY_FILE")
    key = Path(keyfile).read_text(encoding="ascii") if keyfile else os.environ.get("ZPLAYER_MIRROR_KEY", "")
    if not key and not pinned[1]:
        return ""
    if not key or not pinned[1]:
        raise ValueError("Update signing key and pinned public modulus must both be configured")
    env = {k: v for k, v in os.environ.items() if k not in ("GITEE_TOKEN", "ZPLAYER_MIRROR_KEY", "GH_TOKEN")}

    def openssl(*args, data):
        result = subprocess.run(["openssl", *args], capture_output=True, input=data, env=env)
        if result.returncode:
            raise ValueError("OpenSSL signing error")
        return result.stdout

    pub = openssl("rsa", "-pubout", data=key.encode())
    modulus = openssl("rsa", "-pubin", "-noout", "-modulus", data=pub).decode().strip()
    raw = bytes.fromhex(modulus.removeprefix("Modulus="))
    detail = openssl("rsa", "-pubin", "-noout", "-text", data=pub)
    if (len(raw) not in (256, 384, 512) or b"Exponent: 65537 " not in detail or
            base64.b64encode(raw).decode() != pinned[1]):
        raise ValueError("Unexpected signing key")
    hashes = {a["name"]: a["digest"][7:] for a in assets}
    parts = [hashes[f"zPlayer-{tag[1:]}-Windows-{arch}-portable.zip"] for arch in ("x64", "arm64")]
    message = " ".join(["zPlayer-windows-v1", tag, *parts])
    record = folder / "message"
    record.write_text(message, encoding="ascii")
    if os.name == "nt" and not keyfile:
        raise ValueError("Use a protected signing key file on Windows")
    signed = openssl("dgst", "-sha256", "-sign", keyfile or "/dev/stdin",
                     str(record), data=b"" if keyfile else key.encode())
    return message + " " + base64.b64encode(signed).decode()


def metadata(tag, ready, record=""):
    notes = f"[更新日志]({GITHUB}/releases/tag/{tag}) · [对应源码]({GITHUB}/tree/{tag})"
    status = ("已从 Gitee 匿名下载全部附件并核对 SHA-256。请下载对应平台的安装包。"
              if ready else "镜像正在同步与校验，请暂时使用 GitHub 正式版。")
    if ready and record:
        notes += "\n\n```text\n" + record + "\n```"
    return dict(tag_name=tag, name="zPlayer " + tag[1:], body=status + "\n\n" + notes,
                prerelease="false" if ready else "true")


def verify_remote(tag, a, path):
    # Use the public URL end users will use, without API keys or cookies.
    url = f"{GITEE}/releases/download/{tag}/{a['name']}"
    for pause in (0, 3, 10):
        time.sleep(pause)
        try:
            request(url, dest=path, limit=a["size"])
            check_file(path, a)
            return
        except (RuntimeError, ValueError):
            if pause == 10:
                raise


def sync(folder, tag, assets, verify_only):
    record = "" if verify_only else signature(tag, assets, folder)
    branch = repository() if verify_only else initialize()
    releases = request(API + "/releases?per_page=100")
    release = next((r for r in releases if r["tag_name"] == tag), None)
    if not release:
        if verify_only:
            raise ValueError(f"No public Gitee release for {tag}")
        release = request(API + "/releases", method="POST",
                          fields=dict(metadata(tag, False), target_commitish=branch))
    rid = int(release["id"])
    attachments = f"{API}/releases/{rid}/attach_files"
    files = request(attachments + "?per_page=100")
    names = [a["name"] for a in files]
    if len(set(names)) != len(names) or set(names) - {a["name"] for a in assets}:
        raise ValueError("Unexpected or duplicate Gitee attachments")
    pending = release["prerelease"]
    if (verify_only or not pending) and len(names) != len(assets):
        raise ValueError("Incomplete published mirror")

    def transfer(a):
        name = a["name"]
        if name not in names:
            print("Uploading", name, a["size"], flush=True)
            request(attachments, method="POST", file=folder / name)
        print("Downloading anonymously:", name, flush=True)
        verify_remote(tag, a, folder / ("public-" + name))
        print("Verified anonymously:", name, flush=True)

    # Check existing remote files first. Use a distinct local destination per
    # file, never issue concurrent writes for the same attachment.
    with ThreadPoolExecutor(max_workers=7) as pool:
        existing = [a for a in assets if a["name"] in names]
        missing = [a for a in assets if a["name"] not in names]
        list(pool.map(transfer, existing))
        if not existing and missing:
            first = min(missing, key=lambda a: a["size"])
            transfer(first)
            missing.remove(first)
        list(pool.map(transfer, sorted(missing, key=lambda a: -a["size"])))
    if pending:
        if verify_only:
            raise ValueError("Mirror still marked as prerelease")
        uploaded = request(attachments + "?per_page=100")
        if sorted(f["name"] for f in uploaded) != sorted(a["name"] for a in assets):
            raise ValueError("Gitee attachment list changed while mirroring")
        if inventory(request(LATEST)) != (tag, assets):
            raise ValueError("GitHub release changed while mirroring")
        request(f"{API}/releases/{rid}", method="PATCH", fields=metadata(tag, True, record))
    latest = request(API + "/releases/latest")
    if latest["tag_name"] != tag or latest["prerelease"] or int(latest["id"]) != rid:
        raise ValueError("Unexpected Gitee latest release")
    if record and record not in latest["body"].splitlines():
        raise ValueError("Missing signed record in Gitee release")
    print("Public mirror verified:", GITEE + "/releases/tag/" + tag)


def due(release, assets):
    """The local scheduled task never runs release code or builds. Skip unchanged packages."""
    tag = release["tag_name"]
    branch = repository()
    if branch:
        rows = request(API + "/releases?per_page=100")
        for row in rows:
            if row["tag_name"] == tag and not row["prerelease"]:
                files = request(API + "/releases/" + str(int(row["id"])) + "/attach_files?per_page=100")
                if sorted((a["name"], a["size"]) for a in files) != sorted((a["name"], a["size"]) for a in assets):
                    raise ValueError("Published mirror inventory mismatch. Run verify.")
                print(tag, "already published. Metadata only, no packages transferred.")
                return False
    actions = GH_API + "/actions"
    active = request(actions + "/workflows/gitee.yml/runs?branch=main&per_page=10")
    if any(r["status"] != "completed" for r in active["workflow_runs"]):
        print(tag, "GitHub mirror job is active. Deferring.")
        return False
    sha = release["target_commitish"]
    if not re.fullmatch("[0-9a-f]{40}", sha):
        raise ValueError("Release must target an exact commit")
    runs = request(actions + "/workflows/release.yml/runs?branch=main&event=workflow_dispatch&head_sha=" + sha)
    required = {"validate", "tested", "publish", "updater"}
    for run in runs["workflow_runs"]:
        if (run["head_sha"] != sha or run["conclusion"] != "success" or
                run["head_repository"]["full_name"] != "zaxchou/zPlayer"):
            continue
        jobs = request(actions + "/runs/" + str(int(run["id"])) + "/jobs")["jobs"]
        if required <= {j["name"] for j in jobs if j["conclusion"] == "success"}:
            print(tag, "ready to mirror after verified release", run["id"])
            return True
    print(tag, "awaiting successful stable publication and updater verification.")
    return False


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["check", "sync", "verify", "plan", "poll"])
    args = parser.parse_args()
    release = request(LATEST)
    tag, assets = inventory(release)
    scheduled = args.mode == "poll"
    if args.mode in ("poll", "plan"):
        if not due(release, assets) or args.mode == "plan":
            return
        args.mode = "sync"
    print("GitHub:", tag, "Gitee default branch:", repository() or "(empty)", flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        if args.mode != "verify":
            stage(folder, assets)
        if args.mode == "check":
            return
        if args.mode == "sync" and not os.environ.get("GITEE_TOKEN"):
            sys.exit("Missing GITEE_TOKEN in repository Actions secrets")
        if scheduled and inventory(request(LATEST)) != (tag, assets):
            raise ValueError("Latest release changed during download, will retry next time")
        sync(folder, tag, assets, args.mode == "verify")


if __name__ == "__main__":
    main()
