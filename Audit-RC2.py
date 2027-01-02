import csv, re, bisect, statistics as st, subprocess, sys, json, math, collections
from pathlib import Path
root,clips=map(Path,sys.argv[1:])
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()=='1c4cb02c874ab025218925c189e280d0ea0dddf3'
subprocess.run(['sha256sum','--quiet','-c','SHA256SUMS.txt'],cwd=root,check=True)
d={}
for name,n in re.findall(r'\(data/([\w-]+).csv\) \| (\d+) ',(root/'HANDOFF.md').read_text(encoding='utf-8')):
    a=d[name]=list(csv.DictReader((root/'data'/(name+'.csv')).open(encoding='utf-8-sig')))
    assert len(a)==int(n) and all(None not in r and None not in r.values() and int(r['trial'])==i for i,r in enumerate(a,1)),name
    for r in a:
        for v in r.values():
            if v.startswith('['):json.loads(v)
    print(name,n,*(collections.Counter(r[k] for r in a) for k in ('Status','status','code','badDevice','allocation','invalid') if k in a[0]))
assert len(d)==46
print('rows',sum(map(len,d.values())))
def groups(name,fields):
    g=collections.defaultdict(list)
    for r in d[name]:g[tuple(r[k] for k in fields.split())].append(r)
    return g
def med(a,k):return st.median(float(r[k]) for r in a)
def timeline(clip):
    p=json.loads(subprocess.check_output(['ffprobe','-v','error','-show_entries','packet=pts:stream=time_base','-of','json',clips/(clip+'.mp4')]))
    assert p['streams'][0]['time_base']=='1/12288'
    return sorted(i['pts']/12288 for i in p['packets'])
v={name:timeline(name) for name in ('stress30','cfr24')}
def expect(t,video='stress30'):
    pts=v[video]
    return pts[bisect.bisect_left(pts,t-.00001)]
for name in ('pair','frozen','keys','plain-keys','rc1-control'):
    for key,a in groups(name,'profile clip round').items():
        first=float(a[0]['target'])-3
        misses=drift=0
        for i,r in enumerate(a):
            t=float(r['target'])
            assert abs(expect(t,key[1])-float(r['expected']))<1e-5
            misses+=abs(expect(t,key[1])-float(r['actual']))>1e-5
            if r['goal']:drift+=abs(t-first-3*(5-abs((i+1)%10-5)))>1e-5
            if name=='frozen' and i==27 or name=='pair' and i==1: assert abs(t-79973/12288)<1e-6
        if misses or drift: print('errors',name,key,misses,drift,(float(a[-1]['actual'])-first)*1000)
        assert name=='rc1-control' or not (misses or drift)
for name in ['isolate','dll']:
    print(name,collections.Counter((r['threads'],r['mode'],abs(float(r['actual'])-79973/12288)<1e-5) for r in d[name]))
for r in d['visual']:
    assert r['valid']=='True' and r['win51']=='66' and r['seeksAtSample']=='2'
for r in d['picture']:
    if int(r['idx'])>=11:assert r['win143' if r['k']=='RC1' else 'win51']=='66'
for r in d['rgb']:
    assert r['best']==r['mseWinner']==('143' if 'RC1' in r['case'] or '-1-4-' in r['case'] else '51')
for name in ('repeat','dwell','held'):
    for r in d[name]:
        assert abs(json.loads(r['landed'])[-1]-expect(float(r['goal'])))<1e-5
        if 'eventTimes' in r:assert len(json.loads(r['eventTimes']))==int(r['received'])+1
for k,a in groups('repeat','k workers hold').items(): print(k,[r['received'] for r in a],med(a,'afterRelease'))
print('taps',collections.Counter((r['path'],int(r['arrived'])<88,r['commands']) for r in d['taps'] if int(r['idx'])))
assert all(float(r['netMs'])==0 for r in d['anchor'])
for s in d['summary']:
    a=[r for r in d['runs'] if all(r[k]==s[k] for k in ('Clip','Profile','Mode')) and r['Round']!='0' and r['Status']=='ok']
    assert len(a)==int(s['Valid'])==3
    for k,vv in s.items():
        if k.startswith('median_') and vv: assert abs(med(a,k[7:])-float(vv))<.011
for key,a in groups('desktop','Clip Profile').items():
    ms=sorted(float(r['ScreenMs']) for r in a if int(r['Round'])>0 and r['Status']=='ok')
    assert len(ms)==20
    print(key,st.median(ms),ms[18])
for key,a in groups('extra','clip key').items():print(key,'reverse',st.median(json.loads(r['lat'])[1] for r in a),'ws',med(a,'ws'))
for key,a in groups('timing','clip key').items():print(key,'D3D11',med(a,'device'))
for r in d['peaks']:
    a=[e for e in d['memory'] if e['sample']==r['sample']]
    assert len(a)==int(r['samples'])
    for k in ['working_MiB','private_MiB','dedicated_MiB','shared_MiB']:assert max(float(e[k]) for e in a)==float(r[k])
for k,a in sorted(groups('peaks','clip k mode').items()):
    print(k,*[med(a,i) for i in ['dedicated_MiB','working_MiB','private_MiB','cpu']])
for r in d['resources']:
    assert r['hwdec']==r['hwdec_end']=='d3d11va' and r['vo_drop']==r['decoder_drop']=='0'
    if r['sample']=='soak': print('soak',r['frames'],r['play_cpu_pct'],r['play_s'])
for k in ['working_MiB','private_MiB','dedicated_MiB','shared_MiB']:
    print(k,med(d['soak'][2:32],k),med(d['soak'][-30:],k))
assert all(r['expected']=='True' and r['devices']=='1' for r in d['switch'])
assert all(r['switched']=='1' for r in d['selection'])
assert all(r['landed']=='4.208333' for r in d['scrubs'])
assert all(r['status']=='ok' for r in d['quick'])
print('verified')
