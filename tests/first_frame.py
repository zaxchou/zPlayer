"""Run only on an isolated 1366x768 Xvfb display. See README.md."""
import ctypes as c
import os
from pathlib import Path
import statistics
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
    # This point lies inside the first red band of the testsrc2 pattern.
    image = get_image(display, root, 230, 200, 1, 1, 0xffffffff, 2)
    color = pixel(image, 0, 0)
    destroy(image)
    return color >> 16 > 160 and color & 255 < 65


def measure(file, resources):
    if sees_video():
        raise RuntimeError("Expected a blank Xvfb display")
    start = time.perf_counter()
    app = subprocess.Popen(["target/release/swiftplay", file], stderr=subprocess.DEVNULL)
    try:
        proc = psutil.Process(app.pid)
        while not sees_video():
            if time.perf_counter() - start > 12 or app.poll() is not None:
                raise RuntimeError("No video detected")
            time.sleep(0.004)
        elapsed = round((time.perf_counter() - start) * 1000)
        if resources:
            time.sleep(2.6)
            print("RSS MiB", round(proc.memory_info().rss / 1048576, 1),
                  "CPU % (one core = 100)", proc.cpu_percent(3))
        win = subprocess.check_output(["xdotool", "search", "--name", "SwiftPlay"]).strip()
        subprocess.run(["xdotool", "windowfocus", win, "key", "q"], check=True)
        app.wait(timeout=4)
        time.sleep(0.1)
        return elapsed
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(timeout=4)


with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    sample = folder / 'sample.mp4'
    subprocess.run([
        'ffmpeg', '-loglevel', 'error', '-f', 'lavfi', '-i', 'testsrc2=size=1920x1080:rate=30',
        '-f', 'lavfi', '-i', 'anullsrc=r=48000', '-t', '12', '-c:v', 'libx264',
        '-preset', 'veryfast', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-movflags', '+faststart', sample
    ], check=True)
    (folder / 'sample.zh.srt').write_text(
        '1\n00:00:00,000 --> 00:00:11,800\n中文字幕测试  SwiftPlay\n', encoding='utf-8')
    config = folder / 'alsa.conf'
    config.write_text('pcm.!default { type null }\n')
    os.environ['ALSA_CONFIG_PATH'] = str(config)
    timings = [measure(sample, i == 5) for i in range(6)]
    print("First visible frame (ms)", timings, "warm median", statistics.median(timings[1:]))
