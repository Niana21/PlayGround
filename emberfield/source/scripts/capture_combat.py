#!/usr/bin/env python3
"""Evolving combat evidence; elapsed41s/1000HP/orbit1 injected, then actual fixed-step AI and keyboard choices. Not natural progression or phone FPS."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.22';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':99'
binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':99','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True).stdout.strip()
records=[]
try:
 time.sleep(.6)
 for b in ['forest','storm']:
  with tempfile.TemporaryDirectory(prefix='ember-actions-v22-') as profile:
   env=e.copy();env.update(XDG_DATA_HOME=profile,EMBERFIELD_SMOKE_DIRECTOR='1',EMBERFIELD_SMOKE_BIOME=b,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_LANG='ru')
   log=R/f'artifacts/runtime-combat-v22-{b}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     wid=None
     for _ in range(120):
      if game.poll() is not None:raise RuntimeError(b+' game exited')
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     assert wid
     x('windowfocus','--sync',wid);time.sleep(2)
     for _ in range(3):x('key','Return');time.sleep(.5)
     for _ in range(15):time.sleep(2);x('key','1')
     # Let key events reach the game and clear queued level choices before the frame.
     for _ in range(10):x('key','1');time.sleep(.12)
     time.sleep(.15)
     name=f'{b}-combat-live-ru.png';subprocess.run(['import','-window',wid,str(O/name)],env=e,check=True,timeout=45)
     im=Image.open(O/name);assert im.size==(1280,720)
     records.append(dict(biome=b,file=name,sha256=hashlib.sha256((O/name).read_bytes()).hexdigest(),size=list(im.size)))
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert 'panicked' not in text and 'ERROR' not in text and 'Profile error:' not in text
   assert '0.22.0' in text
 report=dict(version='0.22.0',source='Actual Linux Bevy evolving combat fixture:seed42/position480,320/1000HP/elapsed41s/orbit1 injected. Then30s walltime running actual AI/director, keyboard1 every2s plus a short final input drain to resolve possible queued level choices. No injected attack state or TimeStop. Not natural initial progression, balance proof or phone FPS.',physical_android_tested=False,checked=records)
 (O/'combat-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
 print('PASS2actual evolving-combat fixtures; current0.21windows; no panic/error. Inspect images; injection is disclosed in manifest.')
finally:xvfb.terminate();xvfb.wait()
