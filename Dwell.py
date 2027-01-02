"""Measure physical press length separately from delivered repeats. Local test desktop only."""
import argparse
import bisect
import csv
import json
import os
from pathlib import Path
import re
import subprocess as sp
import tempfile
import time

from Reverse import environment, prepare, ROOT, T
from hold import sender

EVENT = r'\[\s*([0-9.]+)\].*?Run command: script-binding,.*?zplayer-forward'
RESTART = r'\[\s*([0-9.]+)\].*?playback restart complete @ ([0-9.]+)'
TARGET = r'\[\s*([0-9.]+)\].*?Set property: time-pos=([0-9.]+)'


def run(exe, clip, pts, folder, ms, native):
    env = environment(folder)
    log = folder / 'hold.log'
    env['ZPLAYER_LOG'] = str(log)
    proc = sp.Popen([exe, *([] if native else ['--software']), clip], env=env, stderr=sp.DEVNULL)

    def wait(check, offset=0):
        until = time.monotonic() + 100
        while time.monotonic() < until and proc.poll() is None:
            if log.exists():
                with log.open('rb') as f:
                    f.seek(offset)
                    text = f.read().decode(errors='replace')
                if check(text):
                    return text
            time.sleep(.015)
        raise TimeoutError('player exited or missing log event')

    try:
        start = wait(lambda text: re.search(RESTART, text))
        if native != ('Using hardware decoding (d3d11va)' in start):
            raise RuntimeError('wrong decoding mode')
        send = sender(proc.pid)
        time.sleep(.2)
        send('space', True)
        send('space', False)
        wait(lambda text: 'Set property: pause -> 1' in text)
        time.sleep(.25)
        # Establish an independently known origin, even when RC3 submits
        # just one exact command and the initial press cannot be inferred.
        pos = log.stat().st_size
        send('Left', True)
        send('Left', False)
        wait(lambda text: any(float(v) == 0 for _, v in re.findall(RESTART, text)), pos)
        time.sleep(.5)
        offset = log.stat().st_size
        t = time.perf_counter()
        send('Right', True)
        try:
            time.sleep(max(0, ms / 1000 - (time.perf_counter() - t)))
        finally:
            send('Right', False)
        sent = (time.perf_counter() - t) * 1000

        def completed(text):
            events = re.findall(EVENT, text)
            restarts = re.findall(RESTART, text)
            return len(events) >= 2 and restarts and float(restarts[-1][0]) >= float(events[-1])

        wait(completed, offset)
        time.sleep(.55)
        text = wait(completed, offset)
        times = list(map(float, re.findall(EVENT, text)))
        targets = re.findall(TARGET, text)
        end, landed = map(float, re.findall(RESTART, text)[-1])
        if len(times) < 2 or not targets:
            raise ValueError('no release or target')
        steps = len(times) - 1
        goal = 3 * steps
        if goal > pts[-1]:
            raise ValueError('clip too short for delivered steps')
        expected = pts[bisect.bisect_left(pts, goal - .00001)]
        status = 'match'
        if abs(float(targets[-1][1]) - goal) > .00001 or abs(landed - expected) > .00001:
            status = 'wrong'
        if native and 'Using software decoding' in text:
            status = 'fallback'
        send('q', True)
        send('q', False)
        if proc.wait(timeout=20):
            raise RuntimeError('abnormal close')
        return [round(sent, 3),steps,json.dumps([round((v-times[0])*1000) for v in times]),
                len(targets),round((float(targets[0][0])-times[0])*1000),
                text.count('absolute+keyframes'),round((end-times[-1])*1000),
                goal,expected,landed,status]
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('output',type=Path)
    ap.add_argument('--scratch',type=Path,default=ROOT/'scratch')
    ap.add_argument('--rounds',type=int,choices=range(1,11),default=3)
    ap.add_argument('--ms',type=int,nargs='+',choices=[270,300,340],default=[270,300,340])
    ap.add_argument('--native', action='store_true')
    ap.add_argument('--exe',type=Path,nargs=2,default=[ROOT/f'{k}/zPlayer/zPlayer.exe' for k in ['RC2','RC3']])
    a=ap.parse_args()
    a.scratch.mkdir(exist_ok=True,parents=True)
    clip,ticks=prepare('stress30',a.scratch)
    pts = [tick / T for tick in ticks]
    failed=False
    with a.output.open('x',newline='') as f:
        w=csv.writer(f)
        w.writerow(['version','round','path','ms','sentMs','steps','eventTimes','exact','firstSubmitMs',
                    'previews','afterReleaseMs','goal','expected','actual','status'])
        for i in range(a.rounds):
            for ms in a.ms:
                for idx in ([1,0] if i%2 else [0,1]):
                    with tempfile.TemporaryDirectory(dir=a.scratch) as tmp:
                        try:
                            row=run(a.exe[idx].resolve(),clip.resolve(),pts,Path(tmp).resolve(),ms,a.native)
                        except Exception as exc:
                            row=['']*10+[type(exc).__name__]
                        record=[('RC2','RC3')[idx],i,'native' if a.native else 'soft',ms,*row]
                        print(*record,flush=True)
                        w.writerow(record)
                        f.flush()
                        failed |= row[-1]!='match'
    raise SystemExit(2 if failed else 0)


if __name__=='__main__':
    main()
