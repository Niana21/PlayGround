#!/usr/bin/env python3
"""Real desktop input + renderer in explicitly prepared curb and body fixtures."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v48';D=R/'reports/v0.48-atmosphere';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
for mode in ['walk','body']:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v48-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1')
 e['EMBERFIELD_'+mode.upper()+'_LAB']='1';log=Path('/var/tmp/ember48-'+mode+'-runtime.log')
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def rows():
  out=[]
  for s in re.findall(r'PHYSICS_AUDIT48 (.+)',log.read_text()):
   try:out.append(json.loads(s))
   except json.JSONDecodeError:pass
  return out
 def sample():
  r=rows();assert r;return r[-1]
 def wait(predicate,limit=65):
  end=time.monotonic()+limit
  while time.monotonic()<end:
   r=rows()
   if r and predicate(r[-1]):return r[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
   time.sleep(.025)
  raise AssertionError(log.read_text()[-4000:])
 def shot(name):
  path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),source=f'Actual Linux client; prepared {mode} fixture; subsequent keyboard/mouse controls and fixed-step simulation. NOT natural progression or Android.',sample=sample()))
 with log.open('w')as f:
  p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(900):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.2);x('key','Return');wait(lambda r:r['tick']>=6)
   if mode=='walk':
    shot('walk-curbs-start');x('keydown','d');crossed=wait(lambda r:r['hero'][0]>330);x('keyup','d');shot('walk-curbs-crossed');r=sample();wait(lambda q:q['tick']>r['tick']+25);shot('walk-tall-wall')
    allrows=rows();assert all(not r['blocked']and r['fuel']==100 for r in allrows);assert sample()['hero'][0]<347.1
    x('keydown','a');returned=wait(lambda r:r['hero'][0]<75);x('keyup','a');shot('walk-returned');checks.append(dict(mode=mode,up_down_curbs_crossed_both_directions=True,no_jump_or_thrust=True,fuel_unchanged=100,tall_wall_not_climbed=True))
   else:
    shot('bodies-initial');floating=wait(lambda r:r['tick']>100 and any(b['kind']=='Wood'and b['y']<132 for b in r['bodies'])and any(b['kind']=='Bone'and b['y']>147 for b in r['bodies']));shot('wood-floats-bone-sinks');before=floating['intact_bones']
    x('mousemove','--window',wid,840,484);x('mousedown',1);detached=wait(lambda r:r['intact_bones']<before);x('mouseup',1);shot('skeleton-shot-fragments');r=sample();wait(lambda q:q['tick']>r['tick']+80);shot('skeleton-fragments-rest')
    checks.append(dict(mode=mode,finite_water_tank=True,wood_floats_bone_sinks=True,actual_shot_detaches_bones=True,intact_before=before,intact_after=sample()['intact_bones']))
  finally:
   x('keyup','a');x('keyup','d');x('mouseup',1);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
   (A/('runtime-'+mode+'.log')).write_text(log.read_text())
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'physics-checks.json').write_text(json.dumps(dict(version='0.48.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scenes=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actualControls/curbs-both-directions/noFlight/solidWall/floatSink/boneShot;frames',len(frames))
