"""Drive a paused 240 s clip under Xvfb and verify the resulting mpv commands."""
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time


def check(binary, clip, work):
    log = work / 'mpv.log'
    prefs = work / 'zPlayer'
    prefs.mkdir()
    (prefs / 'settings.ini').write_text('resume=true\nauto_update=false\n')
    proc = sp.Popen([binary, clip], env=dict(os.environ, XDG_CONFIG_HOME=str(work),
                                             ZPLAYER_LOG=str(log)))

    def wait(pattern, start=0):
        end = time.monotonic() + 10
        data = ''
        while time.monotonic() < end and proc.poll() is None:
            if log.exists():
                data = log.read_bytes()[start:].decode(errors='replace')
                if match := re.search(pattern, data):
                    return match
            time.sleep(.03)
        raise RuntimeError(f'Expected {pattern}, last events {data[-1100:]}')

    def x(*args):
        sp.run(['xdotool', *map(str, args)], timeout=6, check=True)

    def move(xpos, ypos):
        x('mousemove', '--window', win, xpos, ypos)
        time.sleep(.2)

    try:
        wait('playback restart complete')
        win = sp.check_output(['xdotool', 'search', '--onlyvisible', '--pid', str(proc.pid)],
                              text=True).splitlines()[0]
        x('windowfocus', win, 'windowsize', win, 1100, 680, 'key', 'space')
        wait('Set property: pause -> 1')
        time.sleep(.5)
        start = log.stat().st_size
        for xpos in [140, 328]:
            move(xpos, 628)
            x('click', 1)
            time.sleep(.3)
        move(295, 584)
        x('mousedown', 1)
        time.sleep(.2)
        move(550, 584)
        wait('absolute-percent[+]keyframes', start)
        move(550, 575)
        move(805, 584)
        wait(r'playback restart complete @ 180\.0', start)
        before_release = log.stat().st_size
        x('mouseup', 1)
        wait('zplayer-button', before_release)
        time.sleep(.35)
        if b'Set property: time-pos=' in log.read_bytes()[before_release:]:
            raise RuntimeError('Repeated a paused preview already at exactly 180 s')
        data = log.read_bytes()[start:].decode(errors='replace')
        previews = data.count('absolute-percent+keyframes')
        if previews != 2 or 'Set property: pause' in data:
            raise RuntimeError(f'Unexpected preview count {previews} or accidental pause toggle')
        print('Toolbar stayed paused, two distinct previews, released at 180 s')
        # Primary jump controls follow the same five-second step as the keyboard.
        for xpos, second in [(254, 175), (302, 180)]:
            move(xpos, 628)
            before = log.stat().st_size
            x('click', 1)
            wait(f'playback restart complete @ {second}[.]0', before)
        print('Backward and forward buttons returned to 180 s')
        # A second click on the very same paused frame must not cause a
        # second full GOP decode. A neighbouring pixel must still seek.
        move(805,584)
        before = log.stat().st_size
        x('click', 1)
        wait('zplayer-button', before)
        time.sleep(.35)
        if b'Set property: time-pos=' in log.read_bytes()[before:]:
            raise RuntimeError('Duplicate seek at the current frame')
        move(806,584)
        before = log.stat().st_size
        x('click', 1)
        wait('Set property: time-pos=', before)
        wait('playback restart complete @', before)
        print('Identical frame reused, adjacent pixel still seeks')
        # Only three different keyframes cover these eight positions.
        # Wait for each new frame before traversing its already known interval.
        move(295, 584)
        x('mousedown', 1)
        time.sleep(.2)
        start = log.stat().st_size
        for pos, frame in [(587, 120), (581, None), (572, None), (565, None),
                           (640, 140), (629, 130), (624, None), (620, None)]:
            before = log.stat().st_size
            move(pos, 584)
            if frame:
                wait(f'playback restart complete @ {frame}[.]0', before)
        release = log.stat().st_size
        x('mouseup', 1)
        match = wait(r'playback restart complete @ ([0-9.]+)', release)
        count = log.read_bytes()[start:release].count(b'absolute-percent+keyframes')
        if count != 3 or abs(float(match[1]) - 240 * 580 / 1020) > .05:
            raise RuntimeError(f'Drag emitted {count} previews and landed at {match[1]}')
        print('Eight pointer positions, three keyframes, exact release at', match[1])
        # At 100% scale the 770x540 window uses native logical units. The speed menu
        # is right-aligned here. Its second row, second column is 1.5x.
        x('windowsize', win, 770, 540)
        time.sleep(.45)
        move(652, 488)
        x('click', 1)
        # Set a default from the footer, then temporarily pick another rate.
        move(550, 388)
        x('click', 1)
        move(452, 287)
        start = log.stat().st_size
        x('click', 1)
        wait(r'Set property: speed=1[.]25', start)
        time.sleep(.2)
        move(652, 488)
        x('click', 1)
        move(536, 287)
        start = log.stat().st_size
        x('click', 1)
        wait(r'Set property: speed=1[.]5', start)
        time.sleep(.2)
        x('key', 'BackSpace')
        wait(r'Set property: speed=1 ->', start)
        if 'default_speed=1.25' not in (prefs / 'settings.ini').read_text().splitlines():
            raise RuntimeError('Temporary rate or Backspace overwrote the default')
        move(652, 488)
        x('click', 1)
        move(550, 388)
        x('click', 1)
        move(640, 388)
        x('click', 1)
        time.sleep(.25)
        if 'default_speed=' in (prefs / 'settings.ini').read_text():
            raise RuntimeError('Default speed was not cleared')
        x('key', 'Escape')
        print('Compact picker saves and clears the default independently of temporary changes')
        # Grab the compact timeline, resize while held and release at
        # five pixels past the new midpoint, between keyframes. The video must stay paused.
        move(200, 444)
        x('mousedown', 1)
        time.sleep(.15)
        x('windowsize', win, 1100, 680)
        time.sleep(.2)
        move(555, 584)
        release = log.stat().st_size
        x('mouseup', 1)
        wait('Set property: time-pos=121', release)
        actual = float(wait(r'playback restart complete @ ([0-9.]+)', release)[1])
        if abs(actual - 240 * 515 / 1020) > .05:
            raise RuntimeError(f'Missed resized target, got {actual}')
        print('Resized mid-drag, released at', actual)
        # Release and quit in one input batch. A slow decoder can still be
        # showing the preceding keyframe when zPlayer handles the close.
        move(550, 584)
        x('mousedown', 1)
        time.sleep(.12)
        move(620, 584)
        x('mouseup', 1, 'key', 'q')
        if proc.wait(timeout=8):
            raise RuntimeError('Exit failed')
        saved = float((prefs / 'positions').read_text().split()[1])
        if abs(saved - 240 * 580 / 1020) > .05:
            raise RuntimeError(f'Saved preview instead of the pointer target: {saved}')
        print('Immediate exit after drag saved', saved)
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=6)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as folder:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(folder))
