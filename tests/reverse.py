"""Check opposite tap cancellation on a paused 8K software stream on Windows or Xvfb."""
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time

from hold import sender
from seek import stamp, wait_for


def run(player, clip, folder):
    prefs = folder / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text('jump=3\nresume=false\nauto_update=false\n')
    log = folder / 'pair.log'
    env = dict(os.environ, APPDATA=str(folder), XDG_CONFIG_HOME=str(folder), ZPLAYER_LOG=str(log))
    proc = sp.Popen([player, clip], env=env, stderr=sp.DEVNULL)
    try:
        wait_for(log, 'playback restart complete', proc)
        send = sender(proc.pid)

        def tap(key):
            send(key, True)
            send(key, False)

        tap('space')
        wait_for(log, 'Set property: pause -> 1', proc)
        time.sleep(.5)
        offset = log.stat().st_size
        sent = time.monotonic()
        tap('Right')
        time.sleep(.025)
        elapsed_ms = 1000 * (time.monotonic() - sent)
        tap('Left')
        wait_for(log, 'zplayer-back', proc, offset)
        time.sleep(.8)
        recent = log.read_bytes()[offset:].decode(errors='replace')
        exact = recent.count('Set property: time-pos=')
        previews = recent.count('absolute+keyframes')
        # Distinguish a late sender or stalled decoder from an early submission.
        # No timing-based skips: both an exact seek and a preview still fail.
        events = [line for line in recent.splitlines() if re.search(
            r'zplayer-(forward|back)|Set property: time-pos=|absolute[+]keyframes|hr-seek, skipping to|playback restart complete', line)]
        times = [next((stamp(line) for line in events if name in line and line.startswith('[')), None)
                 for name in ('zplayer-forward', 'zplayer-back')]
        received = 'unknown' if None in times else round(1000 * (times[1] - times[0]), 1)
        print(player.name, 'paired taps, exact', exact, 'preview', previews,
              'sent_ms', round(elapsed_ms, 1), 'received_ms', received, flush=True)
        if 'zplayer-forward' not in recent or exact or previews or 'hr-seek, skipping to' in recent:
            print(*events[:24], sep='\n', flush=True)
            raise RuntimeError('Expected two taps to cancel before submission')
        # A subsequent unpaired tap must still reach a distinct frame.
        offset = log.stat().st_size
        tap('Right')
        wait_for(log, r'playback restart complete @ 3\.', proc, offset)
        recent = log.read_bytes()[offset:].decode(errors='replace')
        target = float(re.search(r'hr-seek, skipping to ([0-9.]+)', recent)[1])
        landed = float(re.search(r'playback restart complete @ ([0-9.]+)', recent)[1])
        if abs(target - landed) > .04:
            raise RuntimeError((target, landed))
        print('Single tap', target, landed)
        tap('q')
        if proc.wait(timeout=10):
            raise RuntimeError('Exit failed')
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=8)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as work:
        run(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(work))
