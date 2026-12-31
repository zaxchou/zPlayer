"""Compare two players on an isolated Xvfb display using tests/fixtures.sh clips."""
import argparse
import csv
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time


def x(*args):
    return sp.check_output(['xdotool', *args], text=True).strip()


def wait_for(log, pattern, proc, offset=0):
    deadline = time.monotonic() + 40
    while time.monotonic() < deadline:
        if log.exists() and re.search(pattern, log.read_bytes()[offset:].decode(errors='replace')):
            return
        if proc.poll() is not None:
            break
        time.sleep(.01)
    raise RuntimeError(f'No {pattern} in {log}')


def stamp(line):
    return float(line.split(']')[0].lstrip('[ '))


def measure(player, video, target, folder, out, delay_ms):
    import psutil
    log = folder / 'mpv.log'
    log.write_text('')
    env = dict(os.environ, XDG_CONFIG_HOME=str(folder), ZPLAYER_LOG=str(log))
    proc = sp.Popen([player, video], env=env, stderr=sp.DEVNULL)
    task = psutil.Process(proc.pid)

    def cpu():
        return sum(task.cpu_times()[:2])

    try:
        wait_for(log, 'playback restart complete', proc)
        win = x('search', '--onlyvisible', '--name', 'zPlayer').splitlines()[0]
        x('windowfocus', win, 'key', 'space')
        # A busy 8K decoder may take longer than 350 ms to receive Space.
        wait_for(log, 'Set property: pause -> 1', proc)
        time.sleep(.35)
        for key, count, pos in [('Right', target // 3, target), ('Left', (target-9)//3, 9)]:
            before = cpu()
            offset = log.stat().st_size
            x('key', '--delay', str(delay_ms), *([key]*count))
            end = time.monotonic()
            wait_for(log, rf'playback restart complete @ {pos}\.', proc, offset)
            delay = round((time.monotonic()-end)*1000)
            time.sleep(.2)
            lines = log.read_bytes()[offset:].decode(errors='replace').splitlines()
            start = next(stamp(l) for l in lines if 'Run command: script-' in l and ('forward' in l or 'back' in l))
            completed = [l for l in lines if 'playback restart complete @' in l]
            final = float(completed[-1].split('@ ')[1].split(',')[0])
            precise = [l for l in lines if 'hr-seek, skipping to' in l]
            requested = float(precise[-1].split()[-1])
            if not pos <= final < pos + 1 or abs(requested-final) > .05:
                raise RuntimeError(f'Missed target {pos}: requested {requested}, got {final}')
            out.writerow([player.name, video.name, key, count, round((stamp(completed[0])-start)*1000),
                          delay, round(cpu()-before, 3), len(precise), requested, final])
            sys.stdout.flush()
        x('key', 'q')
        proc.wait(timeout=8)
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('clips', type=Path)
    parser.add_argument('players', type=Path, nargs='+')
    parser.add_argument('--rounds', type=int, default=4)
    parser.add_argument('--codec', choices=['avc', 'hevc'], default='avc')
    parser.add_argument('--size', choices=['3840x2160', '7680x4320'])
    parser.add_argument('--delay-ms', type=int, default=30)
    args = parser.parse_args()
    if args.delay_ms < 1:
        parser.error('A positive delay is required')
    out = csv.writer(sys.stdout, lineterminator='\n')
    out.writerow('player clip key count first_restart_ms settle_ms cpu_s hr_seeks target landed'.split())
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / 'zPlayer').mkdir()
        (folder / 'zPlayer/settings.ini').write_text('jump=3\nresume=false\nremember_volume=false\n')
        for size, target, loops in [('3840x2160', 33, 7), ('7680x4320', 15, 3)]:
            if args.size and args.size != size:
                continue
            video = folder / f'{args.codec}-{size}.mp4'
            sp.run(['ffmpeg', '-v', 'error', '-stream_loop', str(loops), '-i',
                    args.clips / video.name, '-c', 'copy', video], check=True)
            for i in range(args.rounds):
                for player in (args.players if i % 2 == 0 else reversed(args.players)):
                    measure(player.resolve(), video, target, folder, out, args.delay_ms)
            video.unlink()


if __name__ == '__main__':
    main()
