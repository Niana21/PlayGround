#!/usr/bin/env python3
"""Real desktop controls in explicit artificial soil/six-species laboratory.
No script-driven simulation edits after preparation, no retouched frames."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v48';D=R/'reports/v0.48-atmosphere';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[]
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v48-cache',EMBERFIELD_FLORA_LAB='1',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1')
log=Path('/var/tmp/ember48-flora-runtime.log')
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'FLORA_AUDIT (.+)',log.read_text()):
  try:out.append(json.loads(s))
  except json.JSONDecodeError:pass
 return out
def sample():
 r=rows();assert r;return r[-1]
def wait(predicate,limit=40):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  r=rows()
  if r and predicate(r[-1]):return r[-1]
  if p.poll() is not None:raise RuntimeError(log.read_text()[-5000:])
  time.sleep(.025)
 raise AssertionError(log.read_text()[-4000:])
def shot(name):
 path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path)
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),source='Actual Linux client. Artificial soil/six-species lab prepared once; subsequent movement/shots via keyboard+mouse. NOT natural progression/Android.',sample=sample()))
with log.open('w') as f:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(900):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.5);x('key','Return');wait(lambda r:r['tick']>=6);shot('flora-six-species')
  x('keydown','d');wait(lambda r:r['hero'][0]>191);x('keyup','d');assert max(abs(r['plants'][1]['bend'])for r in rows())>.15;shot('flora-passage-bend')
  x('keydown','a');wait(lambda r:r['hero'][0]<153);x('keyup','a');r=sample();wait(lambda q:q['tick']>r['tick']+100 and abs(q['plants'][1]['bend'])<.1);shot('flora-spring-recovered')
  # Walk to the far side so the true tree target is not hidden by six stems.
  x('keydown','d');wait(lambda r:r['hero'][0]>310);x('keyup','d');r=sample();wait(lambda q:q['tick']>r['tick']+90)
  ox=max(192.,sample()['hero'][0])-192.;x('mousemove','--window',wid,int((275.-ox)*4),464);x('mousedown',1)
  cut=wait(lambda r:r['branches']>0 and r['plants'][5]['height']<29.);x('mouseup',1);shot('flora-tree-severed')
  settled=wait(lambda r:r['wood']>0,60);shot('flora-tree-settled')
  # Ember wand, aimed at the fern/bush height, sustains the real heat system.
  x('key','2');x('mousemove','--window',wid,max(25,int((235.-ox)*4)),468);x('mousedown',1)
  heated=wait(lambda r:any(a['heat']>180 for a in r['plants']),30);shot('flora-heated')
  x('mouseup',1);r=sample();wait(lambda q:q['tick']>r['tick']+160,50);shot('flora-after-fire')
 finally:
  x('keyup','a');x('keyup','d');x('mouseup',1);p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
(A/'runtime-flora.log').write_text(log.read_text())
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'flora-checks.json').write_text(json.dumps(dict(version='0.48.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scene=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actualControls/sixspecies/bend/recovery/projectilecut/settling/heat; frames',len(frames))
