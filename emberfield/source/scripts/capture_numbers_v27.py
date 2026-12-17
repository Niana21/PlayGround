#!/usr/bin/env python3
"""Actual desktop windows of prepared hit/dash contexts. Not Android/FPS proof."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.27-feedback';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':93'
e['LD_LIBRARY_PATH']='/var/tmp/ember-v27-libs/usr/lib/x86_64-linux-gnu:'+e.get('LD_LIBRARY_PATH','')
binary='/var/tmp/ember-v27-target/debug/emberfield'
xvfb=subprocess.Popen(['Xvfb',':93','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
(O/'runtime-checks.json').unlink(missing_ok=True)
try:
 time.sleep(.6)
 for lang,q,biome in [('ru','high','forest'),('en','low','crypt')]:
  for mode in ['healthy','dash','hit0','ward','crowded','critical','spread','edge']:
   with tempfile.TemporaryDirectory(prefix='ember-feedback-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME=biome,EMBERFIELD_SMOKE_HIT_FEEDBACK=mode)
    log=R/f'artifacts/v27/runtime-{mode}-{lang}.log'
    with log.open('w') as f:
     game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
     try:
      for _ in range(180):
       if game.poll() is not None:raise RuntimeError(log.read_text())
       p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
       if p.returncode==0:wid=p.stdout.splitlines()[0];break
       time.sleep(.1)
      else:raise RuntimeError('no window')
      x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(1.5)
      # A fixed3Enter sequence can lose an event before the first slow software-GPU
      # frame. Read the actual playing HUD rather than mistaking Vows for gameplay.
      nav=Path(root)/'navigation.png'
      for attempt in range(12):
       subprocess.run(['import','-window',wid,str(nav)],env=e,check=True,timeout=45)
       im=Image.open(nav).convert('RGB')
       if im.size==(1280,720):
        brown=im.crop((24,24,304,26)).tobytes();rgb=list(zip(brown[0::3],brown[1::3],brown[2::3]))
        if rgb.count((122,89,69))>200:break
       x('key','Return');time.sleep(1.2)
      else:raise RuntimeError('did not reach actual playing HUD: '+mode+'/'+lang)
      time.sleep(.8)
      sizes=[(1280,720),(960,540)]
      for size in sizes:
       x('windowsize','--sync',wid,*size);time.sleep(.6)
       name=f'feedback-{mode}-{lang}-{size[0]}.png';p=O/name
       subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
       im=Image.open(p);assert im.size==size and len(im.convert('RGB').getcolors(im.width*im.height))>100
       records.append(dict(file=name,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),mode=mode,screen='playing',language=lang,quality=q,reduced_flashes=q=='low',biome=biome))
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==32
 # Whole-window and central player-region comparisons are expected to differ.
 # In reduced mode the impact pose is suppressed and identical stages are intentional.
 for lang in ['ru','en']:
  healthy=Image.open(O/f'feedback-healthy-{lang}-1280.png').crop((570,300,710,450)).tobytes()
  dash=Image.open(O/f'feedback-dash-{lang}-1280.png').crop((570,300,710,450)).tobytes()
  hurt=Image.open(O/f'feedback-hit0-{lang}-1280.png').crop((570,300,710,450)).tobytes()
  assert healthy!=dash and healthy!=hurt and hurt!=dash
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.27.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v27/compiled-inputs.json').read_bytes()).hexdigest(),source='Actual Linux windows. Prepared hero position/quiet battlefield/eight context enemies. Hit modes use an actual hazard and tick, then hold chosen hurt clock stages. Crowded/critical/spread/edge modes inject96enemy numbers before real damage. Critical mode puts all96at one location; spread uses wide spacing; edge places labels partly outside the viewport. Suppression is cosmetic, not reward/damage aggregation. Dash calls real dash but is held before movement. Reduced flashes enabled for EN/Low. Not earned progression, natural combat density or Android/FPS evidence.',physical_android_tested=False,playing_screen_check='At1280x720 require brown health panel upper border before accepting gameplay; Return is ignored in Playing. Reject missing/delayed menu transition.',checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS32actual legible-number/hit/dash Linux windows; manual visual inspection still required')
finally:xvfb.terminate();xvfb.wait()
