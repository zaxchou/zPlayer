"""Inspect only repository fixtures on the disposable Windows desktop."""
from pathlib import Path
import os
import re
import subprocess
import tempfile


def trace(exe, video, log, **environment):
    env = dict(os.environ, ZPLAYER_LOG=str(log), **environment)
    result = subprocess.run([exe, '--probe', video], env=env, timeout=35,
                            check=True, capture_output=True, text=True)
    print(exe.parent.name, video.name, result.stdout.strip())
    previous = 0
    if 'restart_ms=' not in result.stdout or 'video=1920x1080' not in result.stdout:
        raise RuntimeError("Missing decoded frame")
    messages = log.read_text(errors='replace')
    for line in messages.splitlines():
        match = re.match(r'^\[\s*(\d+\.\d+)\]', line)
        if not match:
            continue
        stamp = float(match[1])
        gap = stamp - previous
        previous = stamp
        if gap >= .005 or re.search(r'(VO:|AO:|playback restart complete|shader cache|Using cached|Using D3D11|WARP)', line):
            print(f'{gap*1000:.1f} ms', line[:170])

    return messages


def check_shader_cache(folder):
    exe = Path("candidate/zPlayer.exe").resolve()
    video = Path(__file__).resolve().with_name("video-only.mp4")
    local = folder / "local test"
    cache = local / "zPlayer" / "shaders"

    def run(case):
        print("Shader cache", case)
        return trace(exe, video, folder / (case + ".log"), LOCALAPPDATA=str(local))

    cold = run("empty")
    entries = list(cache.glob("*"))
    if not entries or "Writing shader cache file" not in cold:
        raise RuntimeError("No D3D11 shader cache created")
    print("Shader bytes", sum(p.stat().st_size for p in entries))
    if "Using cached" not in run("warm"):
        raise RuntimeError("Cache not reused")
    for entry in entries:
        entry.write_bytes(b"truncated")
    if "Writing shader cache file" not in run("damaged"):
        raise RuntimeError("Cache not repaired")
    cache.rename(local / "previous")
    cache.write_bytes(b"not a directory")
    run("blocked")


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as folder:
        for player in ('baseline/zPlayer/zPlayer.exe', 'candidate/zPlayer.exe'):
            for name in ('video-only.mp4', 'first.mp4'):
                trace(Path(player).resolve(), Path(__file__).resolve().with_name(name),
                      Path(folder) / (name + Path(player).parent.name + '.log'))
        check_shader_cache(Path(folder))
