"""Draw original file icons and proof sheets. No runtime dependency."""
from pathlib import Path
import sys

FORMATS = {
    'MP4':'1266D9', 'MKV':'7741D3','AVI':'007E98','MOV':'204697',
    'MP3':'CF550C','FLAC':'00815E','WAV':'106DAF','AAC':'CB3177',
    'M4A':'BD347D','SRT':'516A89','ASS':'495A89','M3U':'337D3B',
    'VIDEO':'176CC8','AUDIO':'BE4C1B'
}
marks = [
    'M-13 -17 Q-13 -22 -8 -19 L18 -3 Q23 0 18 3 L-8 19 Q-13 22 -13 17Z',
    'M-11 -13 L16 -19 V9 A9 8 0 1 1 10 2 V-8 L-5 -5 V14 A9 8 0 1 1 -11 7Z',
    'M-20 -13 H-2 V-6 H-20Z M3 -13 H20 V-6 H3Z M-20 1 H-10 V8 H-20Z M-5 1 H20 V8 H-5Z',
    'M-19 -16 H19 V-10 H-19Z M-19 -3 H19 V3 H-19Z M-19 10 H9 V16 H-19Z',
]
def art(style, name, small=False):
    color='#'+FORMATS[name]
    kind=0 if name in ('MP4','MKV','MOV','AVI','VIDEO') else 2 if name in ('SRT','ASS') else 3 if name=='M3U' else 1
    tag=style+name
    paint=f'url(#{tag})'
    grad=f'<defs><linearGradient id="{tag}" x2=".65" y2="1"><stop stop-color="{color}"/><stop offset="1" stop-color="{color}" stop-opacity=".66"/></linearGradient></defs>'
    def mark(x,y,s,ink):
        return f'<path fill="{ink}" transform="translate({x} {y}) scale({s})" d="{marks[kind]}"/>'
    def label(y,ink):
        return f'<text x="64" y="{y}" text-anchor="middle" fill="{ink}" font-family="DejaVu Sans" font-weight="bold" font-size="{25 if len(name)==3 else 21 if len(name)==4 else 17}">{name}</text>'
    paper='M32 5 H78 L110 37 V108 Q110 121 97 121 H32 Q18 121 18 107 V19 Q18 5 32 5Z'
    fold='M78 5 V26 Q78 37 89 37 H110Z'
    if style=='A':
        pic=f'<path fill="#E6EDF8" stroke="#B7C8DC" stroke-width="2" d="{paper}"/><path fill="#ACBFD8" d="{fold}"/>'
        if small:
            pic+=f'<rect x="8" y="40" width="112" height="84" rx="19" fill="{color}"/>'+mark(64,82,1.63,'white')
        else:
            pic+=mark(61,46,1.06,color)+f'<rect x="8" y="75" width="112" height="44" rx="10" fill="{color}"/>'+label(106,'white')
    elif style=='B':
        box='<rect x="6" y="6" width="116" height="116" rx="29"'
        pic=box+f' fill="#111E44"/>'+box+f' fill="{paint}"/>'
        if small:
            pic+=mark(64,64,1.97,'white')
        else:
            pic+=mark(64,48,1.19,'white')+label(103,'white')
    else:
        pic=f'<path fill="#FAFCFF" stroke="{color}" stroke-width="5" stroke-linejoin="round" d="{paper}"/><path fill="{color}" d="{fold}"/>'
        if small:
            pic+=mark(64,75,1.8,color)
        else:
            pic+=f'<circle cx="59" cy="48" r="25" fill="{color}"/>'+mark(59,48,.75,'white')+label(103,color)
    return grad+pic

def svg(w,h,content):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{content}</svg>'

def proof():
    out='<rect width="1260" height="868" fill="#EBF0F7"/>'
    def txt(x,y,t,size,ink='#182841'):
        return f'<text font-family="DejaVu Sans" x="{x}" y="{y}" font-size="{size}" fill="{ink}" font-weight="bold">{t}</text>'
    out+=txt(46,57,'zPlayer',33)+txt(215,56,'Media file icons',24,'#536682')
    for i,title in enumerate(['Fold + badge','Color tile','Line + seal']):
        style='ABC'[i]
        y=90+254*i
        out+=f'<rect x="32" y="{y}" width="1196" height="234" rx="22" fill="white"/><rect x="250" y="{y+140}" width="956" height="78" rx="14" fill="#202734"/>'
        out+=txt(66,y+82,style,51,'#175BC2')+txt(66,y+116,title,20)+txt(66,y+186,'32 px',17,'#6C7890')
        for j,name in enumerate(['MP4','MKV','MOV','MP3','FLAC','WAV','SRT','M3U']):
            x=311+j*119
            for cy,n in [(y+72,96),(y+179,32)]:
                out+=f'<g transform="translate({x-n/2} {cy-n/2}) scale({n/128})">'+art(style,name,n<40)+'</g>'
    return svg(1260,868,out)

if __name__=='__main__':
    Path(sys.argv[1]).write_text(proof(),encoding='utf-8')
