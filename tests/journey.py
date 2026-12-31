"""Exercise playback, persistence, and resume across two real GUI processes."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

from hold import sender


def check(player, clip, folder):
    prefs = folder / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text(
        'language=en\nresume=true\njump=5\nclear_playlist=false\nauto_update=false\n')
    # Duplicate basenames in different paths must not collapse into one identity.
    second = folder / 'part 2' / clip.name
    second.parent.mkdir()
    shutil.copyfile(clip, second)
    if os.name == 'nt':
        with (prefs / 'settings.ini').open('a') as file:
            file.write('zero_copy=true\ngpu_queue=2\n')
    restart = r'playback restart complete @ ([\d.]+)'

    def wait(pattern, offset=0):
        deadline = time.monotonic() + 20
        text = ''
        while time.monotonic() < deadline and app.poll() is None:
            if log.exists():
                text = log.read_bytes()[offset:].decode(errors='replace')
                if match := re.search(pattern, text):
                    return match
            time.sleep(.025)
        raise RuntimeError(f'Expected {pattern}, exit={app.poll()}\n{text[-1500:]}')

    def key(name):
        start = log.stat().st_size
        send(name, True)
        send(name, False)
        return start

    for attempt in range(2):
        log = folder / f'play-{attempt}.log'
        env = dict(os.environ, APPDATA=str(folder), XDG_CONFIG_HOME=str(folder),
                   ZPLAYER_LOG=str(log))
        files = [clip, second] if attempt == 0 else []
        app = subprocess.Popen([player, *files], env=env)
        try:
            if attempt:
                wait('drag-and-drop=append')
                time.sleep(.65)
                if re.search(restart, log.read_text(errors='replace')):
                    raise RuntimeError('Restoring the list unexpectedly started playback')
                send = sender(app.pid)
                key('space')
            initial = float(wait(restart)[1])
            if not attempt and os.name == 'nt':
                events = log.read_text(errors='replace')
                for option in ('d3d11va-zero-copy=true', 'swapchain-depth=1', 'hwdec-extra-frames=5'):
                    applied = events.find(f'Set property: {option} -> 1')
                    if not 0 <= applied < events.find('playback restart complete'):
                        raise RuntimeError(f'{option} did not precede playback')
            send = sender(app.pid)
            wait('Set property: pause -> 1', key('space'))
            if attempt == 0:
                time.sleep(.3)
                first = float(wait(restart, key('Right'))[1])
                time.sleep(.3)
                landed = float(wait(restart, key('Right'))[1])
                if first < 4.95 or abs(landed - first - 5) > .05:
                    raise RuntimeError(f'Unexpected seek sequence {first}, {landed}')
            elif abs(saved - initial) > .05:
                raise RuntimeError(f'Expected resume at {saved}, got {initial}')
            key('q')
            if app.wait(timeout=15):
                raise RuntimeError('Unclean exit')
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=5)
        rows = (prefs / 'playlist.txt').read_text(encoding='utf-8').splitlines()
        if list(map(Path, rows)) != [clip, second]:
            raise RuntimeError(f'Playlist mismatch: {rows}')
        saved = float((prefs / 'positions').read_text().split()[1])
        if attempt == 0 and abs(saved - landed) > .05:
            raise RuntimeError(f'Expected position near {landed}, got {saved}')
    print(f'Playlist preserved, landed at {landed}, resumed at {initial}')
    # Test directory expansion on the same native binary, not a mocked reader.
    album = folder / "Season 1"
    album.mkdir()
    episodes = [album / f"Episode {i}.mkv" for i in (2, 3, 10)]
    for dest in reversed(episodes):
        shutil.copyfile(clip, dest)
    (album / "nested").mkdir()
    (album / "cover.jpg").touch()
    (album / "readme.txt").touch()
    log = folder / "folder.log"
    app = subprocess.Popen([player, "--folder", album], env=dict(env, ZPLAYER_LOG=str(log)))
    try:
        wait(restart)
        send = sender(app.pid)
        key('q')
        if app.wait(timeout=15):
            raise RuntimeError("Directory playback exit failed")
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(timeout=5)
    rows = (prefs / "playlist.txt").read_text(encoding="utf-8").splitlines()
    if list(map(Path, rows)) != episodes:
        raise RuntimeError(f"Directory order mismatch: {rows}")
    print("Folder order and media filtering passed")


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as temp:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(temp))
