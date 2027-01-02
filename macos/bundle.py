"""Create and audit a relocatable single-architecture zPlayer application."""
import os, plistlib, re, shutil, subprocess, sys
from pathlib import Path
def run(*args):
    return subprocess.check_output(args, text=True)
import json
release=json.loads(run('cargo','metadata','--locked','--no-deps','--format-version','1'))['packages'][0]['version']
app=Path('dist/zPlayer.app/Contents')
lib=app/'Frameworks'
res=app/'Resources'
exe=app/'MacOS/zPlayer'
for d in (lib,res,exe.parent):
    d.mkdir(parents=True,exist_ok=True)
prefix=Path(os.environ['MPV_PREFIX'])
shutil.copy2('target/release/zplayer',exe)
shutil.copy2('LICENSE',res/'LICENSE.txt')
shutil.copy2('assets/Fluent-LICENSE.txt',res)
shutil.copy2(prefix/'GPL.txt',res)
shutil.copy2('macos/NOTICE.md',res)
shutil.copy2('zPlayer.icns',res)
def links(f):
    return [line.strip().split(' (compatibility version')[0] for line in run('otool','-L',f).splitlines()[1:]]
def system(s):
    return s.startswith(('/usr/lib/','/System/Library/'))
queue=[exe]
arch=os.uname().machine
version=(13,0)
for f in queue:
    assert run('lipo','-archs',f).strip()==arch, f
    meta=run('otool','-l',f)
    for num in re.findall(r'^\s*(?:minos|version) (\d+\.\d+)',meta,flags=re.M):
        if 'minos '+num in meta:
            version=max(version,tuple(map(int,num.split('.'))))
    changes=[]
    if f!=exe:
        changes+=['-id','@loader_path/'+f.name]
    for dep in dict.fromkeys(links(f)):
        if system(dep):continue
        base=Path(dep).name
        if base==f.name:continue
        dest=lib/base
        if not dest.exists():
            src=prefix/'lib'/base
            if not src.is_file():
                raise RuntimeError(f'Unresolved {dep} for {f}')
            shutil.copy2(src,dest)
            queue.append(dest)
        new=('@executable_path/../Frameworks/' if f==exe else '@loader_path/')+base
        if dep!=new:changes+=['-change',dep,new]
    if changes:run('install_name_tool',*changes,f)
    for dep in links(f):
        if not system(dep):
            assert dep.startswith(('@loader_path/','@executable_path/../Frameworks/')) and (lib/Path(dep).name).is_file(), dep
    if f!=exe:run('codesign','--force','--sign','-',f)
extensions=re.findall(r'"\.([a-z0-9]+)"',Path('src/platform.rs').read_text().split('pub(crate) const VIDEO:')[1].split('fn wide(')[0])
assert {'mp4','mkv','mp3','webm','mov','flac'} <= set(extensions)
info=dict(CFBundleDisplayName='zPlayer',CFBundleName='zPlayer',CFBundleExecutable='zPlayer',
    CFBundleIdentifier='com.zaxchou.zPlayer',CFBundlePackageType='APPL',CFBundleIconFile='zPlayer.icns',
    CFBundleShortVersionString=release,CFBundleVersion=release,CFBundleDevelopmentRegion='en',
    CFBundleLocalizations='en zh-Hans zh-Hant ja ko es de fr ru tr pt uk ar'.split(),
    NSHighResolutionCapable=True,NSPrincipalClass='NSApplication',LSMinimumSystemVersion='.'.join(map(str,version)),
    CFBundleDocumentTypes=[dict(CFBundleTypeName='Media',CFBundleTypeRole='Viewer',LSHandlerRank='Alternate',
                                CFBundleTypeExtensions=extensions)])
(app/'Info.plist').write_bytes(plistlib.dumps(info))
(res/'Build.txt').write_text('https://github.com/zaxchou/zPlayer/tree/'+os.environ['GITHUB_SHA']+'\n'+
    '\n'.join(sorted(p.name for p in lib.iterdir()))+'\n')
print(arch,'minimum macOS',info['LSMinimumSystemVersion'],'dependencies',len(queue)-1)
run('codesign','--force','--sign','-',app.parent)
run('codesign','--verify','--deep','--strict',app.parent)
