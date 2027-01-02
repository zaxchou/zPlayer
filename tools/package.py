"""Package one Windows architecture, checking both PE files against the target."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
BACKENDS = {
    "x64": (0x8664, "c774ffc6b8891e3891cfc62550c9553e402881311ee44751f06691e5b869aeaf"),
    "arm64": (0xaa64, "85c95ebbc67cc1525c25fdf0cfdd2a8e0fb841c90f2f9315e97eaa73b60bde1c"),
}
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]


def check_pe(path, machine):
    with path.open("rb") as stream:
        if stream.read(2) != b'MZ':
            raise ValueError(f'Not a PE file: {path}')
        stream.seek(60)
        stream.seek(struct.unpack('<I', stream.read(4))[0])
        if stream.read(6) != b'PE\0\0' + struct.pack('<H', machine):
            raise ValueError(f'Unexpected architecture: {path}')


def digest(stream):
    sha = hashlib.sha256()
    while part := stream.read(256 * 1024):
        sha.update(part)
    return sha.digest()


def pack_tree(portable, base, paths, seven_zip):
    # Use the same Explorer-compatible Deflate for the distribution and
    # both nested archives. A list file avoids Windows command-line limits.
    if portable.exists():
        raise FileExistsError(portable)
    paths = sorted((p for p in paths if p.is_file()),
                   key=lambda p: p.relative_to(base).as_posix())
    names = [item.relative_to(base).as_posix() for item in paths]
    if not names or any('\n' in name or '\r' in name for name in names):
        raise ValueError('Invalid archive file list')
    with tempfile.TemporaryDirectory() as folder:
        manifest = Path(folder) / 'files.txt'
        manifest.write_text('\n'.join(names) + '\n', encoding='utf-8')
        subprocess.run([seven_zip, 'a', '-tzip', '-mm=Deflate', '-mx=9',
                        '-mta=off', '-mtc=off', '-bso0', '-scsUTF-8', '-spd',
                        str(portable.resolve()), '@' + str(manifest.resolve())],
                       cwd=base, check=True)
    with ZipFile(portable) as release:
        if sorted(release.namelist()) != names:
            raise ValueError(f'Expected {names}, found {release.namelist()}')
        for path, name in zip(paths, names):
            info = release.getinfo(name)
            if info.compress_type not in (0, ZIP_DEFLATED):
                raise ValueError(f'Unsupported compression for {name}')
            with release.open(name) as packed, path.open('rb') as original:
                if digest(packed) != digest(original):
                    raise ValueError(f'Archive and input differ for {name}')
            if name.startswith('zPlayer/'):
                print(f'{name} bytes={info.file_size} deflated={info.compress_size}')


def notices(folder, windows, arch):
    registry = Path(os.getenv('CARGO_HOME', Path.home() / '.cargo')) / 'registry/src'
    lock = tomllib.loads((ROOT / 'Cargo.lock').read_text(encoding='utf-8'))
    folder.mkdir(parents=True, exist_ok=True)
    # Cargo.lock can include optional dependencies not fetched by cargo build.
    # Only collect the runtime dependencies for the platform being packaged.
    cpu = 'aarch64' if arch == 'arm64' else 'x86_64'
    target = cpu + ('-pc-windows-msvc' if windows else '-unknown-linux-gnu')
    tree = subprocess.check_output(['cargo', 'tree', '--locked', '--prefix', 'none',
                                   '--edges', 'normal', '--target', target], cwd=ROOT, encoding='utf-8')
    used = {tuple(line.split()[:2]) for line in tree.splitlines()}
    for package in lock['package']:
        name, ver = package['name'], package['version']
        if 'source' not in package or (name, 'v' + ver) not in used:
            continue
        dep = next(registry.glob(f'*/{name}-{ver}'))
        notice = next(p for p in dep.iterdir() if p.name.lower() in ('license-mit', 'license', 'license.md'))
        shutil.copyfile(notice, folder / f'{name}.txt')


def source_files(root):
    # Use the index in a checkout (including linked worktrees), so local
    # samples, generated fixtures and credentials cannot enter a release.
    # A source.zip extracted without Git can still be repackaged offline.
    roots = ('src', 'tools', 'assets', 'tests')
    fixed = ('Cargo.toml', 'Cargo.lock', 'build.rs', 'LICENSE', 'README.md',
             'docs/guide.md', 'docs/online-subtitles.md')
    tracked = (root / '.git').exists()
    if tracked:
        raw = subprocess.check_output(['git', 'ls-files', '-z', '--', *fixed, *roots], cwd=root)
        paths = [root / name.decode('utf-8') for name in raw.split(b'\0') if name]
    else:
        paths = [root / name for name in fixed]
        paths.extend(p for name in roots for p in (root / name).rglob('*') if p.is_file())
    for path in paths:
        rel = path.relative_to(root)
        if any((root / part).is_symlink() for part in (rel, *rel.parents)):
            raise ValueError(f'Linked source path: {rel}')
        if not tracked and rel.as_posix() not in fixed:
            if rel.as_posix() not in ('assets/skin.ini', 'tests/benchmark.csv', 'tests/resolutions.csv') and (
                path.suffix.lower() not in {'.ass', '.cjs', '.conf', '.desktop', '.ico', '.nsi',
                                            '.patch', '.ps1', '.py', '.rc', '.rs', '.sh', '.svg', '.tsv', '.txt'}
                or '__pycache__' in rel.parts
            ):
                continue
        if tracked and not path.is_file():
            raise ValueError(f'Missing tracked source: {rel}')
        yield path


def verify_setup(setup, stage, seven_zip):
    # Verify both architectures without executing the installer. Keep the
    # same five files as the portable package, including source and notices.
    names = ['zPlayer.exe', 'libmpv-2.dll', 'README.md', 'source.zip', 'licenses.zip']
    if sorted(item.name for item in stage.iterdir()) != sorted(names):
        raise ValueError('Unexpected portable package contents')
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run([seven_zip, 'x', '-bso0', f'-o{folder}', str(setup), *names], check=True)
        for name in names:
            with (Path(folder) / name).open('rb') as packed, (stage / name).open('rb') as original:
                if digest(packed) != digest(original):
                    raise ValueError(f'Setup and portable payload differ for {name}')


def build(exe, archive, dest, arch, seven_zip, makensis, legacy):
    machine, expected = BACKENDS[arch]
    check_pe(exe, machine)
    with archive.open('rb') as source:
        if digest(source).hex() != expected:
            raise ValueError('Unexpected libmpv archive for ' + arch)
    if legacy and arch != 'x64':
        raise ValueError('Only x64 clients shipped before 0.8')
    dest.mkdir(parents=True, exist_ok=True)
    stem = dest / f'zPlayer-{VERSION}-Windows-{arch}'
    portable, setup = Path(f'{stem}-portable.zip'), Path(f'{stem}-setup.exe')
    if portable.exists() or setup.exists() or (legacy and Path(f'{stem}.zip').exists()):
        raise FileExistsError('Choose an empty output directory.')
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        stage = tmp / 'zPlayer'
        stage.mkdir()
        subprocess.run([seven_zip, 'x', str(archive), f'-o{tmp}', 'libmpv-2.dll',
                        'BUILDINFO.txt', 'licenses'], check=True)
        check_pe(tmp / 'libmpv-2.dll', machine)
        shutil.move(tmp / 'libmpv-2.dll', stage / 'libmpv-2.dll')
        shutil.copyfile(exe, stage / 'zPlayer.exe')
        licenses = tmp / 'licenses'
        if not licenses.is_dir():
            raise ValueError("Missing libmpv license notices")
        shutil.move(tmp / 'BUILDINFO.txt', licenses / 'BUILDINFO.txt')
        notices(licenses / 'rust', True, arch)
        shutil.copyfile(ROOT / 'LICENSE', licenses / 'zPlayer.txt')
        shutil.copyfile(ROOT / 'assets/Fluent-LICENSE.txt', licenses / 'Fluent-System-Icons.txt')
        pack_tree(stage / 'licenses.zip', licenses, licenses.rglob('*'), seven_zip)
        pack_tree(stage / 'source.zip', ROOT, source_files(ROOT), seven_zip)
        guide = (ROOT / 'docs/guide.md').read_text(encoding='utf-8')
        home = (ROOT / 'README.md').read_text(encoding='utf-8')
        (stage / 'README.md').write_text(guide + '\n' + home[home.index('## 参考与许可'):], encoding='utf-8')
        pack_tree(portable, stage.parent, stage.iterdir(), seven_zip)
        flag = '/' if os.name == 'nt' else '-'
        args = dict(VERSION=VERSION, ARCH=arch, OUT=setup, STAGE=stage, ICON=ROOT / 'assets/zplayer.ico')
        subprocess.run([makensis, flag + 'V2', *[f'{flag}D{k}={v}' for k, v in args.items()],
                        str(ROOT / 'tools/setup.nsi')], check=True)
        verify_setup(setup, stage, seven_zip)
        if legacy:
            # Old x64 updaters insist that two exact paths exist before installing.
            # Empty markers replace the old fonts, no font data is distributed.
            bridge = Path(f'{stem}.zip')
            shutil.copyfile(portable, bridge)
            with ZipFile(bridge, 'a') as out:
                out.writestr('zPlayer/ui-fonts/zplayerUI.otf', b'')
                out.writestr('zPlayer/sub-fonts/zplayerText.otf', b'')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    parser.add_argument('archive', type=Path)
    parser.add_argument('dest', type=Path)
    parser.add_argument('--arch', choices=BACKENDS, default='x64')
    parser.add_argument('--seven-zip', default='7z')
    parser.add_argument('--makensis', default='makensis')
    parser.add_argument('--legacy', action='store_true')
    args = parser.parse_args()
    build(args.exe.resolve(), args.archive.resolve(), args.dest.resolve(),
          args.arch, args.seven_zip, args.makensis, args.legacy)
