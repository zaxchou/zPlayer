"""Run only on a disposable Windows desktop with the pinned comparison packages."""
import ctypes as ct
from ctypes import wintypes as wt
from itertools import permutations
from pathlib import Path
import os
import statistics
import subprocess
import time
import tempfile

user = ct.windll.user32
gdi = ct.windll.gdi32
user.SetProcessDPIAware()
user.GetDC.restype = wt.HDC
gdi.GetPixel.argtypes = (wt.HDC, ct.c_int, ct.c_int)
gdi.GetPixel.restype = wt.DWORD
user.ReleaseDC.argtypes = (wt.HWND, wt.HDC)
user.GetWindowRect.argtypes = (wt.HWND, ct.POINTER(wt.RECT))
user.GetWindowThreadProcessId.argtypes = (wt.HWND, ct.POINTER(wt.DWORD))
user.IsWindowVisible.argtypes = (wt.HWND,)
callback = ct.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
monitor = (user.GetSystemMetrics(0), user.GetSystemMetrics(1))
dc = user.GetDC(None)
sample = "first.mp4" if os.getenv("WITH_AUDIO") == "true" else "video-only.mp4"
clip = Path(__file__).with_name(sample).resolve()
players = {
    "zPlayer": ["zPlayer/zPlayer.exe"],
    "PotPlayer": ["pot/PotPlayerMini64.exe"],
    "VLC": ["vlc/vlc.exe", "--no-qt-privacy-ask", "--no-qt-updates-notif"],
}


files = [clip]
if os.getenv("ZPLAYER_AB") == "1":
    count = int(os.getenv("ZPLAYER_QUEUE_SIZE", "1"))
    if not 1 <= count <= 200:
        raise ValueError('Expected 1 to 200 files')
    files = [clip] * count
    print("Queue length", count)
    players = {
        os.environ["BASELINE_VERSION"]: ["baseline/zPlayer/zPlayer.exe"],
        "candidate": ["candidate/zPlayer.exe"],
    }


def center(pid, diagnose=False):
    rect = wt.RECT()
    owner = wt.DWORD()
    windows = []

    @callback
    def describe(handle, _):
        value = ct.create_unicode_buffer(256)
        user.GetClassNameW(wt.HWND(handle), value, 255)
        kind = value.value
        user.GetWindowTextW(wt.HWND(handle), value, 255)
        if value.value and user.IsWindowVisible(handle):
            print("Player window", kind, value.value[:128])
        return True

    @callback
    def collect(handle, _):
        user.GetWindowThreadProcessId(handle, ct.byref(owner))
        if owner.value == pid and user.IsWindowVisible(handle):
            if diagnose:
                describe(handle, 0)
                user.EnumChildWindows(wt.HWND(handle), describe, 0)
            user.GetWindowRect(handle, ct.byref(rect))
            width = rect.right - rect.left
            height = rect.bottom - rect.top
            if width >= 320 and height >= 180:
                windows.append((width * height, rect.left + width // 2, rect.top + height // 2))
        return True

    user.EnumWindows(collect, 0)
    return max(windows)[1:] if windows else None


def green(x, y):
    color = gdi.GetPixel(dc, x, y)
    return (color & 255) < 60 and ((color >> 8) & 255) > 190 and (color >> 16) < 60


def measure(name, env=None):
    args = players[name]
    exe = Path(args[0]).resolve()
    assert not green(monitor[0] // 2, monitor[1] // 2), "Stale video"
    start = time.perf_counter()
    proc = subprocess.Popen([exe, *args[1:], *files], cwd=exe.parent, env=env)
    try:
        pos = None
        while time.perf_counter() - start < 5 and proc.poll() is None:
            pos = center(proc.pid)
            if pos and green(*pos) and green(pos[0] + 40, pos[1]):
                return round((time.perf_counter() - start) * 1000)
            time.sleep(.005)
        center(proc.pid, diagnose=True)
        print("No visible frame", name, proc.poll(), pos,
              hex(gdi.GetPixel(dc, *pos)) if pos else "")
    finally:
        time.sleep(.35)
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=5)
        time.sleep(.35)


print("Desktop", sample, monitor, hex(gdi.GetPixel(dc, 100, 100)))
results = {}
for player in players:
    warmup = measure(player)
    print("First launch for this case", player, warmup, "ms")
    if warmup is None and player == "PotPlayer":
        players[player] = ["pot/PotPlayer64.exe"]
        warmup = measure(player)
        print("Warmup PotPlayer64", warmup)
    if warmup is not None:
        results[player] = []
# Balance each player across every position, including two-player runs.
orders = list(permutations(results)) if len(results) >= 2 else []
for order in orders * (6 if os.getenv("ZPLAYER_AB") == "1" else 3 if len(results) == 2 else 1):
    for player in order:
        ms = measure(player)
        print(player, ms)
        if ms is None:
            raise RuntimeError("Incomplete timed run")
        results[player].append(ms)
for player, samples in results.items():
    print("Median", player, statistics.median(samples), "ms", samples)
    if os.getenv("ZPLAYER_AB") == "1":
        if len(samples) != 12:
            raise RuntimeError("Expected 12 timed samples per player")
        print("P90", player, sorted(samples)[10], "ms")
if len(results) < 2 or not ({"zPlayer", "candidate"} & results.keys()):
    raise RuntimeError("A valid comparison requires zPlayer and at least one competitor or baseline")

# Keep first-use costs separate from warm launches. Isolate BOTH builds,
# without deleting user data or claiming to clear the Windows file cache.
if os.getenv("ZPLAYER_EMPTY_CACHE") == "1" and os.getenv("ZPLAYER_AB") == "1":
    fresh = {name: [] for name in results}
    for order in orders * 6:
        for player in order:
            with tempfile.TemporaryDirectory() as local:
                elapsed = measure(player, dict(os.environ, LOCALAPPDATA=local))
                if elapsed is None:
                    raise RuntimeError("No visible frame with empty shader cache")
                fresh[player].append(elapsed)
    for name, values in fresh.items():
        print("Empty cache", name, statistics.median(values), "ms P90",
              sorted(values)[10], "ms", values)
user.ReleaseDC(None, dc)
