"""Sample a complete playback run. --measure uses mpv's timed null audio output."""
import csv
from pathlib import Path
import subprocess as sp
import sys
import time

import psutil


def run(exe, clip):
    start = time.monotonic()
    child = sp.Popen([exe, '--measure', clip], stdout=sp.PIPE, text=True)
    peak = cpu = 0
    try:
        proc = psutil.Process(child.pid)
        while child.poll() is None:
            try:
                with proc.oneshot():
                    peak = max(peak, proc.memory_info().rss)
                    t = proc.cpu_times()
                    cpu = max(cpu, t.user + t.system)
            except psutil.NoSuchProcess:
                break
            if time.monotonic() - start > 90:
                raise TimeoutError(clip)
            time.sleep(.025)
        output = child.communicate(timeout=3)[0]
        if child.returncode:
            raise RuntimeError(f'{exe} {clip} failed ({child.returncode})')
        d = dict(item.split('=', 1) for item in output.split())
        return [
            Path(exe).name, clip.stem, d['width'], d['height'],
            d['restart_ms'], d['play_s'], d['frames'], d['vo_drop'], d['decoder_drop'],
            round(peak / 1048576, 1), round(cpu, 2), d['vo'], d['hwdec']
        ]
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()


if __name__ == '__main__':
    directory = Path(sys.argv[1])
    binaries = sys.argv[2:] or ['target/release/zplayer']
    clips = sorted(p for p in directory.glob('*.mp4') if not p.name.endswith('.part.mp4'))
    if not clips:
        raise SystemExit('No MP4 clips found')
    writer = csv.writer(sys.stdout, lineterminator='\n')
    writer.writerow(('player clip width height restart_ms play_s frames vo_drop '
                     'decoder_drop peak_rss_mib cpu_s vo hwdec').split())
    for clip in clips:
        for binary in binaries:
            writer.writerow(run(binary, clip))
            sys.stdout.flush()
