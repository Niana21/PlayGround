#!/usr/bin/env python3
"""Prepared death/drop cache render evidence + real hero-help screen. Not Android/FPS."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/next-rewards';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':92'
e['LD_LIBRARY_PATH']='/var/tmp/ember-libs/usr/lib/x86_64-linux-gnu:'+e.get('LD_LIBRARY_PATH','')
binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-rewards-desktop/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':92','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
def capture(wid,n,size,**meta):
 x('windowsize','--sync',wid,*size);time.sleep(1)
 p=O/n;subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
 assert Image.open(p).size==size
 records.append(dict(file=n,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 for lang,q,biome in [('ru','high','forest'),('en','low','crypt')]:
  for mode in ['small','large','ready','drained','help']:
   with tempfile.TemporaryDirectory(prefix='ember-cache-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME=biome)
    if mode=='help':env['EMBERFIELD_SMOKE_HERO_HELP']='1'
    else:env['EMBERFIELD_SMOKE_CACHE']=mode
    log=R/f'artifacts/rewards/runtime-{mode}-{lang}.log'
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
      if mode!='help':
       for _ in range(3):x('key','Return');time.sleep(.7)
      for size in [(1280,720),(960,540)]:
       capture(wid,f'cache-{mode}-{lang}-{size[0]}.png',size,mode=mode,screen='heroes' if mode=='help' else 'playing',language=lang,quality=q,biome=biome)
      if mode=='drained':
       x('key','b');time.sleep(1)
       for size in [(1280,720),(960,540)]:capture(wid,f'cache-build-{lang}-{size[0]}.png',size,mode=mode,screen='build',language=lang,quality=q,biome=biome)
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==24
 (O/'runtime-checks.json').write_text(json.dumps(dict(status='development cache+motion patch on0.22; no new APK',source='Actual Linux windows.32physical chests,31faraway except one comparison chest.5or95injected elite deaths use real death/drop path; drained mode really opens32and leaves64. HP/positions/clock/ranks prepared; simulation then held. Help screen is opened via debug startup selector; Build via actual B key. Not earned progression, phone/touch/FPS or natural density proof.',physical_android_tested=False,checked=records),indent=2)+'\n')
 print('PASS24actual cache/help/build Linux windows; visual inspection still required')
finally:xvfb.terminate();xvfb.wait()
