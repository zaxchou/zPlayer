"""Proof each combination at both detail levels without installing anything."""
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from media_icons import FORMATS, art, proof, svg

for style in 'ABC':
    for name in FORMATS:
        for tiny in [True, False]:
            frame=ET.fromstring(svg(128,128,art(style,name,tiny)))
            assert (name in ''.join(frame.itertext())) != tiny
            assert '#'+FORMATS[name] in ET.tostring(frame,encoding='unicode')
ET.fromstring(proof())
print('3 styles ×',len(FORMATS),'formats × 2 detail levels OK')

root=Path(__file__).resolve().parents[1]
rc=(root/'assets/windows.rc').read_text()
assoc=(root/'src/platform/associations.rs').read_text()
assert rc.startswith('1 ICON "assets/zplayer.ico"')
for number,fmt in enumerate('VIDEO AUDIO MP4 MKV MOV AVI MP3 FLAC WAV AAC M4A'.split(),201):
    assert f'{number} ICON "assets/media/{fmt}.ico"' in rc
    if number>202:
        assert f'(".{fmt.lower()}", "zplayer.{fmt}", {number})' in assoc
    assert (root/f'assets/media/{fmt}.ico').read_bytes()[:6] == bytes([0,0,1,0,9,0])
