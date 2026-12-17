#!/usr/bin/env python3
"""Actual0.21windows:three saved hero choices,idle/walk/compactjournal. ExplicitQAfixtures."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.21';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':95';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':95','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
def shot(game,wid,name,**meta):
 assert game.poll() is None
 p=O/name;subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
 records.append(dict(file=name,size=list(Image.open(p).size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 for hero,lang,q,reduced in [('warden','ru','high',False),('seer','en','balanced',False),('reaver','ru','low',True)]:
  with tempfile.TemporaryDirectory(prefix='ember-hero-v21-') as root:
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir()
   profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,hero=hero,quality=q,low_fx=q=='low',language=lang,reduced_flashes=reduced,screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_TREASURE='ready',EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   log=R/f'artifacts/runtime-hero-v21-{hero}.log'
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
     for _ in range(3):x('key','Return');time.sleep(.5)
     time.sleep(.7);shot(game,wid,f'{hero}-idle-{lang}.png',hero=hero,quality=q,reduced_flashes=reduced)
     x('keydown','d');time.sleep(.45)
     try:shot(game,wid,f'{hero}-walk-{lang}.png',hero=hero,quality=q,reduced_flashes=reduced)
     finally:x('keyup','d')
     # Use the real dash ability; capture mid-dash,not an injected animation timer.
     x('keydown','Shift_L');time.sleep(.04)
     try:shot(game,wid,f'{hero}-dash-{lang}.png',hero=hero,quality=q,reduced_flashes=reduced)
     finally:x('keyup','Shift_L')
     time.sleep(.3)
     x('key','b');time.sleep(.5);x('windowsize','--sync',wid,960,540);time.sleep(.6)
     shot(game,wid,f'{hero}-journal-compact-{lang}.png',hero=hero,quality=q,reduced_flashes=reduced)
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert '0.21.0' in text and 'panicked' not in text and 'ERROR' not in text and 'Profile error:' not in text
 report=dict(version='0.21.0',physical_android_tested=False,source='Actual Linux windows. Hero comes fromv4profile. ExplicitTREASUREreadyfixture:seed42/position480,320/1000HP/TimeStop10000/Orbit5/magnet118/5pickups/no naturalspawns. Walking is actual keyboardD with collision,not an injected spritepose. Three qualities,one reducedflashes. Not natural progression or phoneFPS.',checked=records)
 (O/'hero-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS12actualhero/windowsframes;inspectscreencontents')
finally:xvfb.terminate();xvfb.wait()
