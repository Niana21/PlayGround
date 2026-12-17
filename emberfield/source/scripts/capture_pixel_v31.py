#!/usr/bin/env python3
"""Held actual Linux renderer, 8 headings/bolts/blades/arcs/frost. Not Android/FPS."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.31-pixel';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':96';binary='/var/tmp/ember-v27-target/debug/emberfield'
xvfb=subprocess.Popen(['Xvfb',':96','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*(['key','--delay','180',*map(str,a[1:])] if a and a[0]=='key' else list(map(str,a)))],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
try:
 time.sleep(.6)
 for mode in ['pixels','frozen','evolved','frost']:
  with tempfile.TemporaryDirectory(prefix='ember-pixel-') as root:
   p=Path(root)/'emberfield/profile.json';p.parent.mkdir();p.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality='high',low_fx=False,language='ru',screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest',EMBERFIELD_SMOKE_PROJECTILES=mode)
   log=R/f'artifacts/v31/runtime-pixel-{mode}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     for _ in range(240):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     else:raise RuntimeError('no window')
     x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(1.5)
     for attempt in range(30):
      if 'EMBERFIELD_SMOKE_PIXEL_READY:'+mode in log.read_text():break
      x('key','Return');time.sleep(1.0)
     else:raise RuntimeError('fixture not ready')
     for size in [(1280,720),(960,540)]:
      x('windowsize','--sync',wid,*size);time.sleep(1.)
      name=f'pixel-{mode}-ru-{size[0]}.png';p=O/name
      subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
      im=Image.open(p).convert('RGB');assert im.size==size and len(im.getcolors(im.width*im.height))>100
      records.append(dict(file=name,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),mode=mode,language='ru',quality='high',held=True))
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==8
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.31.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v31/compiled-inputs.json').read_bytes()).hexdigest(),source='Actual held Linux window. Injected 8 hostile headings+8bolts+5orbit blades+2lightning arcs, normal/frozen/evolved/frost. Actual production draw path. Not Android/FPS/natural progression.',physical_android_tested=False,checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS8actual pixel-rendering windows; manual inspection required')
finally:xvfb.terminate();xvfb.wait()
