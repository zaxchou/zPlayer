"""Exercise native held keys on an isolated Windows desktop or Xvfb display."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time


def sender(pid):
    if os.name != 'nt':
        win = subprocess.check_output(['xdotool', 'search', '--onlyvisible', '--pid', str(pid)],
                                      text=True).splitlines()[0]
        subprocess.run(['xdotool', 'windowfocus', win], check=True)

        def send(key, down):
            subprocess.run(['xdotool', 'keydown' if down else 'keyup', key], check=True)

        return send

    import ctypes as ct
    from ctypes import wintypes as wt
    user = ct.windll.user32
    user.GetWindowThreadProcessId.argtypes = [wt.HWND, ct.POINTER(wt.DWORD)]
    user.IsWindowVisible.argtypes = [wt.HWND]
    user.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
    windows = []

    @ct.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def collect(window, _):
        owner = wt.DWORD()
        user.GetWindowThreadProcessId(window, ct.byref(owner))
        if owner.value == pid and user.IsWindowVisible(window):
            windows.append(window)
        return True

    user.EnumWindows(collect, 0)
    if len(windows) != 1:
        raise RuntimeError(f'Expected one player window, found {len(windows)}')

    def send(key, down):
        vk = {'space': 32, 'Right': 39, 'Left': 37, 'q': 81}[key]
        flags = 1 | (user.MapVirtualKeyW(vk, 0) << 16)
        if key in ('Right', 'Left'):
            flags |= 1 << 24
        if not down:
            flags |= 3 << 30
        if not user.PostMessageW(windows[0], 0x100 if down else 0x101, vk, flags):
            raise ct.WinError()

    return send


def check(player, clip, folder):
    prefs = folder / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text('jump=3\nresume=false\nauto_update=false\n')
    log = folder / 'held.log'
    env = dict(os.environ, APPDATA=str(folder), XDG_CONFIG_HOME=str(folder), ZPLAYER_LOG=str(log))
    proc = subprocess.Popen([player, clip], env=env)

    def wait_for(pattern, offset=0, count=1):
        end = time.monotonic() + 15
        text = ''
        while time.monotonic() < end and proc.poll() is None:
            if log.exists():
                text = log.read_bytes()[offset:].decode(errors='replace')
                if len(re.findall(pattern, text)) >= count:
                    return text
            time.sleep(.01)
        raise RuntimeError(f'Missing {pattern} (exit={proc.poll()})\n{text[-1800:]}')

    try:
        wait_for('playback restart complete')
        send = sender(proc.pid)
        send('space', True)
        send('space', False)
        wait_for('Set property: pause -> 1')
        time.sleep(.3)
        anchor = None
        for key, name, count, step in [('Right', 'forward', 17, 3), ('Left', 'back', 7, -3)]:
            start = log.stat().st_size
            event = rf'Run command: script-binding,.*?zplayer-{name}'
            send(key, True)
            try:
                wait_for(event, start, count)
            finally:
                send(key, False)
            time.sleep(.75)
            trace = wait_for(r'playback restart complete @', start)
            presses = len(re.findall(event, trace)) - 1  # one up event
            exact = [float(x) for x in re.findall(r'hr-seek, skipping to ([\d.]+)', trace)]
            landed = float(re.findall(r'playback restart complete @ ([\d.]+)', trace)[-1])
            if presses < count or len(exact) != 2:
                raise RuntimeError(f'{key}: steps={presses}, expected initial and final seeks, got {exact}')
            if anchor is None:
                anchor = exact[0] - step
            target = anchor + step * presses
            print(key, 'steps', presses, 'target', target, 'landed', landed, 'exact', exact)
            if max(abs(exact[-1] - target), abs(landed - target)) > .05:
                raise RuntimeError('Repeat lost its exact target')
            anchor = landed
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=5)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(tmp))
