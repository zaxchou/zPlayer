"""Cycle overlays during continuous playback on a disposable X11 display."""
import argparse
import csv
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import psutil


def check(binary, movie, cycles, work, steady):
    settings = work / 'zPlayer'
    settings.mkdir()
    (settings / 'settings.ini').write_text('resume=false\nrepeat=true\nauto_update=false\n')
    audio = work / 'asound.conf'
    audio.write_text('pcm.!default { type null }\n')
    env = dict(os.environ, XDG_CONFIG_HOME=str(work), ALSA_CONFIG_PATH=str(audio))
    if steady:
        # ALSA's null sink can consume a whole audio track at once, then
        # block the video at EOF. This check requires clocked video playback.
        audio_tracks = subprocess.check_output(['ffprobe', '-v', 'error', '-select_streams', 'a',
                 '-show_entries', 'stream=index', '-of', 'csv=p=0', movie])
        if audio_tracks.strip():
            raise ValueError('Use a short, video-only clip for --steady')
        duration = float(subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries',
                       'format=duration', '-of', 'csv=p=0', movie]))
        if not math.isfinite(duration) or duration <= 0 or duration >= cycles * 5:
            raise ValueError('The clip must finish inside the test period')
        env['ZPLAYER_LOG'] = str(work / 'playback.log')
    with subprocess.Popen([binary, movie], env=env, stdout=subprocess.DEVNULL) as app:
        try:
            proc = psutil.Process(app.pid)
            window = subprocess.check_output(['xdotool', 'search', '--sync', '--onlyvisible', '--pid',
                                              str(app.pid)], text=True, timeout=15).splitlines()[0]
            def x(*args):
                subprocess.run(['xdotool', *args], timeout=5, check=True)

            x('windowfocus', window, 'windowsize', window, '1100', '680', 'mousemove', '0', '0')
            time.sleep(1)
            writer = csv.writer(sys.stdout, lineterminator='\n')
            writer.writerow(['cycle', 'elapsed_s', 'rss_mib', 'cpu_s', 'threads', 'fds',
                             'control_cpu_s', 'control_voluntary_switches'])
            # On Linux the main thread is the libmpv client. Process CPU
            # includes video decoding and cannot isolate UI scheduling.
            def control_cpu():
                main = next(t for t in proc.threads() if t.id == app.pid)
                return main.user_time + main.system_time
            start = time.monotonic()
            for i in range(cycles):
                cpu = sum(proc.cpu_times()[:2])
                ui_cpu = control_cpu()
                switches = proc.num_ctx_switches().voluntary
                for key in [] if steady else ['F4', 'F1', 'Escape', 'l', 'Escape', 'i', 'i', 'Right', 'Left']:
                    x('key', key)
                    time.sleep(.4)
                time.sleep(5 if steady else 1.4)
                if app.poll() is not None:
                    raise RuntimeError('Unexpected exit')
                writer.writerow([i+1, round(time.monotonic()-start, 2),
                                 round(proc.memory_info().rss / 2**20, 2),
                                 round(sum(proc.cpu_times()[:2])-cpu, 3),
                                 proc.num_threads(), proc.num_fds(), round(control_cpu() - ui_cpu, 3),
                                 proc.num_ctx_switches().voluntary - switches])
                sys.stdout.flush()
            x('key', 'q')
            if app.wait(timeout=10):
                raise RuntimeError('Exit failed')
            if steady:
                with (work / 'playback.log').open('rb') as log:
                    restarts = sum(b'playback restart complete' in line for line in log)
                print('Playback restarts:', restarts, file=sys.stderr)
                # Exercise repeated EOF on a short local test clip.
                if restarts < max(2, int(.9 * cycles * 5 / duration)):
                    raise RuntimeError('Too few restarts for the requested playback period')
        finally:
            if app.poll() is None:
                app.kill()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('player', type=Path)
    parser.add_argument('clip', type=Path)
    parser.add_argument('--cycles', type=int, default=24)
    parser.add_argument('--steady', action='store_true', help='Loop a short video-only clip without input')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        check(args.player.resolve(), args.clip.resolve(), args.cycles, Path(folder), args.steady)
