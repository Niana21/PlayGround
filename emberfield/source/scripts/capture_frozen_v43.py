#!/usr/bin/env python3
"""Actual client freeze/reuse/resume check; screenshots not physical Android."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.43-tempo';A=R/'artifacts/v43';B=Path('/var/tmp/ember-v33-target/debug/emberfield');log=A/'runtime-frozen.log'
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1')
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
def key(k):x('keydown',k);time.sleep(.25);x('keyup',k)
frames=[]
def shot(name):
 path=O/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path).convert('RGB');assert im.size==(1536,864)
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual ordinary Linux client seed41; keyboard pause/wait/resume/move. Debug skip counter confirms CPU raster/image reuse, not GPU/power or Android proof.'));return im
with log.open('w')as f:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(200):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2);key('Return');time.sleep(3);key('Escape');time.sleep(2);first=shot('frozen-first');time.sleep(7);second=shot('frozen-reused');assert first.tobytes()==second.tobytes(),'frozen world/UI changed while paused'
  key('Escape');x('keydown','d');time.sleep(.65);x('keyup','d');time.sleep(2);third=shot('frozen-resumed');assert first.tobytes()!=third.tobytes(),'resume did not update image'
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
s=log.read_text();assert 'panicked'not in s and 'ERROR'not in s;counts=list(map(int,re.findall(r'RASTER_FROZEN_REUSE skips=(\d+)',s)));assert counts and max(counts)>=120,counts
result=dict(version='0.43.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),frozen_screens_equal=True,resumed_screen_changed=True,logged_skipped_rasters_at_least=max(counts),physical_android_tested=False,minimum_120fps_verified=False,limits='Desktop debug counter; verifies no redundant CPU raster/image mutable access on stable pause, not entire UI/GPU idle or measured battery saving.')
(O/'frozen-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS3actualLinuxframes/identicalpause/resumechanged/skippedrasters>=',max(counts))
