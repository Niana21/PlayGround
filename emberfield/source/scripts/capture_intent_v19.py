#!/usr/bin/env python3
"""0.19 actual Linux windows, explicit render/status fixtures and pointer banish.
Frozen enemies verify packed texture selection only, not natural AI reachability.
"""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.19';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':94';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':94','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
def shot(game,wid,name,**meta):
 assert game.poll() is None
 p=O/name;subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
 records.append(dict(file=name,size=list(Image.open(p).size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 modes=[('core',s,lang) for s,lang in [('walk','ru'),('windup','ru'),('release','en')]]+[('evolution',s,'en' if s in ['support','active'] else 'ru') for s in ['rank','support','ready','blocked','active']]+[('level','banish','ru')]
 for group,mode,lang in modes:
  with tempfile.TemporaryDirectory(prefix='ember-intent-v19-') as root:
   q='low' if mode in ['release','blocked'] else 'high'
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   env['EMBERFIELD_SMOKE_'+group.upper()]='1' if group=='level' else mode
   log=R/f'artifacts/runtime-intent-v19-{group}-{mode}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     wid=None
     for _ in range(150):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     assert wid;x('windowfocus','--sync',wid);time.sleep(2)
     for _ in range(3):x('key','Return');time.sleep(.35)
     time.sleep(.7)
     if group=='evolution':x('key','b');time.sleep(.5)
     shot(game,wid,f'{group}-{mode}-{lang}.png',fixture=group,mode=mode,quality=q,reduced_flashes=q=='low')
     if group=='level':
      # Coordinates are validated by screenshot review, not assumed evidence.
      x('mousemove','--window',wid,650,540);time.sleep(.3);x('mousedown',1);time.sleep(.15);x('mouseup',1);time.sleep(.5)
      shot(game,wid,'level-banish-after-ru.png',fixture=group,mode='pointer banish; manual verification required')
     else:
      x('windowsize','--sync',wid,960,540);time.sleep(.6)
      shot(game,wid,f'{group}-{mode}-compact-{lang}.png',fixture=group,mode=mode,quality=q,reduced_flashes=q=='low')
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert '0.19.0' in text and all(t not in text for t in ['panicked','ERROR','Profile error:']),text
 report=dict(version='0.19.0',physical_android_tested=False,source='Actual Linux windows. Seed42 (env41 plus start increment), position480,320/1000HP. core:6actors/10000HP/damage0. walk:speed0/attackclock10000/noTimeStop for true colors and running animation; windup/release:TimeStop10000 with windup0.3 or action_left0.16 INJECTED and frozen, not AI reachability. evolution:weapon ranks/support thresholds/banned or active flags INJECTED to exercise truthful UI, not earned progression. level:xp11 only; real choice generator and pointer action. No performance claims.',checked=records)
 (O/'intent-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS18actualLinuxfixtureframes;manual pointer/card verification required')
finally:xvfb.terminate();xvfb.wait()
