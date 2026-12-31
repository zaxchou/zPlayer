"""Inspect only repository fixtures on the disposable Windows desktop."""
from pathlib import Path
import os
import re
import subprocess
import tempfile


def trace(exe, video, log):
    env = dict(os.environ, ZPLAYER_LOG=str(log))
    result = subprocess.run([exe, '--probe', video], env=env, timeout=35,
                            check=True, capture_output=True, text=True)
    print(exe.parent.name, video.name, result.stdout.strip())
    previous = 0
    for line in log.read_text(errors='replace').splitlines():
        match = re.match(r'^\[\s*(\d+\.\d+)\]', line)
        if not match:
            continue
        stamp = float(match[1])
        gap = stamp - previous
        previous = stamp
        if gap >= .005 or re.search(r'(VO:|AO:|playback restart complete|shader cache|Using cached|Using D3D11|WARP)', line):
            print(f'{gap*1000:.1f} ms', line[:170])


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as folder:
        for player in ('baseline/zPlayer/zPlayer.exe', 'candidate/zPlayer.exe'):
            for name in ('video-only.mp4', 'first.mp4'):
                trace(Path(player).resolve(), Path(__file__).resolve().with_name(name),
                      Path(folder) / (name + Path(player).parent.name + '.log'))
