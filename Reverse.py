"""Replay frozen RC1 requests and independent keyboard inputs. Python 3.10+, FFmpeg/FFprobe."""
import argparse
from bisect import bisect_left
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time
from hold import sender

ROOT = Path(__file__).resolve().parent
T = 12288
PAIR = [116529, 79973]
FROZEN = list(map(int, (ROOT / 'targets.txt').read_text().split()))
FINGERPRINT = {'stress30': 'dcdf4999089552f3566adf35cb27d95459dfbd56d774c4219c066e346160f967',
               'cfr24': 'da3488ee010584087ebd032f2cf1247f8115953912df75d9ce5fa2567c1b7a8e'}
PROFILES = {'default': [], 'low': ['--low-latency'], 'lean': ['--lean-gpu'],
            'direct': ['--zero-copy'], 'mapped': ['--no-zero-copy']}


def prepare(name, scratch):
    src = ROOT / 'clips/hevc-7680x4320.mp4'
    clip = scratch / (name + '.mp4')
    if not clip.exists():
        flags = ['4', '-itsscale', '0.8'] if name == 'stress30' else ['3']
        sp.run(['ffmpeg', '-nostdin', '-v', 'error', '-stream_loop', *flags, '-i', src,
                '-map', '0:v:0', '-c', 'copy', '-an', clip], check=True)
    p = json.loads(sp.check_output(['ffprobe', '-v', 'error', '-show_entries',
                                    'packet=pts,flags:stream=time_base,width,height,codec_name',
                                    '-of', 'json', clip]))
    v = p['streams'][0]
    if (v['codec_name'], v['width'], v['height']) != ('hevc', 7680, 4320):
        raise ValueError('unexpected video')
    return clip, timeline(p, name)


def timeline(p, name):
    pts = sorted((i['pts'], 'K' in i['flags']) for i in p['packets'])
    if (p['streams'][0]['time_base'] != '1/12288' or
            hashlib.sha256(repr(pts).encode()).hexdigest() != FINGERPRINT[name]):
        raise ValueError('Different PTS/keyframes. Check FFmpeg version before comparing.')
    return [i for i, _ in pts]


def environment(folder):
    env = dict(os.environ, APPDATA=str(folder), LOCALAPPDATA=str(folder), XDG_CONFIG_HOME=str(folder))
    for key in ['ZPLAYER_LOG', 'ZPLAYER_REPLAY_SEEKS']:
        env.pop(key, None)
    for profile in ('zPlayer', 'zPlayer-Dev'):
        prefs = folder / profile
        prefs.mkdir(exist_ok=True)
        (prefs / 'settings.ini').write_text('jump=3\nresume=false\nauto_update=false\n')
    return env


def replay(exe, clip, folder, profile, targets):
    env = environment(folder)
    env['ZPLAYER_REPLAY_SEEKS'] = ','.join(str(n / T) for n in targets)
    run = sp.run([exe, '--measure-seek', *PROFILES[profile], clip], capture_output=True,
                 env=env, timeout=90 + 12 * len(targets), check=True)
    lines = run.stdout.decode(errors='replace').splitlines()
    fields = [dict(re.findall(r'(\w+)=([^\s]+)', line)) for line in lines]
    info = next(r for r in fields if 'restart_ms' in r)
    rows = [r for r in fields if 'landed_s' in r]
    if len(rows) != len(targets):
        raise ValueError('unexpected sample count / wrong build')
    for r, n in zip(rows, targets):
        if not abs(float(r['target_s']) - n / T) <= 1e-6:
            raise ValueError('wrong request')
        path_ok = (info['hwdec'] == r['decoder'] == 'd3d11va' and
                   info.get('surface') == r.get('seek_surface') == 'd3d11' and
                   info.get('hwdec_threads') == '2' and
                   info.get('extra_frames') == ('1' if profile == 'lean' else '2') and
                   info.get('swapchain_depth') == ('1' if profile in ('lean','low') else '2') and
                   info.get('zero_copy_requested') == ('true' if profile == 'direct' else 'false'))
        if profile == 'software':
            path_ok = info['hwdec'] == r['decoder'] == 'no'
        yield n / T, float(r['landed_s']), float(r['seek_ms']), info, path_ok


