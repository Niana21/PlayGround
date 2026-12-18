#!/usr/bin/env python3
"""Explicit render-only zone-age fixtures. Actual pixels, NOT earned combat/FPS."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.22';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':95';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':95','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
try:
 time.sleep(.6)
 for mode,lang,q in [('normal','ru','high'),('normal','en','low'),('evolved','ru','low'),('evolved','en','high')]:
  with tempfile.TemporaryDirectory(prefix='ember-fire-v22-') as root:
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest',EMBERFIELD_SMOKE_FIRE=mode)
   log=R/f'artifacts/runtime-fire-v22-{mode}-{lang}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     for _ in range(150):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     else:raise RuntimeError('no window')
     x('windowfocus','--sync',wid);time.sleep(3)
     for _ in range(3):x('key','Return');time.sleep(1)
     for size in [(1280,720),(960,540)]:
      x('windowsize','--sync',wid,*size);time.sleep(1.5)
      n=f'fire-{mode}-{lang}-{size[0]}.png';p=O/n
      subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
      assert Image.open(p).size==size
      records.append(dict(file=n,size=list(size),mode=mode,quality=q,reduced_flashes=q=='low',sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   t=log.read_text();assert '0.22.0' in t and all(s not in t for s in ['panicked','ERROR','Profile error:']),t
 (O/'fire-runtime-checks.json').write_text(json.dumps(dict(version='0.22.0',physical_android_tested=False,source='Actual Linux windows. RENDER-ONLY fixture freezes simulation via debug-onlySMOKE_FIRE; three injected zones at age0.2/duration-.7/duration-.03, radius82, damage0, left/center/right. Flame3; normal2.6s/evolved4s. Age/zone positions are NOT naturally earned or a gameplay/FPS test. Real damaging expiry/cadence tested independently in flame_timing.',checked=records),indent=2)+'\n')
 print('PASS8actual fire-lifetime render fixtures; semantic visual inspection required')
finally:xvfb.terminate();xvfb.wait()
