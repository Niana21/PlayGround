#!/usr/bin/env python3
"""Real natural-start client screenshots, real inputs, no interpolated poses."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';D=R/'reports/v0.57-visuals';B=Path('/var/tmp/ember-v33-target/debug/emberfield');T=Path('/home/user/.cache/ember57-motion');T.mkdir(parents=True,exist_ok=True)
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v57-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_SURFACE_AUDIT54='1')
log=A/'runtime-motion.log'
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'SURFACE_AUDIT54 (.+)',log.read_text()):
  try:out.append(json.loads(s))
  except json.JSONDecodeError:pass
 return out
seq=[]
with log.open('w')as f:
 x('keyup','a','d','w','s','space','Up','Left','Right')
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(900):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.5)
  layout=json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);n=next(n for n in layout['nodes']if n['action']=='Start');x('mousemove','--window',wid,n['x'],n['y']);x('click',1);time.sleep(.5)
  for mode,key in [('idle',None),('walk','d'),('flight','space')]:
   if key:x('keydown',key)
   stamps=[];ims=[];samples=[];raw=[]
   for i in range(12):
    path=T/f'{mode}-{i:02}.png';subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);stamps.append(time.monotonic());samples.append(rows()[-1]);im=Image.open(path).convert('RGB');assert im.size==(1536,864)
    # Half-size integer scaling, no compositing, interpolation or invented frame.
    ims.append(im.resize((768,432),Image.Resampling.NEAREST));raw.append(hashlib.sha256(path.read_bytes()).hexdigest());time.sleep(.09 if mode!='idle'else .13)
   if key:x('keyup',key)
   durations=[max(20,round((b-a)*1000/10)*10)for a,b in zip(stamps,stamps[1:])];durations.append(durations[-1]);out=D/f'client-{mode}.gif'
   ims[0].save(out,save_all=True,append_images=ims[1:],duration=durations,loop=0,optimize=False,disposal=2)
   seq.append(dict(file=str(out.relative_to(R)),sha256=hashlib.sha256(out.read_bytes()).hexdigest(),source='Real Linux seed41 natural spawn, keyboard only;12 screen captures, integer half-size GIF; no inserted/interpolated frames; screenshot cadence is NOT client FPS',frames=12,capture_duration_ms=sum(durations),ticks=[s['tick']for s in samples],hero=[s['hero']for s in samples],grounded=[s['grounded']for s in samples],raw_frame_sha256=raw))
  assert seq[1]['hero'][-1][0]>seq[1]['hero'][0][0]+15
  assert any(not g for g in seq[2]['grounded'])
 finally:
  subprocess.run(['xdotool','keyup','d','space'],env=e,capture_output=True,timeout=10);p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'motion-checks.json').write_text(json.dumps(dict(version='0.57.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),animations=seq,physical_android_tested=False,minimum_120fps_verified=False),indent=2)+'\n')
print('PASS3 realclientGIFs/36captures/naturalstart/idle/walk/flight;notFPSproof')
