"""Build Linux archives using system libmpv. Packaging never runs the target binary."""
import argparse
from pathlib import Path
import shutil
import struct
import subprocess
import tarfile
import tempfile
from package import ROOT, VERSION, notices

ARCHES = {"x64": ("amd64", 62), "arm64": ("arm64", 183)}


def package(exe, dest, arch):
    debarch, cpu = ARCHES[arch]
    with exe.open('rb') as binary:
        header = binary.read(20)
    if header[:6] != b'\x7fELF\x02\x01' or struct.unpack('<H', header[18:])[0] != cpu:
        raise ValueError('Incorrect Linux architecture')
    dest.mkdir(parents=True, exist_ok=True)
    stem = f'zPlayer-{VERSION}-Linux-{arch}'
    tar = dest / f'{stem}-portable.tar.xz'
    deb = dest / f'zplayer_{VERSION}_{debarch}.deb'
    if tar.exists() or deb.exists():
        raise FileExistsError('Choose an empty output directory.')
    with tempfile.TemporaryDirectory() as temp:
        base = Path(temp)
        tree = base / 'deb'
        share = tree / 'usr/share'
        doc = share / 'doc/zplayer'
        notices(doc / 'licenses', False, arch)
        shutil.copyfile(ROOT / 'assets/Fluent-LICENSE.txt', doc / 'licenses/Fluent-System-Icons.txt')
        shutil.copyfile(ROOT / 'LICENSE', doc / 'copyright')
        shutil.copyfile(ROOT / 'docs/guide.md', doc / 'README.md')
        binary = tree / 'usr/bin/zplayer'
        binary.parent.mkdir(parents=True)
        shutil.copyfile(exe, binary)
        binary.chmod(0o755)
        icon = share / 'icons/hicolor/scalable/apps/zplayer.svg'
        icon.parent.mkdir(parents=True)
        shutil.copyfile(ROOT / 'assets/icon.svg', icon)
        desktop = share / 'applications/zplayer.desktop'
        desktop.parent.mkdir(parents=True)
        shutil.copyfile(ROOT / 'assets/zplayer.desktop', desktop)
        # Packaging under a restrictive umask must still produce readable
        # system files and traversable directories for non-root users.
        tree.chmod(0o755)
        for item in tree.rglob('*'):
            item.chmod(0o755 if item.is_dir() or item == binary else 0o644)

        def owner(info):
            info.uid = info.gid = 0
            info.uname = info.gname = "root"
            return info

        with tarfile.open(tar, 'x:xz') as out:
            out.add(binary, 'zPlayer/zplayer', filter=owner)
            out.add(icon, 'zPlayer/zplayer.svg', filter=owner)
            out.add(doc, 'zPlayer/docs', filter=owner)
        control = tree / 'DEBIAN/control'
        control.parent.mkdir()
        control.parent.chmod(0o755)
        size = sum((p.stat().st_size + 1023) // 1024 for p in tree.rglob('*') if p.is_file())
        control.write_text(f"""Package: zplayer
Version: {VERSION}
Architecture: {debarch}
Section: video
Priority: optional
Maintainer: zPlayer contributors <zaxchou@users.noreply.github.com>
Homepage: https://github.com/zaxchou/zPlayer
Installed-Size: {size}
Depends: libc6 (>= 2.35), libgcc-s1, libmpv2, zenity
Suggests: curl
Description: Lightweight local video player with playlists and subtitles
 Rust desktop player using the distribution's libmpv and system fonts.
""", encoding="utf-8")
        control.chmod(0o644)
        subprocess.run(['dpkg-deb', '--root-owner-group', '-Zxz', '-z5', '--build', tree, deb], check=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    parser.add_argument('dest', type=Path)
    parser.add_argument('--arch', choices=ARCHES, required=True)
    args = parser.parse_args()
    package(args.exe.resolve(), args.dest.resolve(), args.arch)
