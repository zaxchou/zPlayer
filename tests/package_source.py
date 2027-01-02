"""Windows packages retain source, resources and notices, without test output."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from package import source_files


with TemporaryDirectory() as folder:
    root = Path(folder)
    keep = ['tests/seek.py', 'assets/media/MP4.ico', 'src/main.rs', 'tools/setup.nsi',
            'assets/Fluent-LICENSE.txt', 'src/strings.tsv']
    skip = ['tests/中文.MP4', 'tests/debug.log', 'tools/__pycache__/x.pyc',
            'tests/libmpv-2.dll', 'tests/zPlayer.exe', 'tests/run.csv', 'tests/clip.webm', 'tests/settings.ini',
            'tests/cache.jsonl', 'tests/secret.env']
    for item in keep + skip:
        path = root / item
        path.parent.mkdir(exist_ok=True, parents=True)
        path.touch()
    files = set(source_files(root))
    assert all(root / p in files for p in keep)
    assert not any(root / p in files for p in skip)

    # The same names must survive a Git checkout, while untracked executable
    # scripts and data (even in an allowed source format) stay private.
    subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
    subprocess.run(['git', 'add', '-f', '--', *keep], cwd=root, check=True)
    (root / 'tests/private.py').touch()
    assert set(source_files(root)) == {root / p for p in keep}
    if sys.platform != 'win32':
        link = root / keep[0]
        link.unlink()
        link.symlink_to(root / 'tests/private.py')
        try:
            list(source_files(root))
        except ValueError:
            pass
        else:
            raise AssertionError('Source package followed a symlink')