def keys(exe, clip, folder, profile, count):
    env = environment(folder)
    log = folder / 'keys.log'
    env['ZPLAYER_LOG'] = str(log)
    proc = sp.Popen([exe, *PROFILES[profile], clip], env=env, stderr=sp.DEVNULL)

    def wait(pattern, offset=0):
        until = time.monotonic() + 75
        while proc.poll() is None and time.monotonic() < until:
            if log.exists():
                with log.open('rb') as f:
                    f.seek(offset)
                    text = f.read().decode(errors='replace')
                if re.search(pattern, text):
                    return text
            time.sleep(.012)
        raise RuntimeError('no event: ' + pattern)

    try:
        event = r'playback restart complete @ ([\d.]+)'
        initial = wait(event)
        hardware = 'Using hardware decoding (d3d11va)' in initial
        native = os.name == 'nt'
        if native and not hardware:
            raise RuntimeError('no D3D11VA in playback log')
        if native and profile == 'lean':
            for key, value in [('hwdec-threads', 2), ('hwdec-extra-frames', 1)]:
                if f'file-local-options/{key}={value} -> 1' not in initial:
                    raise RuntimeError(f'check actual {key} in debug log')
        send = sender(proc.pid)
        time.sleep(.18)
        send('space', True)
        send('space', False)
        wait('Set property: pause -> 1')
        time.sleep(.2)
        origin = None
        for i in range(count):
            offset = log.stat().st_size
            start = time.monotonic()
            key = 'Right' if i % 10 < 5 else 'Left'
            send(key, True)
            send(key, False)
            text = wait(event, offset)
            ms = (time.monotonic() - start) * 1000
            hits = re.findall(r'hr-seek, skipping to ([\d.]+)', text)
            if len(hits) != 1:
                raise RuntimeError('expected one precise seek')
            target, actual = float(hits[0]), float(re.search(event, text)[1])
            if origin is None:
                origin = target - 3
            goal = origin + 3 * (5 - abs((i + 1) % 10 - 5))
            if native and 'Using software decoding' in text:
                raise RuntimeError('hardware decoder fell back')
            yield target, actual, ms, {'goal': goal, 'hwdec': 'd3d11va' if hardware else 'no'}, abs(target - goal) < 1e-5
            time.sleep(.070)
        send('q', True)
        send('q', False)
        if proc.wait(timeout=15):
            raise RuntimeError('player exit')
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()


def main():
    p = argparse.ArgumentParser()
    p.add_argument('output', type=Path)
    p.add_argument('--scratch', type=Path, default=ROOT / 'scratch')
    p.add_argument('--rounds', type=int, choices=range(1, 11), default=3)
    p.add_argument('--mode', choices=['pair', 'frozen', 'keys', 'prepare'], default='pair')
    p.add_argument('--profile', choices=list(PROFILES) + ['software', 'all'], default='default')
    p.add_argument('--exe', type=Path, default=ROOT / 'RC3/zPlayer/zPlayer.exe')
    a = p.parse_args()
    if len(FROZEN) != 100 or FROZEN[26:28] != PAIR:
        raise ValueError('frozen sequence')
    a.scratch.mkdir(parents=True, exist_ok=True)
    samples = {k: prepare(k, a.scratch) for k in FINGERPRINT}
    if a.mode == 'prepare':
        print('Verified both timelines and keyframes')
        return
    if a.mode == 'keys' and a.profile not in ('default', 'lean'):
        p.error('keys measures default or lean. Verify decoder via log and app replay.')
    PROFILES['software'] = ['--software']
    profiles = list(PROFILES)[:-1] if a.profile == 'all' else [a.profile]
    failures = 0
    with a.output.open('x', newline='') as f:
        w = csv.writer(f)
        w.writerow(['profile','mode','clip','round','i','target','goal','expected','actual','ms',
                    'decoder','surface','threads','extra','depth','status'])
        for i in range(a.rounds):
            for profile in profiles:
                for label, (clip, pts) in samples.items():
                    if a.mode != 'keys' and label != 'stress30':
                        continue
                    print(a.mode, label, profile, i, flush=True)
                    with tempfile.TemporaryDirectory(dir=a.scratch) as tmp:
                        params = (a.exe.resolve(), clip.resolve(), Path(tmp).resolve(), profile)
                        if a.mode == 'keys':
                            rows = keys(*params, 100)
                        else:
                            rows = replay(*params, PAIR if a.mode == 'pair' else FROZEN)
                        for j, (target, actual, ms, info, valid) in enumerate(rows):
                            expected = pts[bisect_left(pts, target*T - T*.00001)] / T
                            status = ('wrong-frame' if not abs(actual - expected) < .00001 else
                                      'match' if valid else 'drift' if 'goal' in info else 'path')
                            failures += status != 'match'
                            w.writerow([profile,a.mode,label,i,j,target,info.get('goal'),expected,actual,
                                        round(ms,3),info.get('hwdec'),info.get('surface'),
                                        info.get('hwdec_threads'),info.get('extra_frames'),
                                        info.get('swapchain_depth'),status])
                            f.flush()
    print('Mismatches:', failures)
    sys.exit(2 if failures else 0)


if __name__ == '__main__':
    main()
