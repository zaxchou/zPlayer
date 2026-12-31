"""Alternate two Windows builds on tests/fixtures.sh clips, using identical DLLs."""
import argparse
import math
from pathlib import Path
from statistics import median
import subprocess


def measure(exe, video, flags, hardware):
    output = subprocess.check_output(
        [exe, '--measure-seek', *flags, video], text=True, timeout=200)
    fields = dict(s.split('=', 1) for s in output.split() if '=' in s)
    seeks = [dict(s.split('=', 1) for s in row.split()) for row in output.splitlines()
             if row.startswith('target_s=')]
    if len(seeks) != 3 or any(not 0 <= float(s['error_ms']) <= 40 for s in seeks):
        raise RuntimeError(f'Missing or inaccurate seek in {video.name}: {output}')
    if hardware and (fields['surface'] != 'd3d11' or fields['hwdec'] != 'd3d11va'
                     or any(s['decoder'] != 'd3d11va' or s.get('seek_surface', 'd3d11') != 'd3d11'
                            for s in seeks)):
        raise RuntimeError(f'Expected native D3D11VA throughout: {output}')
    if fields['zero_copy_requested'] != str('--zero-copy' in flags).lower():
        raise RuntimeError(f'Incorrect mapper configuration: {output}')
    metrics = dict(restart_ms=float(fields['restart_ms']),
                   seek_ms=median(float(s['seek_ms']) for s in seeks),
                   cpu_s=float(fields['seek_cpu_total_s']),
                   peak_MiB=float(fields['peak_working_set_mib']))
    if not all(math.isfinite(n) and n >= 0 for n in metrics.values()):
        raise RuntimeError(output)
    print(video.stem, exe, fields['hwdec'], fields['surface'], metrics, 'threads=', fields.get('software_threads', 'unreported'))
    print('SEEK', ' '.join(f"{float(s['seek_ms']):.2f}" for s in seeks),
          'max_error_ms=', max(float(s['error_ms']) for s in seeks))
    return metrics


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('clips', type=Path)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--require-d3d11', action='store_true')
    parser.add_argument('--zero-copy', action='store_true')
    parser.add_argument('--low-latency', action='store_true')
    parser.add_argument('--rounds', type=int, choices=range(1, 11), default=3)
    parser.add_argument('--only', metavar='FILENAME', action='append',
                        help='Select individual clips, e.g. --only hevc-3840x2160.mp4')
    args = parser.parse_args()
    flags = ['--zero-copy'] if args.zero_copy else []
    if args.low_latency:
        flags.append('--low-latency')
    builds = [args.baseline.resolve(), args.candidate.resolve()]
    if builds[0] == builds[1]:
        parser.error('Specify two different player executables')
    names = args.only or [f'{codec}-{size}.mp4' for codec in ('avc', 'hevc')
                          for size in ('3840x2160', '7680x4320')]
    for name in names:
        video = (args.clips / name).resolve(strict=True)
        samples = {exe: [] for exe in builds}
        for i in range(args.rounds):
            for exe in (builds if i % 2 == 0 else reversed(builds)):
                samples[exe].append(measure(exe, video, flags, args.require_d3d11))
        for key in samples[builds[0]][0]:
            old, new = (median(s[key] for s in samples[exe]) for exe in builds)
            print('MEDIAN', video.stem, key, 'baseline=', old, 'candidate=', new)


if __name__ == '__main__':
    main()
