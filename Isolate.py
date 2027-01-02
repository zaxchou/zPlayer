"""Fresh libmpv contexts. Diagnostic controls include the known-bad RC1 combination."""
import argparse
import csv
import ctypes as c
import math
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent
PTR, STR, INT, DOUBLE = c.c_void_p, c.c_char_p, c.c_int, c.c_double


class Event(c.Structure):
    _fields_ = [('id', INT), ('error', INT), ('userdata', c.c_uint64), ('data', PTR)]


def probe(clip, workers, extra, mode, software):
    lib = c.CDLL('libmpv.so.2' if software else str(ROOT / 'RC3/zPlayer/libmpv-2.dll'))

    def api(name, returns, *args):
        f = getattr(lib, 'mpv_' + name)
        f.argtypes, f.restype = args, returns
        return f

    def check(rc):
        if rc < 0:
            raise RuntimeError(f'mpv error {rc}')

    wait = api('wait_event', c.POINTER(Event), PTR, DOUBLE)
    prop = api('get_property_string', PTR, PTR, STR)
    free = api('free', None, PTR)
    get = api('get_property', INT, PTR, STR, INT, PTR)
    setpos = api('set_property', INT, PTR, STR, INT, PTR)
    opt = api('set_option_string', INT, PTR, STR, STR)
    destroy = api('terminate_destroy', None, PTR)
    ctx = api('create', PTR)()
    if not ctx:
        raise RuntimeError('mpv_create')

    def text(key):
        p = prop(ctx, key)
        if not p:
            return ''
        try:
            return c.string_at(p).decode()
        finally:
            free(p)

    def restart():
        deadline = time.monotonic() + 45
        while time.monotonic() < deadline:
            event = wait(ctx, .25).contents
            if event.id in (1, 7):
                raise RuntimeError('early shutdown/end')
            if event.id == 21:
                pos = DOUBLE()
                check(get(ctx, b'time-pos', 5, c.byref(pos)))
                if not software and (text(b'hwdec-current') != 'd3d11va' or
                                     text(b'video-dec-params/pixelformat') != 'd3d11' or
                                     text(b'video-out-params/pixelformat') != 'd3d11'):
                    raise RuntimeError('non-native path')
                return pos.value
        raise TimeoutError('restart')

    try:
        options = {'config': 'no', 'audio': 'no', 'pause': 'yes', 'demuxer-max-bytes': '12MiB',
                   'demuxer-max-back-bytes': '2MiB', 'demuxer-readahead-secs': '0.25'}
        if software:
            options.update(vo='null', hwdec='no')
        else:
            options.update({'vo': 'gpu', 'gpu-api': 'd3d11', 'gpu-context': 'd3d11',
                            'hwdec': 'd3d11va', 'hwdec-threads': workers})
            if extra != 'auto':
                options['hwdec-extra-frames'] = extra
        if mode == 'noframedrop':
            options['hr-seek-framedrop'] = 'no'
        for k, v in options.items():
            check(opt(ctx, k.encode(), v.encode()))
        check(api('initialize', INT, PTR)(ctx))
        args = (STR * 3)(b'loadfile', str(clip.resolve()).encode(), None)
        check(api('command', INT, PTR, c.POINTER(STR))(ctx, args))
        restart()
        steps = [79973] if mode == 'single' else [116529, 79973]
        actual = []
        for tick in steps:
            time.sleep(.075)
            check(setpos(ctx, b'time-pos', 5, c.byref(DOUBLE(tick / 12288))))
            actual.append(restart())
        print('RESULT', *actual, flush=True)
    finally:
        destroy(ctx)


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('clip', type=Path)
    p.add_argument('output', type=Path)
    p.add_argument('--child', nargs=3)
    p.add_argument('--software', action='store_true')
    a = p.parse_args()
    if a.child:
        probe(a.clip, *a.child, a.software)
        sys.exit()
    matrix = [('1', '4', 'pair')] if a.software else [
        (t, e, 'pair') for e in ('4', 'auto', '2', '3') for t in ('1', '2')
    ] + [('2', '1', 'pair'), ('2', '1', 'single'), ('1', '4', 'noframedrop'), ('2', '2', 'single'), ('1', '4', 'single')]
    fail = 0
    with a.output.open('x', newline='') as stream:
        w = csv.writer(stream)
        w.writerow(['path', 'round', 'threads', 'extra', 'mode', 'prior', 'target', 'actual', 'status'])
        for i in range(1 if a.software else 3):
            for t, e, mode in matrix:
                status, prior, last = 'error', '', ''
                try:
                    out = subprocess.check_output([sys.executable, *sys.argv, '--child', t, e, mode],
                                                  timeout=150, text=True)
                    line = next(line for line in out.splitlines() if line.startswith('RESULT '))
                    values = list(map(float, line.split()[1:]))
                    last = values[-1]
                    if mode != 'single':
                        prior = values[-2]
                    status = ('wrong-prior' if prior != '' and not math.isclose(prior, 116837 / 12288, abs_tol=.00001)
                              else 'match' if abs(last - 79973 / 12288) <= .00001 else 'wrong-frame')
                except Exception as exc:
                    print(type(exc).__name__, file=sys.stderr)
                fail += status == 'error' or ((t == '2' or a.software or mode == 'single') and status != 'match')
                w.writerow(['software' if a.software else 'd3d11va', i, '' if a.software else t,
                            '' if a.software else e, mode, prior, 79973 / 12288, last, status])
                stream.flush()
    sys.exit(2 if fail else 0)
