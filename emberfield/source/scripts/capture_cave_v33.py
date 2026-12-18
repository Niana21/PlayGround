#!/usr/bin/env python3
"""Actual Linux window captures. Prepared views explicitly labelled; no Android claims."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,json,hashlib,tempfile
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.33-cave';O.mkdir(exist_ok=True,parents=True)
B=Path('/var/tmp/ember-v33-target/debug/emberfield');env=os.environ.copy();env.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan')
records=[]
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=env,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
def hold(key,t=.6):x('keydown',key);time.sleep(t);x('keyup',key);time.sleep(.6)
def shot(wid,name,kind):
 p=O/(name+'.png');subprocess.run(['import','-window',wid,str(p)],env=env,check=True,timeout=45)
 im=Image.open(p).convert('RGB');assert len(im.getcolors(im.width*im.height))>30
 records.append(dict(file=str(p.relative_to(R)),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),size=list(im.size),source=kind))
with tempfile.TemporaryDirectory(prefix='ember-cave-profile-') as td:
 for mode in ['natural','pool','fire','lower','exit','bomb','classic']:
  e=env.copy();e['XDG_DATA_HOME']=td
  if mode not in ['natural','classic']:e['EMBERFIELD_CAVE_CHECK']=mode
  log=R/f'artifacts/v33/runtime-{mode}.log'
  with log.open('w') as f:
   game=subprocess.Popen([str(B)]+(['--classic'] if mode=='classic' else []),cwd=R,env=e,stdout=f,stderr=f)
   try:
    for _ in range(300):
     if game.poll() is not None:raise RuntimeError(log.read_text())
     p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
     if p.returncode==0:wid=p.stdout.splitlines()[-1];break
     time.sleep(.1)
    else:raise RuntimeError('window timeout')
    x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(3)
    if mode=='classic':shot(wid,'classic-menu','Actual classic Linux frontend.');continue
    kind='Actual ordinary Linux client, no prepared state.' if mode=='natural' else f'Actual Linux renderer, desktop-only prepared {mode} position; NOT natural progression.'
    if mode=='natural':
     shot(wid,'menu-desktop',kind)
     x('windowsize','--sync',wid,640,360);time.sleep(1.3);shot(wid,'menu-compact',kind)
     x('windowsize','--sync',wid,1280,720);time.sleep(1.3)
     hold('Return');shot(wid,'natural-start',kind)
     x('mousemove','--window',wid,1120,35);x('mousedown',1);time.sleep(.5);x('mouseup',1);time.sleep(.6)
     shot(wid,'workbench-default',kind)
     x('mousemove','--window',wid,310,367);x('mousedown',1);time.sleep(.7);x('mouseup',1);time.sleep(.5);shot(wid,'workbench-slot-click',kind)
     for _ in range(2):hold('z',.2)
     for _ in range(4):hold('x',.2)
     shot(wid,'workbench-twin-focus',kind)
     x('windowsize','--sync',wid,640,360);time.sleep(1.2);shot(wid,'workbench-compact',kind)
     x('windowsize','--sync',wid,1280,720);time.sleep(1.0);hold('Tab')
     hold('d',.8);hold('space',.6);shot(wid,'natural-movement',kind)
     x('mousemove','--window',wid,800,410);x('mousedown',1);time.sleep(1.2);x('mouseup',1);time.sleep(.3)
     shot(wid,'natural-wand',kind)
     hold('Escape');shot(wid,'pause-desktop',kind)
     for size in [(800,450),(640,360),(1600,720)]:
      x('windowsize','--sync',wid,*size);time.sleep(1.3);shot(wid,f'pause-{size[0]}',kind)
    else:
     hold('Return');time.sleep(.4);shot(wid,f'{mode}-gameplay',kind)
     if mode=='lower':
      hold('Tab');shot(wid,'workbench-readonly',kind);hold('Tab')
     if mode=='bomb':
      hold('3');x('mousemove','--window',wid,900,500);x('mousedown',1);time.sleep(.18);x('mouseup',1);time.sleep(.6);shot(wid,'bomb-fuse',kind);time.sleep(.8);shot(wid,'bomb-after-fuse',kind)
     if mode=='fire':
      hold('2');x('mousemove','--window',wid,650,530);x('mousedown',1);time.sleep(.8);x('mouseup',1);time.sleep(.3);shot(wid,'fire-cast',kind)
   finally:
    game.terminate()
    try:game.wait(timeout=10)
    except subprocess.TimeoutExpired:game.kill();game.wait()
  text=log.read_text();assert 'panicked' not in text and 'ERROR' not in text,text
result=dict(version='0.33.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),physical_android_tested=False,frames=records,limits=['Linux llvmpipe software renderer, not Android/performance evidence','Pool/fire/lower/exit/bomb use desktop-only prepared positions, not natural progression','Natural sequence uses actual mouse/keyboard; full route separately tested in headless simulation'])
(O/'runtime-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('CAPTURED',len(records),'actual Linux frames; manual review required')
