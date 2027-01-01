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
