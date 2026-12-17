#!/usr/bin/env python3
"""Actual desktop client, prepared finite fixture; only real keys/mouse after start."""
from pathlib import Path
from PIL import Image
import subprocess,os,json,re,time,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v63';D=R/'reports/v0.63-motion';B=Path('/var/tmp/ember-v33-target/debug/emberfield')
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v63-cache',EMBERFIELD_FLASK_LAB59='water',EMBERFIELD_FLASK_AUDIT59='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1')
log=A/'runtime-flask-water.log';frames=[];checks=[]
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'FLASK_AUDIT59 (.+)',log.read_text()):
  try:out.append(json.loads(s))
  except json.JSONDecodeError:pass
 return out
def latest():return rows()[-1]
def wait(predicate,limit=65):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  r=rows()
  if r and predicate(r[-1]):return r[-1]
  if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
  time.sleep(.02)
 raise AssertionError(log.read_text()[-4000:])
def ticks(n):
 t=latest()['tick'];return wait(lambda r:r['tick']>=t+n)
def shot(name):
 time.sleep(.4) # Presentation settling, not a performance measurement.
 path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),sample=latest(),source='Actual Linux client, prepared finite reservoir/timber fixture; real mouse and keyboard thereafter, no mid-run hero/material/inventory edits. NOT natural play or Android.'))
def ui():return json.loads(re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
def click_action(action):
 time.sleep(.25);n=next(n for n in ui()['nodes']if n['action']==action);x('mousemove','--window',wid,n['x'],n['y']);x('click',1)
with log.open('w')as f:
 x('keyup','a','d','space','w','s');x('mouseup',1)
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(900):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.3);click_action('Start');wait(lambda r:r['tick']>=4)
  x('key','g');x('mousemove','--window',wid,1100,472);ticks(2);shot('vessel-empty-selected')
  x('mousedown',1);wait(lambda r:r['flask_amount']>=80);shot('vessel-water-filling')
  wait(lambda r:r['flask_amount']==192);x('mouseup',1);ticks(2);shot('vessel-water-full')
  assert latest()['shots']==0
  # Pause while holding use, then release before resuming: no queued transfer.
  x('key','Escape');time.sleep(.35);before=latest();x('mousedown',1);time.sleep(.65);assert latest()['tick']==before['tick'];x('mouseup',1);x('key','Escape');ticks(4);assert latest()['flask_amount']==192
  checks.append({'pause_stops_simulation':True,'release_before_resume_no_queued_use':True})
  # Travel out of reservoir over its existing retaining wall, no teleport.
  x('keydown','d','space');r=wait(lambda r:r['hero'][0]>500);x('keyup','d','space');wait(lambda r:r['grounded']);ticks(8);shot('vessel-carried-over-wall')
  # Pour toward empty space ahead/down. Real mouse and finite decrement.
  x('key','f');x('mousemove','--window',wid,1020,620);ticks(2);x('mousedown',1)
  wait(lambda r:r['flask_amount']<=160);shot('vessel-water-pouring')
  wait(lambda r:r['flask_amount']==0);x('mouseup',1);ticks(5);shot('vessel-water-emptied')
  before=latest();x('mousedown',1);ticks(8);x('mouseup',1);assert latest()['flask_amount']==0;assert latest()['water']+latest()['steam']==1160
  checks.append({'finite_water_total':1160,'empty_use_generates_nothing':True,'no_wand_shots_during_use':all(r['shots']==0 for r in rows())})
  # Compact dock action via mouse, then ordinary wand selection. Screen-space
  # button hit test is real; this is NOT a physical Android touch test.
  x('windowsize','--sync',wid,768,432);time.sleep(.6);click_action('Flask(Fill)');ticks(2);assert latest()['mode']=='Fill';shot('vessel-compact-fill-dock')
  assert all(n['inside']and n['w']>=44 and n['h']>=44 for n in ui()['nodes']),ui()
  click_action('Wand(1)');ticks(2);assert latest()['mode']=='None';shot('vessel-compact-back-to-wand')
  x('windowsize','--sync',wid,1536,864);time.sleep(.4)
 finally:
  x('keyup','a','d','space');x('mouseup',1);p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
r=rows();assert len(r)>50
assert all(q['water']+q['steam']+q['flask_amount']==1160 for q in r)
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'flask-water-checks.json').write_text(json.dumps(dict(version='0.63.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scene=True,real_inputs_after_start=True,water_equivalent_each_runtime_tick=1160,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actualclient water fill/carry/pour/empty/pause/compact buttons;frames',len(frames))
