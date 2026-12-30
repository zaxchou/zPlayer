"""Run the shipped .exe on Windows. Window tests require a working display."""
import os
from pathlib import Path
import subprocess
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
        if f'video={expected} ' not in result.stdout or 'audio=aac' not in result.stdout:
            raise RuntimeError(f'Unexpected streams in {video.name}')
    if os.environ.get('GITHUB_ACTIONS') != 'true':
        return
    # The hosted VM may have no usable graphics adapter. Report separately
    # from the required decode tests. Never interpret a null VO as hardware.
    # Compare the native D3D11 mapper settings with the same display and driver.
    for index, video in enumerate(clips):
        modes = [[], ['--zero-copy']]
        if index == 0:
            modes.append(['--low-latency'])
        for flags in (modes if index % 2 == 0 else reversed(modes)):
            measure(exe, video, flags)
    for video in clips:
        if video.stem in ('avc-3840x2160', 'avc-7680x4320'):
            for flags in ([], ['--zero-copy']):
                measure(exe, video, flags, seek=True)


def measure(exe, video, flags, seek=False):
    mode = "--measure-seek" if seek else "--measure"
    try:
        result = subprocess.run([exe, mode, *flags, video], capture_output=True,
                                text=True, timeout=60)
        print(video.stem, mode, *flags, result.stdout.strip(), flush=True)
        if result.returncode or 'restart_ms=' not in result.stdout:
            print('::warning::Windowed playback unavailable', result.stderr[:200])
            return
        if seek:
            rows = [line for line in result.stdout.splitlines() if line.startswith("target_s=")]
            if len(rows) != 3 or any(float(dict(kv.split('=', 1) for kv in row.split())['error_ms']) > 40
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
        if '--low-latency' in flags and 'swapchain_depth=1 ' not in result.stdout:
            raise RuntimeError('Low latency presentation queue was not configured')
        elif f'zero_copy_requested={str("--zero-copy" in flags).lower()} ' not in result.stdout:
            raise RuntimeError('D3D11 mapper configuration mismatch')
        elif 'hwdec=no ' in result.stdout and 'surface=d3d11 ' in result.stdout:
            raise RuntimeError('Incorrect hardware surface report')
    except subprocess.TimeoutExpired:
        print(f'::warning::Windowed playback timed out for {video.name}')


if __name__ == '__main__':
    check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
