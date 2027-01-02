"""Bake separately drawn 16–32px and labelled 48–256px Windows resources.

Usage: python tools/compile_icons.py A output-directory
Only design-time dependencies are Inkscape, DejaVu Sans Bold and Pillow.
"""
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
from struct import pack
import subprocess
import sys

from PIL import Image
from media_icons import FORMATS, art, svg

SIZES = (16, 20, 24, 32, 48, 64, 96, 128, 256)


def encode(tiny, full):
    head = bytearray(pack('<3H', 0, 1, len(SIZES)))
    pixels = bytearray()
    for n in SIZES:
        source = tiny if n < 48 else full
        im = source.resize((n, n), Image.Resampling.LANCZOS)
        im.putalpha(im.getchannel("A").point(lambda x: 0 if x < 4 else x))
        im = im.quantize(colors=96, method=Image.Quantize.FASTOCTREE).convert("RGBA")
        buf = BytesIO()
        im.save(buf, 'PNG', optimize=True)
        frame = buf.getvalue()
        offset = 6 + 16 * len(SIZES) + len(pixels)
        head.extend(pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(frame), offset))
        pixels.extend(frame)
    return head + pixels


def render(style, target):
    target.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as d:
        tmp = Path(d)
        # A single transparent atlas keeps all glyph metrics identical.
        artboard = ''.join(
            f'<g transform="translate({i % 4 * 128} {i // 4 * 128})">{art(style,name,tiny)}</g>'
            for i, (name, tiny) in enumerate((n, t) for n in FORMATS for t in (False,True))
        )
        doc = tmp / 'sheet.svg'
        doc.write_text(svg(512, 896, artboard), encoding='utf-8')
        subprocess.run(['inkscape', doc, '-w', '2048', '-o', tmp / 'sheet.png'], check=True)
        sheet = Image.open(tmp / 'sheet.png').convert('RGBA')

        def crop(i):
            x, y = (i % 4) * 512, (i // 4) * 512
            return sheet.crop((x, y, x + 512, y + 512))

        for j, name in enumerate(FORMATS):
            dest = target / (name + '.ico')
            dest.write_bytes(encode(crop(j*2 + 1), crop(j*2)))
            with Image.open(dest) as check:
                assert check.ico.sizes() == {(n,n) for n in SIZES}
                for n in SIZES:
                    frame = check.ico.getimage((n,n))
                    assert frame.getbbox() and frame.getpixel((0,0))[3] == 0
    print(style, len(FORMATS) * len(SIZES), 'frames OK')


if __name__ == '__main__':
    if len(sys.argv) != 3 or sys.argv[1] not in ('A', 'B', 'C'):
        raise SystemExit('compile_icons.py A|B|C output-directory')
    render(sys.argv[1], Path(sys.argv[2]))
