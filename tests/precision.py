"""Real keyboard commands on Xvfb, using the 30 fps long-GOP CI clip."""
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time


def check(exe, clip, folder):
    prefs = folder / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text('jump=3\nresume=true\nauto_update=false\n')
    log = folder / 'session.log'
    env = dict(os.environ, XDG_CONFIG_HOME=str(folder), ZPLAYER_LOG=str(log))

    def wait(pattern, offset=0):
        start = time.monotonic()
        text = ''
        while time.monotonic() - start < 10 and proc.poll() is None:
            if log.exists():
                text = log.read_bytes()[offset:].decode(errors='replace')
                if found := re.search(pattern, text):
                    return found
            time.sleep(.02)
        raise RuntimeError(f'Missing {pattern}\n{text[-1500:]}')

    def key(name, pattern):
        offset = log.stat().st_size
        sp.run(['xdotool', 'key', name], check=True)
        return wait(pattern, offset)

    restart = r'playback restart complete @ ([\d.]+)'
    proc = sp.Popen([exe, clip, clip], env=env)
    try:
        wait(restart)
        win = sp.check_output(['xdotool', 'search', '--onlyvisible', '--pid', str(proc.pid)],
                              text=True).splitlines()[0]
        sp.run(['xdotool', 'windowfocus', win], check=True)
        key('space', 'Set property: pause -> 1')
        # Let the presentation queue settle before testing single-frame steps.
        time.sleep(.3)
        origin = float(key('Right', restart)[1])
        time.sleep(.3)
        key('period', 'Run command: frame-step')
        time.sleep(.3)
        returned = float(key('comma', restart)[1])
        if abs(returned - origin) > .018:
            raise RuntimeError(f'Frame round trip drifted from {origin} to {returned}')
        key('ctrl+Up', 'Set property: file-local-options/sub-scale=1.1 -> 1')
        key('ctrl+Right', 'Set property: file-local-options/sub-delay=0.1 -> 1')
        offset = log.stat().st_size
        key('ctrl+0', 'Set property: file-local-options/sub-scale=1 -> 1')
        wait('Set property: file-local-options/sub-delay=0 -> 1', offset)
        key('ctrl+Down', 'Set property: file-local-options/sub-scale=0.9 -> 1')
        key('ctrl+Left', 'Set property: file-local-options/sub-delay=-0.1 -> 1')
        key('Next', restart)
        key('space', 'Set property: pause -> 1')
        key('ctrl+Up', 'Set property: file-local-options/sub-scale=1.1 -> 1')
        key('ctrl+Right', 'Set property: file-local-options/sub-delay=0.1 -> 1')
        if float(key('Home', restart)[1]) > .04:
            raise RuntimeError('Home missed start')
        time.sleep(.25)
        edge = log.stat().st_size
        sp.run(['xdotool', 'key', '--delay', '30', 'Left', 'Left', 'Left'], check=True)
        wait('zplayer-back', edge)
        time.sleep(.25)
        trace = log.read_bytes()[edge:].decode(errors='replace')
        if 'hr-seek, skipping to' in trace or 'playback restart complete' in trace:
            raise RuntimeError('Repeated Left at zero restarted the decoder')
        sp.run(['xdotool', 'key', '--delay', '6', 'Right', 'Right', 'Right', 'q'], check=True)
        if proc.wait(timeout=10):
            raise RuntimeError('Exit failed')
        pos = float((prefs / 'positions').read_text().split()[1])
        if abs(pos - 9.) > .05:
            raise RuntimeError(f'Expected a queued 9-second seek, saved {pos}')
        log.unlink()
        proc = sp.Popen([exe, clip], env=env)
        resumed = float(wait(restart)[1])
        if abs(pos - resumed) > .05:
            raise RuntimeError(f'Resumed at {resumed} instead of {pos}')
        print('Frame round trip', origin, returned, 'saved', pos, 'resumed', resumed)
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=5)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(tmp))
