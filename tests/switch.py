"""Alternate two local clips and verify every restart on an isolated X11 desktop."""
import argparse
import csv
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import time

import psutil


def check(args, root):
    cfg = root / 'zPlayer'
    cfg.mkdir()
    (cfg / 'settings.ini').write_text('resume=false\nauto_update=false\n')
    log = root / 'mpv.log'
    paths = [clip.resolve(strict=True) for clip in args.clips]
    if paths[0] == paths[1]:
        raise ValueError('Supply two distinct videos')
    log.touch()
    with log.open('rb') as trace, sp.Popen(
        [args.player.resolve(), *paths],
        env=dict(os.environ, XDG_CONFIG_HOME=str(root), ZPLAYER_LOG=str(log))
    ) as player:
        def x(*argv):
            return sp.check_output(['xdotool', *argv], timeout=15, text=True)

        def started(path):
            deadline = time.monotonic() + 15
            data = bytearray()
            while player.poll() is None and time.monotonic() < deadline:
                data.extend(trace.read())
                # mpv may have opened the next file before the key press.
                # Require selection of the exact file and a subsequent restart.
                selected = data.find(b'[cplayer] Playing: ' + os.fsencode(path) + b'\n')
                if selected >= 0 and b'[cplayer] playback restart complete' in data[selected:]:
                    return
                time.sleep(.02)
            raise RuntimeError(f'No restart for {path}: {data[-500:]}')

        try:
            proc = psutil.Process(player.pid)
            started(paths[0])
            win = x('search', '--sync', '--onlyvisible', '--pid', str(player.pid)).splitlines()[0]
            x('windowfocus', win, 'mousemove', '0', '0')
            writer = csv.writer(sys.stdout, lineterminator='\n')
            writer.writerow(['switch', 'file', 'elapsed_s', 'rss_mib', 'threads', 'fds'])
            begin = time.monotonic()
            for i in range(1, args.count + 1):
                trace.seek(0, 2)
                x('key', 'Next' if i % 2 else 'Prior')
                started(paths[i % 2])
                time.sleep(.1)
                writer.writerow([i, i % 2, round(time.monotonic()-begin, 3),
                                 round(proc.memory_info().rss / 2**20, 2),
                                 proc.num_threads(), proc.num_fds()])
                sys.stdout.flush()
            x('key', 'q')
            if player.wait(timeout=10):
                raise RuntimeError('Player failed to exit')
        finally:
            if player.poll() is None:
                player.kill()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('player', type=Path)
    parser.add_argument('clips', nargs=2, type=Path)
    parser.add_argument('--count', type=int, default=100)
    with tempfile.TemporaryDirectory() as folder:
        check(parser.parse_args(), Path(folder))
