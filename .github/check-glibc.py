"""Keep release binaries compatible with the advertised Linux baseline."""
import re
import subprocess
import sys

for binary in sys.argv[1:]:
    info = subprocess.check_output(['readelf', '--version-info', binary], text=True)
    versions = [tuple(map(int, v.split('.'))) for v in re.findall(r'GLIBC_([0-9.]+)', info)]
    if not versions or max(versions) > (2, 35):
        sys.exit(f'{binary}: expected GLIBC <= 2.35, got {max(versions, default=None)}')
    print(binary, 'GLIBC', '.'.join(map(str, max(versions))))
