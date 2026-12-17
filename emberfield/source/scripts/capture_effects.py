#!/usr/bin/env python3
"""Actual Linux runtime: both flash policies and compact settings. Not frame-identical A/B or phone FPS."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.21';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':97';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':97','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True).stdout.strip()
records=[]
def shot(wid,name,**meta):
 p=O/name;subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45);im=Image.open(p);records.append(dict(file=name,size=list(im.size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 for b,q,lang in [('forest','high','ru'),('storm','low','en')]:
  for reduced in [False,True]:
   mode='reduced' if reduced else 'standard'
   with tempfile.TemporaryDirectory(prefix='ember-effects-v21-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir()
    profile.write_text(json.dumps(dict(version=4,best_seconds=123,total_kills=45,runs=3,low_fx=q=='low',quality=q,language=lang,reduced_flashes=reduced,screen_shake=False)))
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SHOWCASE='1',EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_BIOME=b)
    log=R/f'artifacts/runtime-effects-v21-{b}-{mode}.log'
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
      for _ in range(12):time.sleep(.6);x('key','1')
      for _ in range(10):x('key','1');time.sleep(.12)
      shot(wid,f'{b}-effects-{mode}-{lang}.png',reduced_flashes=reduced,quality=q,fixture='SMOKE_SHOWCASE:seed42/elapsed80s/1000HP/six authored weapon levels/three local enemies + normalAI/director.12periodicchoices+finaldrain;not natural progression or pixel-identical timing.')
      # Open settings through the actual pause button, then compact window.
      x('key','space');time.sleep(.4);x('mousemove',640,532,'sleep','0.3','mousedown',1,'sleep','0.2','mouseup',1);time.sleep(.7)
      x('windowsize','--sync',wid,960,540);time.sleep(.7)
      shot(wid,f'{b}-settings-{mode}-compact-{lang}.png',reduced_flashes=reduced,quality=q)
      # Actual compact row6 left button; verify immediate disk persistence and progress preservation.
      x('mousemove',266,397,'sleep','0.3','mousedown',1,'sleep','0.2','mouseup',1);time.sleep(.5)
      saved=json.loads(profile.read_text());assert saved['reduced_flashes'] is not reduced
      assert (saved['best_seconds'],saved['total_kills'],saved['runs'])==(123,45,3)
      x('sleep','0.3','mousedown',1,'sleep','0.2','mouseup',1);time.sleep(.5);assert json.loads(profile.read_text())['reduced_flashes'] is reduced
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert '0.21.0' in text and 'panicked' not in text and 'ERROR' not in text and 'Profile error:' not in text,text
 report=dict(version='0.21.0',physical_android_tested=False,source='Actual Linux windows. Old v4profiles prewritten with reduced_flashes on/off;not phone measurements. Showcase injections disclosed perframe. Standard/reduced captures have independent real-time simulation timing, not controlled pixelA/B.',checked=records,actual_pointer_toggle_and_disk_save_verified=True)
 (O/'effects-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS8actual runtime frames:4showcase+4compactsettings;inspectscreen contents')
finally:xvfb.terminate();xvfb.wait()
