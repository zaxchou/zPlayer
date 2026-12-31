"""Compare lossless Deflate choices for a packaged Windows libmpv.

Run once per architecture with a verified portable ZIP. The experiment only
reads DLL bytes and never loads the decoder. It changes no release files.
"""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
from zipfile import ZIP_DEFLATED, ZipFile


def check(portable, seven_zip):
    name = 'zPlayer/libmpv-2.dll'
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        dll = folder / name
        dll.parent.mkdir()
        with ZipFile(portable) as package:
            info = package.getinfo(name)
            print(portable.name, 'compressed_dll_bytes', info.compress_size,
                  'package_bytes', portable.stat().st_size)
            with package.open(info) as src, dll.open('xb') as dst:
                shutil.copyfileobj(src, dst)
        with dll.open('rb') as f:
            expected = hashlib.file_digest(f, 'sha256').hexdigest()
        print('decoder_sha256', expected)
        for key, flags in [('stock', []), ('long', ['-mfb=258', '-mpass=15']),
                           ('full', ['-mfb=258', '-mpass=30'])]:
            archive = folder / (key + '.zip')
            start = time.monotonic()
            subprocess.run([seven_zip, 'a', '-tzip', '-mm=Deflate', '-mx=9', *flags,
                            '-mta=off', '-mtc=off', '-bso0', str(archive), name],
                           cwd=folder, check=True)
            elapsed = time.monotonic() - start
            with ZipFile(archive) as packed, packed.open(name) as entry:
                if (packed.getinfo(name).compress_type != ZIP_DEFLATED or
                        hashlib.file_digest(entry, 'sha256').hexdigest() != expected):
                    raise ValueError(f'Invalid decoder in {key}')
            print(key, archive.stat().st_size, 'bytes', round(elapsed, 2), 'seconds', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('--seven-zip', default='7z')
    args = parser.parse_args()
    check(args.archive, args.seven_zip)
