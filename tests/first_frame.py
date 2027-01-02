"""Run only on an isolated 1366x768 Xvfb display. See README.md."""
import ctypes as c
import os
from pathlib import Path
import statistics
import sys
import subprocess
import tempfile
import time

import psutil


def bind(func, returns, *args):
    func.argtypes = args
    func.restype = returns
    return func


ptr = c.c_void_p
lib = c.CDLL("libX11.so.6")
display = bind(lib.XOpenDisplay, ptr, ptr)(None)
if not display:
    raise RuntimeError("Missing Xvfb display")
root = bind(lib.XDefaultRootWindow, c.c_ulong, ptr)(display)
get_image = bind(lib.XGetImage, ptr, ptr, c.c_ulong, c.c_int, c.c_int,
                 c.c_uint, c.c_uint, c.c_ulong, c.c_int)
pixel = bind(lib.XGetPixel, c.c_ulong, ptr, c.c_int, c.c_int)
destroy = bind(lib.XDestroyImage, None, ptr)


def sees_video():
    # Probe the same red band at the old and the adaptive window size.
    # Exclude desktop pixels and do not use the presence of a window as a frame.
    for x in (230, 355):
        image = get_image(display, root, x, 200, 1, 1, 0xffffffff, 2)
        color = pixel(image, 0, 0)
        destroy(image)
        if color >> 16 > 160 and color & 255 < 65:
            return True
    return False


def measure(file, binary):
    if sees_video():
        raise RuntimeError("Expected a blank Xvfb display")
    start = time.perf_counter()
    app = subprocess.Popen([binary, file], stderr=subprocess.DEVNULL)
    try:
        proc = psutil.Process(app.pid)
        while not sees_video():
            if time.perf_counter() - start > 12 or app.poll() is not None:
                raise RuntimeError("No video detected")
            time.sleep(0.004)
        elapsed = round((time.perf_counter() - start) * 1000)
        time.sleep(2.6)
        rss = round(proc.memory_info().rss / 1048576, 1)
        cpu = proc.cpu_percent(3)
        win = subprocess.check_output(["xdotool", "search", "--name", "z[Pp]layer|SwiftPlay"]).strip()
        subprocess.run(["xdotool", "windowfocus", win, "key", "q"], check=True)
        app.wait(timeout=4)
        time.sleep(0.1)
        return elapsed, rss, cpu
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(timeout=4)


with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    # Always start the same frame and leave the user's preferences untouched.
    os.environ['XDG_CONFIG_HOME'] = str(folder / 'config')
    prefs = folder / 'config' / 'zPlayer'
    prefs.mkdir(parents=True)
    (prefs / 'settings.ini').write_text('resume=false\nremember_volume=false\n')
    sample = folder / 'sample.mp4'
    subprocess.run([
        'ffmpeg', '-loglevel', 'error', '-f', 'lavfi', '-i', 'testsrc2=size=1920x1080:rate=30',
        '-f', 'lavfi', '-i', 'anullsrc=r=48000', '-t', '12', '-c:v', 'libx264',
        '-preset', 'veryfast', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-movflags', '+faststart', sample
    ], check=True)
    (folder / 'sample.zh.srt').write_text(
        '1\n00:00:00,000 --> 00:00:11,800\n中文字幕测试  zPlayer\n', encoding='utf-8')
    config = folder / 'alsa.conf'
    config.write_text('pcm.!default { type null }\n')
    os.environ['ALSA_CONFIG_PATH'] = str(config)
    players = sys.argv[1:] or ['target/release/zplayer']
    results = {binary: [] for binary in players}
    print('binary | first frame (ms) | RSS (MiB) | CPU % (one core = 100)')
    for i in range(6):
        for binary in (players if i % 2 == 0 else reversed(players)):
            row = measure(sample, binary)
            print(binary, *row, flush=True)
            results[binary].append(row)
    for binary, rows in results.items():
        print(binary, 'median', *(round(statistics.median(values), 2) for values in zip(*rows)))
