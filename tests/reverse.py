"""Check opposite tap cancellation on a paused 8K software stream under Xvfb."""
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time

from seek import wait_for, x


def run(player, clip, folder):
    prefs = folder / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text('jump=3\nresume=false\nauto_update=false\n')
    log = folder / 'pair.log'
    env = dict(os.environ, XDG_CONFIG_HOME=str(folder), ZPLAYER_LOG=str(log))
    proc = sp.Popen([player, clip], env=env, stderr=sp.DEVNULL)
    try:
        wait_for(log, 'playback restart complete', proc)
        win = x('search', '--onlyvisible', '--pid', str(proc.pid)).splitlines()[0]
        x('windowfocus', win, 'key', 'space')
        wait_for(log, 'Set property: pause -> 1', proc)
        time.sleep(.5)
        offset = log.stat().st_size
        x('key', '--delay', '25', 'Right', 'Left')
        wait_for(log, 'zplayer-back', proc, offset)
        time.sleep(.8)
        recent = log.read_bytes()[offset:].decode(errors='replace')
        exact = recent.count('Set property: time-pos=')
        previews = recent.count('absolute+keyframes')
        print(player.name, 'paired taps, exact', exact, 'preview', previews, flush=True)
        if 'zplayer-forward' not in recent or exact or previews:
            raise RuntimeError('Expected two taps to cancel before submission')
        # A subsequent unpaired tap must still reach a distinct frame.
        offset = log.stat().st_size
        x('key', 'Right')
        wait_for(log, r'playback restart complete @ 3\.', proc, offset)
        recent = log.read_bytes()[offset:].decode(errors='replace')
        target = float(re.search(r'hr-seek, skipping to ([0-9.]+)', recent)[1])
        landed = float(re.search(r'playback restart complete @ ([0-9.]+)', recent)[1])
        if abs(target - landed) > .04:
            raise RuntimeError((target, landed))
        print('Single tap', target, landed)
        x('key', 'q')
        if proc.wait(timeout=10):
            raise RuntimeError('Exit failed')
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=8)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as work:
        run(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(work))
