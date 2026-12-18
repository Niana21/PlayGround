#!/usr/bin/env python3
"""Actual Linux render-only heading evidence; NOT combat/touch/FPS validation."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/next-motion';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':93'
e['LD_LIBRARY_PATH']='/var/tmp/ember-libs/usr/lib/x86_64-linux-gnu:'+e.get('LD_LIBRARY_PATH','')
binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-next-desktop/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':93','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):
 return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
try:
 time.sleep(.6)
 for i,biome in enumerate(['forest','desert','frost','mire','crypt','abyss','volcano','storm']):
  lang='ru' if i%2==0 else 'en';q='high' if i%2==0 else 'low';size=(1280,720) if i%2==0 else (960,540)
  for mode in ['live','frozen']:
   with tempfile.TemporaryDirectory(prefix='ember-motion-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME=biome,EMBERFIELD_SMOKE_PROJECTILES=mode)
    log=R/f'artifacts/next-pass/runtime-{biome}-{mode}.log'
    with log.open('w') as f:
     game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
     try:
      for _ in range(180):
       if game.poll() is not None:raise RuntimeError(log.read_text())
       p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
       if p.returncode==0:wid=p.stdout.splitlines()[0];break
       time.sleep(.1)
      else:raise RuntimeError('no window')
      x('windowfocus','--sync',wid);time.sleep(2)
      for _ in range(3):x('key','Return');time.sleep(.7)
      x('windowsize','--sync',wid,*size);time.sleep(1)
      n=f'{biome}-{mode}-{lang}.png';p=O/n
      subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
      assert Image.open(p).size==size
      records.append(dict(file=n,biome=biome,mode=mode,language=lang,quality=q,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert all(s not in text for s in ['panicked','ERROR','Profile error:']),text
 (O/'runtime-checks.json').write_text(json.dumps(dict(status='development patch on 0.22.0, not a new Android release',source='Actual Linux windows. Eight injected zero-damage shots/biome, eight headings, elapsed=1.17, simulation held. Frozen mode injects time_stop=4. Camera/positions/profile prepared, not earned combat or motion/FPS proof.',physical_android_tested=False,checked=records),indent=2)+'\n')
 print('PASS16real Linux render-only projectile windows')
finally:
 xvfb.terminate();xvfb.wait()
