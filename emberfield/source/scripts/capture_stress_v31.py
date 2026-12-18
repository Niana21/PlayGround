#!/usr/bin/env python3
"""Prepared armed desktop run, actual input and normal simulation; no timing proof."""
from pathlib import Path
import os,subprocess,tempfile,time,json,hashlib,re
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.31-stress';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':97';binary='/var/tmp/ember-v27-target/debug/emberfield'
xvfb=subprocess.Popen(['Xvfb',':97','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*(['key','--delay','180',*map(str,a[1:])] if a and a[0]=='key' else list(map(str,a)))],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
try:
 time.sleep(.6)
 with tempfile.TemporaryDirectory(prefix='ember-stress-') as root:
  p=Path(root)/'emberfield/profile.json';p.parent.mkdir();p.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality='high',low_fx=False,language='ru',reduced_flashes=False,screen_shake=False)))
  env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest',EMBERFIELD_SMOKE_STATS='full')
  log=R/'artifacts/v31/runtime-stress.log'
  with log.open('w') as f:
   game=subprocess.Popen([binary],env=env,stdout=f,stderr=f);key=None
   try:
    for _ in range(240):
     if game.poll() is not None:raise RuntimeError(log.read_text())
     p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
     if p.returncode==0:wid=p.stdout.splitlines()[0];break
     time.sleep(.1)
    else:raise RuntimeError('no window')
    x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(1.5)
    for attempt in range(30):
     nav=Path(root)/'nav.png';subprocess.run(['import','-window',wid,str(nav)],env=e,check=True,timeout=45)
     im=Image.open(nav).convert('RGB');border=im.crop((40,105,290,135)).tobytes()
     if sum(border[i:i+3]==bytes((191,51,82)) for i in range(0,len(border),3))>200:break
     x('key','Return');time.sleep(1.)
    else:raise RuntimeError('did not reach playing HUD')
    for i,d in enumerate(['w','a','s','d']*3):
     x('key','1');time.sleep(.1) # actual documented choice shortcut, not Enter
     if key:x('keyup',key)
     x('keydown',d);key=d
     if i%3==0:x('key','Shift_L')
     # Real-time wait is only input scheduling, not a frame-time measurement.
     time.sleep(3.)
     name=f'stress-{i}-ru-1280.png';p=O/name
     subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
     assert Image.open(p).size==(1280,720)
     records.append(dict(file=name,size=[1280,720],sha256=hashlib.sha256(p.read_bytes()).hexdigest(),sample=i,input=d,dash_requested=i%3==0,language='ru',quality='high',held=False))
     # If a genuine level choice appeared, Digit1 accepts the first real card.
     x('key','1')
   finally:
    if key:subprocess.run(['xdotool','keyup',key],env=e,capture_output=True,timeout=15)
    game.terminate()
    try:game.wait(timeout=10)
    except subprocess.TimeoutExpired:game.kill();game.wait()
  text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
  samples=[dict(entries=int(a),bytes=int(b)) for a,b in re.findall(r'PIXEL_RASTER_CACHE entries=(\d+) bytes=(\d+)',text)]
  assert samples,'run did not reach periodic cache diagnostic'
  assert len(records)==12 and len({r['sha256'] for r in records})==12
  (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.31.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v31/compiled-inputs.json').read_bytes()).hexdigest(),source='Actual input in normally advancing simulation. Prepared rank3 weapons and24enemy stats via existing STATS hook, SURVEY start; STATS sets10000HP and quiet spawning. No held simulation or forced animation.12WASD samples, four requested Shift dashes, Digit1 accepts genuine choices. Not natural progression/device/FPS proof.',cache_diagnostic_samples=samples,physical_android_tested=False,checked=records),ensure_ascii=False,indent=2)+'\n')
  print('PASS12actual advancing stress-input screenshots; cache diagnostics',samples)
finally:xvfb.terminate();xvfb.wait()
