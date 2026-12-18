#!/usr/bin/env python3
"""Actual client cover fixture, only real mouse/keyboard after preparation."""
from pathlib import Path
import os, subprocess, time, re, json, hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1]; A=R/'artifacts/v66'; D=R/'reports/v0.66-cover'; D.mkdir(exist_ok=True)
B=Path('/var/tmp/ember-v33-target/debug/emberfield'); log=A/'runtime-cover.log'; frames=[]
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'): e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v66-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_COVER_LAB66='1')
def x(*args): return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'COVER66_AUDIT (.+)',log.read_text()):
  try: out.append(json.loads(s))
  except json.JSONDecodeError: pass
 return out
def wait(predicate,limit=70):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  rr=rows()
  if rr and predicate(rr[-1]): return rr[-1]
  if p.poll() is not None: raise RuntimeError(log.read_text()[-3000:])
  time.sleep(.01)
 raise AssertionError(log.read_text()[-5000:])
def shot(name):
 time.sleep(.65)
 path=D/(name+'.png'); subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=20)
 im=Image.open(path).convert('RGB'); assert len(im.getcolors(1000000))>100
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),sample=rows()[-1],source='Actual Linux client, prepared finite cover arena, normal Spark/enemy stats, only mouse/keyboard after start; paused presentation settling; NOT natural world, physical Android or FPS.'))
with log.open('w') as output:
 x('keyup','a','d','space','Return','Escape'); x('mouseup',1)
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=output,stderr=output)
 try:
  for _ in range(400):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0: wid=q.stdout.splitlines()[-1];break
   if p.poll() is not None: raise RuntimeError(log.read_text()[-3000:])
   time.sleep(.1)
  else: raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.5);x('key','Return')
  before=wait(lambda r:r['tick']>=6)
  assert before['foes'] and not before['foes'][0]['visible'] and not before['cache_visible']
  assert before['foes'][0]['memory']==0 and before['hostile_shots']==0
  x('key','Escape');shot('cover-before-no-wall-rewards');x('key','Escape')
  r=rows()[-1];cx,cy=r['camera'];target=(480.5,511.5)
  x('mousemove','--window',wid,round((target[0]-round(cx)+192)*4),round((target[1]-round(cy)+108)*4));x('mousedown',1)
  opened=wait(lambda r:r['foes'] and r['foes'][0]['visible'] and r['foes'][0]['warning']>0)
  x('mouseup',1)
  assert opened['soil']<before['soil'] and opened['foes'][0]['memory']>0
  assert opened['foes'][0]['warning']>.3 and opened['hostile_shots']==0,opened
  assert opened['gold']==before['gold'] and not opened['cache_taken']
  fired=wait(lambda r:r['hostile_shots']>0)
  x('key','Escape');shot('cover-after-opening-and-combat')
  assert fired['tick']>opened['tick']+5
 finally:
  x('mouseup',1);x('keyup','a','d','space');p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked' not in log.read_text() and 'ERROR' not in log.read_text()
report=dict(status='PASS',version='0.66.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),physical_android_tested=False,minimum_120fps_verified=False,prepared_fixture=True,real_keyboard_mouse=True,terrain_opened_by_actual_spark=True,hidden_rewards_and_enemies_before_cover_opened=True,full_telegraph_before_actual_hostile_projectile=True,no_free_cache=True,before=before,opened=opened,fired=fired,frames=frames)
(D/'cover-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('COVER66_CLIENT_PASS')
