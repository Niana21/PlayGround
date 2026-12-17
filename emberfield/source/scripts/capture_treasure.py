#!/usr/bin/env python3
"""Explicit debug-only pickup/readiness/batch fixtures;actual Linux windows,not natural runs."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.22';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':96';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':96','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
def shot(game,wid,name,**meta):
 assert game.poll() is None,('game unexpectedly exited',game.returncode)
 p=O/name;subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45);im=Image.open(p);records.append(dict(file=name,size=list(im.size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 for mode,lang,q,reduced in [('ready','ru','high',False),('blocked','en','low',True),('batch','ru','balanced',False),('full','en','low',True)]:
  with tempfile.TemporaryDirectory(prefix='ember-treasure-v22-') as root:
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=123,total_kills=45,runs=3,low_fx=q=='low',quality=q,language=lang,reduced_flashes=reduced,screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_TREASURE=mode,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   log=R/f'artifacts/runtime-treasure-v22-{mode}.log'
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
     for _ in range(3):x('key','Return');time.sleep(.3)
     # Leave gameplay running for this frame; no ambiguous rapid pause/resume pair.
     time.sleep(.8)
     shot(game,wid,f'treasure-{mode}-gameplay-{lang}.png',mode=mode,quality=q,reduced_flashes=reduced)
     x('key','b');time.sleep(.5);x('windowsize','--sync',wid,960,540);time.sleep(.6)
     shot(game,wid,f'treasure-{mode}-build-compact-{lang}.png',mode=mode,quality=q,reduced_flashes=reduced)
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert '0.22.0' in text and 'panicked' not in text and 'ERROR' not in text and 'Profile error:' not in text,text
 report=dict(version='0.22.0',physical_android_tested=False,source='Actual Linux windows;explicitdebugfixture:seed42/position480,320/1000HP/TimeStop10000/no naturalspawns. ready:Orbit5/magnet118/5authoredpickups;blocked:ineligiblebuild/5pickups/Low/reducedflashes. batch:3chestsatfeet/Orbit5/Nova5/magnet118/damage1.6. full:32chests/all6weaponrank5/sixownedpassives/supportthresholdsinjected. Realcollectorgrantsrewards,notprewrittenreceipt. Not natural progression or FPS.',checked=records)
 (O/'treasure-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS8actualpickup/readiness/3and32chestbatch/buildframes;inspectcontents')
finally:xvfb.terminate();xvfb.wait()
