import sys,subprocess,os
from pathlib import Path
for flags in (['--headless'],[]):
    env=dict(os.environ,ZPLAYER_LOG=str(Path('player.log').resolve()))
    try:
        result=subprocess.run([sys.argv[1],'--probe',*flags,'--speed','1.5',str(Path('sample.mp4').resolve())],
            env=env,timeout=40,text=True,stdout=subprocess.PIPE)
        print(result.stdout,flush=True)
        assert result.returncode==0 and 'video=640x360 speed=1.500000 sid=1' in result.stdout
        if not flags: assert 'vo=libmpv' in result.stdout
    except Exception:
        if Path('player.log').exists():print(Path('player.log').read_text()[-5000:])
        raise

# Accurate seeks exercise the window renderer beyond the initial restart.
result=subprocess.run([sys.argv[1],'--measure-seek',str(Path('sample.mp4').resolve())],
    timeout=55,text=True,stdout=subprocess.PIPE,check=True)
print(result.stdout,flush=True)
assert result.stdout.count('target_s=')==3
assert all(abs(float(row.split("error_ms=")[1].split()[0])) < 50 for row in result.stdout.splitlines() if "target_s=" in row)

# Exercise a real window and a Launch Services Open Documents event. The
# command-line probe skips the idle UI, bindings, and playlist restore.
import time
log = Path('interactive.log').resolve()
app = Path(sys.argv[1]).parents[2]
movie = Path('sample.mp4').resolve()
p = subprocess.Popen([sys.argv[1]],env=dict(os.environ,ZPLAYER_LOG=str(log)))
def await_message(token):
    for _ in range(150):
        if log.exists() and token in log.read_text(errors='replace'):
            print('Observed', token,flush=True)
            return
        if p.poll() is not None:break
        time.sleep(.1)
    raise RuntimeError('Did not observe '+token)
try:
    await_message('uniform sampler2D osdtex')
    subprocess.run(['/usr/bin/open','-a',str(app),str(movie)],check=True,timeout=10)
    await_message('sample.mp4')
    await_message('sample.zh.srt')
    await_message('VO: [libmpv]')
    time.sleep(1)
    assert p.poll() is None
except Exception:
    if log.exists():print(log.read_text(errors='replace')[-6000:])
    raise
finally:
    if p.poll() is None:
        p.terminate()
        p.wait(timeout=10)
