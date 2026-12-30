"""Assemble both portable editions from a release exe and the pinned backend archive."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
BACKEND = "c774ffc6b8891e3891cfc62550c9553e402881311ee44751f06691e5b869aeaf"


def build(exe, archive, dest, seven_zip):
    if hashlib.sha256(archive.read_bytes()).hexdigest() != BACKEND:
        raise ValueError('Unexpected backend archive. See README.md for the exact release.')
    lock = tomllib.loads((ROOT / 'Cargo.lock').read_text(encoding='utf-8'))
    registry = Path(os.getenv('CARGO_HOME', Path.home() / '.cargo')) / 'registry/src'
    version = next(p['version'] for p in lock['package'] if p['name'] == 'zplayer')
    stem = dest / f'zPlayer-{version}-Windows-x64'
    full, mini = Path(f'{stem}.zip'), Path(f'{stem}-mini.7z')
    dest.mkdir(parents=True, exist_ok=True)
    if full.exists() or mini.exists():
        raise FileExistsError('Choose an empty output directory.')

    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / 'zPlayer'
        licenses = stage / 'licenses'
        licenses.mkdir(parents=True)
        subprocess.run([seven_zip, 'x', str(archive), f'-o{tmp}', 'libmpv-2.dll',
                        'BUILDINFO.txt', 'licenses'], check=True)
        shutil.move(Path(tmp) / 'licenses', licenses / 'backend')
        shutil.copyfile(Path(tmp) / 'BUILDINFO.txt', licenses / 'BUILDINFO.txt')
        shutil.copyfile(Path(tmp) / 'libmpv-2.dll', stage / 'libmpv-2.dll')
        shutil.copyfile(exe, stage / 'zPlayer.exe')
        for package in lock['package']:
            # cfg-if is an exclusively Unix dependency of libloading 0.8.9.
            if 'source' not in package or package['name'] == 'cfg-if':
                continue
            name, ver = package['name'], package['version']
            folder = next(registry.glob(f'*/{name}-{ver}'))
            notice = next(p for p in folder.iterdir() if p.name.lower() in ('license-mit', 'license'))
            shutil.copyfile(notice, licenses / f'{name}.txt')

        # Include the buildable Rust source alongside the binary, without duplicating fonts.
        for name in ['Cargo.toml', 'Cargo.lock', 'build.rs', 'LICENSE']:
            shutil.copyfile(ROOT / name, stage / name)
        for folder in ['src', 'tools', 'assets', 'tests']:
            shutil.copytree(ROOT / folder, stage / folder,
                            ignore=shutil.ignore_patterns('*.otf', '__pycache__', '*.pyc'))
        # Keep the offline guide and dependency notices, without the gallery.
        guide = (ROOT / 'docs/guide.md').read_text(encoding='utf-8')
        guide = guide.replace('[快捷键面板](keys.png)', '快捷键面板')
        homepage = (ROOT / 'README.md').read_text(encoding='utf-8')
        notes = homepage[homepage.index('## 参考与许可'):]
        (stage / 'README.md').write_text(
            guide + '\n[完整文档](https://github.com/zaxchou/zPlayer)\n\n' + notes,
            encoding='utf-8')
        (stage / 'ui-fonts').mkdir()
        shutil.copyfile(ROOT / 'assets/zplayerUI.otf', stage / 'ui-fonts/zplayerUI.otf')
        subprocess.run([seven_zip, 'a', '-t7z', '-mx=9', '-mmt=2', str(mini), 'zPlayer'],
                       cwd=tmp, check=True)
        (stage / 'sub-fonts').mkdir()
        shutil.copyfile(ROOT / 'assets/zplayerText.otf', stage / 'sub-fonts/zplayerText.otf')
        with ZipFile(full, 'x', ZIP_DEFLATED, compresslevel=9) as output:
            for path in sorted(stage.rglob('*')):
                if path.is_file():
                    output.write(path, path.relative_to(tmp))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    parser.add_argument('archive', type=Path)
    parser.add_argument('dest', type=Path)
    parser.add_argument('--seven-zip', default='7z')
    args = parser.parse_args()
    build(args.exe.resolve(), args.archive.resolve(), args.dest.resolve(), args.seven_zip)
