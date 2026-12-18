#!/usr/bin/env python3
"""Actual Linux client captures; inspector views explicitly labelled, not a playthrough."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,json,hashlib,tempfile,re
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.34-worlds';O.mkdir(exist_ok=True,parents=True)
B=Path('/var/tmp/ember-v33-target/debug/emberfield');env=os.environ.copy();env.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan')
records=[];actions=[]
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=env,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
def key(k,t=.20):x('keydown',k);time.sleep(t);x('keyup',k);time.sleep(.5)
def click(wid,a,b):x('mousemove','--window',wid,a,b);time.sleep(.12);x('mousedown',1);time.sleep(.23);x('mouseup',1);time.sleep(.6)
def shot(wid,name,kind):
 p=O/(name+'.png');subprocess.run(['import','-window',wid,str(p)],env=env,check=True,timeout=45)
 im=Image.open(p).convert('RGB');assert len(im.getcolors(im.width*im.height))>30
 records.append(dict(file=str(p.relative_to(R)),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),size=list(im.size),source=kind))
with tempfile.TemporaryDirectory(prefix='ember-world-profile-') as td:
 for seed,room in [(41,None),(0,None),(42,None),(41,24),(41,43),(42,33)]:
  name=f'seed-{seed}'+(f'-room-{room}' if room is not None else '')
  e=env.copy();e['XDG_DATA_HOME']=td;e['EMBERFIELD_WORLD_SEED']=str(seed)
  if room is not None:e['EMBERFIELD_WORLD_INSPECT']=str(room)
  log=R/f'artifacts/v34/runtime-{name}.log'
  with log.open('w') as f:
   game=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
   try:
    for _ in range(300):
     if game.poll() is not None:raise RuntimeError(log.read_text())
     p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
     if p.returncode==0:wid=p.stdout.splitlines()[-1];break
     time.sleep(.1)
    else:raise RuntimeError('window timeout')
    x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(2)
    kind='Actual ordinary Linux client from generated spawn; seeded, no prepared position.' if room is None else f'Actual Linux client; desktop-only inspector prepared at generated room {room}; NOT natural progression.'
    if seed==41 and room is None:shot(wid,'menu',kind)
    key('Return');shot(wid,name+'-start',kind)
    if room is None:
     key('m');shot(wid,name+'-atlas',kind)
     if seed==41:
      x('windowsize','--sync',wid,640,360);time.sleep(.8);shot(wid,'atlas-compact',kind)
      x('windowsize','--sync',wid,1280,720);time.sleep(.8)
     key('m')
    if seed==41 and room is None:
     key('Tab');shot(wid,'runes',kind);key('Tab')
     key('d',.7);key('space',.45);shot(wid,'movement',kind)
     key('d',4.0);key('m');shot(wid,'atlas-explored',kind);key('m')
     key('Escape');shot(wid,'pause',kind)
     click(wid,600,426);shot(wid,'new-world',kind)
     seeds=re.findall(r'WORLD_STARTED seed=(\d+)',log.read_text());assert len(seeds)==2 and seeds[0]!=seeds[1],seeds
     newseed=seeds[-1];key('Escape');click(wid,600,484);shot(wid,'repeat-seed',kind)
     seeds=re.findall(r'WORLD_STARTED seed=(\d+)',log.read_text());assert len(seeds)==3 and seeds[-1]==newseed,seeds
     actions.append(dict(action='Actual mouse clicks: new world then explicit same-seed replay',seeds=seeds,verified=True))
     key('Escape');x('windowsize','--sync',wid,640,360);time.sleep(.8);shot(wid,'pause-compact',kind)
    if room is not None:
     key('m');shot(wid,name+'-atlas',kind);key('m')
     key('Tab');shot(wid,name+'-runes',kind)
   finally:
    game.terminate()
    try:game.wait(timeout=10)
    except subprocess.TimeoutExpired:game.kill();game.wait()
  text=log.read_text();assert 'panicked' not in text and 'ERROR' not in text,text
result=dict(version='0.34.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),physical_android_tested=False,frames=records,actions=actions,limits=['Linux llvmpipe, not Android/performance evidence','Inspector positions are prepared; full controls-only routes are separately simulated'])
(O/'runtime-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('CAPTURED',len(records),'actual Linux frames; manually review before packaging')
