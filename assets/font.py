"""Rebuild the portable fonts with fonttools and Debian fonts-noto-cjk."""
import sys
from pathlib import Path
from fontTools import subset
from fontTools.ttLib import TTFont

base = Path(__file__).resolve().parent
controls = ''.join(p.read_text() for p in (base.parent/'src').rglob('*.rs'))
controls += ''.join(map(chr, range(32,127)))+'简体中文繁體中文字幕测试英文默认日语国语英语双声道'

def make(family, chars):
    font = TTFont('/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc',fontNumber=2)
    selector = subset.Subsetter()
    selector.populate(text=chars)
    selector.subset(font)
    compact = family.replace(' ','')
    for name in font['name'].names:
        if name.nameID in (1, 3, 4, 6, 16):
            name.string=(compact if name.nameID==6 else family).encode(name.getEncoding())
    cff=font['CFF '].cff
    cff.fontNames[0]=compact
    cff[0].FamilyName=family
    cff[0].FullName=family
    font.save(base/(compact+'.otf'))

make('zplayer UI', controls)
if "--ui-only" in sys.argv:
    sys.exit(0)

cjk = ''.join(bytes([a,b]).decode(enc,errors='ignore')
              for enc in ('gb2312','big5') for a in range(0xa1,0xff) for b in range(0x40,0xff))
make('zplayer Text', controls+cjk)
