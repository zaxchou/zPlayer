"""Run the shipped .exe on Windows. Window tests require a working display."""
import os
from pathlib import Path
import subprocess
import tempfile
import sys


def check(exe, directory):
    clips = sorted(directory.glob('*.mp4'))
    if len(clips) != 5:
        raise RuntimeError('Expected five files from tests/fixtures.sh')
    for video in clips:
        expected = video.stem.split('-')[-1]
        result = subprocess.run([exe, '--probe', '--headless', video], check=True,
                                capture_output=True, text=True, timeout=45)
        print(video.stem, result.stdout.strip(), flush=True)
        stamps = dict(item.split('=', 1) for item in result.stdout.split() if '=' in item)
        times = [float(stamps[key]) for key in ('library_ready_ms', 'engine_ready_ms',
                 'preloaded_ms', 'file_loaded_ms', 'restart_ms')]
        if any(not 0 <= x <= y for x, y in zip(times, times[1:])):
            raise RuntimeError(f'Out of order startup milestones: {times}')
        if f'video={expected} ' not in result.stdout or 'audio=aac' not in result.stdout:
            raise RuntimeError(f'Unexpected streams in {video.name}')
    # Isolate the sidecars so that the benchmarks still get the original clips.
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        clip = root / "Episode 1.mp4"
        clip.write_bytes(clips[0].read_bytes())
        subs = root / "Subtitles"
        subs.mkdir()
        other = subs / "Episode 10.zh.srt"
        matching = subs / "Episode 1.zh.srt"
        other.write_text("1\n00:00:00,000 --> 00:00:05,000\n中文字幕\n", encoding="gb18030")
        for sid in ("no", "1"):
            result = subprocess.run([exe, "--probe", "--headless", "--sub-codepage", "gb18030", clip],
                                    check=True, capture_output=True, text=True, timeout=30)
            if f"sid={sid} " not in result.stdout:
                raise RuntimeError(f"Subtitle matching failed: {result.stdout}")
            if sid == "no":
                other.rename(matching)
    if os.environ.get('GITHUB_ACTIONS') != 'true':
        return
    # Require windowed playback, allowing software rendering on hosted VMs.
    # Compare the native D3D11 mapper settings with the same display and driver.
    for index, video in enumerate(clips):
        modes = [[], ['--zero-copy']]
        if index == 0:
            modes.extend([['--low-latency'], ['--speed', '2']])
        if video.stem in ('avc-3840x2160', 'hevc-3840x2160'):
            modes.append(['--low-latency'])
        if '7680x4320' in video.stem:
            modes.append(['--lean-gpu', '--zero-copy'])
        for flags in (modes if index % 2 == 0 else reversed(modes)):
            measure(exe, video, flags)
    for video in clips:
        if '1920x1080' not in video.stem:
            for flags in ([], ['--zero-copy']):
                measure(exe, video, flags, seek=True)


def measure(exe, video, flags, seek=False):
    mode = "--measure-seek" if seek else "--measure"
    try:
        result = subprocess.run([exe, mode, *flags, video], capture_output=True,
                                text=True, timeout=60)
        print(video.stem, mode, *flags, result.stdout.strip(), flush=True)
        if result.returncode or 'restart_ms=' not in result.stdout:
            raise RuntimeError(f'Windowed playback failed for {video.name}: {result.stderr[:200]}')
        if seek:
            rows = [line for line in result.stdout.splitlines() if line.startswith("target_s=")]
            if len(rows) != 3 or any(not 0 <= float(dict(kv.split('=', 1) for kv in row.split())['error_ms']) <= 40
                                     for row in rows):
                raise RuntimeError(f'Inaccurate seek in {video.name}')
        elif 'play_s=' not in result.stdout:
            raise RuntimeError('Playback did not finish')
        else:
            fields = dict(kv.split('=', 1) for kv in result.stdout.split() if '=' in kv)
            cores = int(fields['logical_cpus'])
            one_core = float(fields['play_cpu_one_core_pct'])
            normalized = float(fields['play_cpu_pct'])
            if cores < 1 or one_core < 0 or abs(one_core / cores - normalized) > .011:
                raise RuntimeError('Inconsistent CPU units')
        for line in result.stdout.splitlines():
            fields = dict(kv.split('=', 1) for kv in line.split() if '=' in kv)
            for decoder, surface, texture in [('hwdec', 'surface', 'texture'),
                                              ('decoder', 'seek_surface', 'seek_texture'),
                                              ('hwdec_end', 'surface_end', 'texture_end')]:
                if decoder in fields and (not fields.get(texture) or
                        fields.get(surface) == 'other' and fields[texture] != 'unknown' or
                        fields.get(surface) == 'd3d11' and fields.get('pixel_format', 'd3d11') != 'd3d11'):
                    raise RuntimeError(f'Incorrect texture for {decoder}')
                if decoder in fields and (fields.get(surface) not in ('other', 'd3d11') or
                                          fields[surface] == 'd3d11' and fields[decoder] != 'd3d11va'):
                    raise RuntimeError(f'Incorrect surface for {decoder}')
                if decoder in fields:
                    route = fields.get(surface + '_path')
                    if fields[decoder] == 'no' and route != 'software':
                        raise RuntimeError('Software fallback misreported')
                    if fields[decoder].endswith('-copy') and route != 'copy-back':
                        raise RuntimeError('Copy-back misreported')
                    if (fields[surface] == 'd3d11') != (route in ('native', 'direct-request')):
                        raise RuntimeError('Surface path mismatch')
                    if fields[surface] == 'd3d11' and (route == 'direct-request') != ('--zero-copy' in flags):
                        raise RuntimeError('Unexpected direct sampling request')
        # All five generated samples are 24 or 30 fps. This checks the actual
        # configured option even on runners without a hardware decoder.
        low = '--low-latency' in flags or '--lean-gpu' in flags
        # A shallow presentation queue must never re-enable the single-worker
        # path that returned a later 8K HEVC frame on reverse seeks.
        fast = '--speed' in flags
        workers = 4 if fast else 2
        if f'hwdec_threads={workers} ' not in result.stdout:
            raise RuntimeError('Native decoder worker count mismatch')
        lean = '--lean-gpu' in flags
        pool = '5' if lean else 'auto'
        if not fast and video.stem.startswith('hevc-'):
            pool = '1' if lean else '2'
        elif not fast and low:
            pool = '4' if video.stem == 'avc-1920x1080' else '3'
        if f'extra_frames={pool} ' not in result.stdout:
            raise RuntimeError('Extra decoder pool was not configured')
        if f'swapchain_depth={1 if low else 2} ' not in result.stdout:
            raise RuntimeError('Unexpected presentation queue depth')
        elif f'zero_copy_requested={str("--zero-copy" in flags).lower()} ' not in result.stdout:
            raise RuntimeError('D3D11 mapper configuration mismatch')
        elif 'hwdec=no ' in result.stdout and 'surface=d3d11 ' in result.stdout:
            raise RuntimeError('Incorrect hardware surface report')
    except subprocess.TimeoutExpired as error:
        raise RuntimeError(f'Windowed playback timed out for {video.name}') from error


if __name__ == '__main__':
    check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
