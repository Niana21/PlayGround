#!/usr/bin/env python3
"""Real renderer and material ticks, explicitly prepared finite sediment fixture."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v50';D=R/'reports/v0.50-sediments';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[]
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v50-cache',EMBERFIELD_SEDIMENT_LAB='1',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1')
log=A/'runtime-sediment.log'
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'SEDIMENT_AUDIT50 (.+)',log.read_text()):
  try:out.append(json.loads(s))
  except json.JSONDecodeError:pass
 return out
def wait(predicate,limit=60):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  r=rows()
  if r and predicate(r[-1]):return r[-1]
  if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
  time.sleep(.015)
 raise AssertionError(log.read_text()[-4000:])
def shot(name):
 r=rows()[-1];path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),source='Actual Linux renderer; prepared finite sediment/water/soil/rock fixture, then real material ticks. NOT natural world progression or Android.',sample=r))
with log.open('w')as f:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(900):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.2);x('mousemove','--window',wid,768,432);x('key','Return')
  wait(lambda r:r['tick']>=9);time.sleep(.09);shot('sediment-first-fall')
  wait(lambda r:r['membrane_soil']==0 and r['tick']>=36);shot('sediment-weak-cap-released')
  wait(lambda r:r['tick']>=180 and r['left_underwater_sand']>0);shot('sediment-sinking-and-support')
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
r=rows();assert len(r)>10
assert all(q['sand']+q['soil']==3949 and q['water']==1540 for q in r),r[:2]
assert all(q['supported_upper_sand']==1943 for q in r)
assert r[-1]['membrane_soil']==0
assert r[-1]['left_underwater_sand']>0 and r[-1]['left_upper_sand']<r[0]['left_upper_sand']
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'sediment-checks.json').write_text(json.dumps(dict(version='0.50.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scene=True,all_fixture_regions_inside_active_window=True,solid_plus_loose_mass_constant=3949,water_mass_constant=1540,genuine_supported_sand_unchanged=1943,weak_loaded_membrane_released=True,initial_membrane_soil_from_fixture_definition=100,initial_intact_membrane_observed_in_runtime_trace=any(q['membrane_soil']==100 for q in r),sand_sinks_in_water=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actual material ticks/weak-cap-release/genuine-rock-support/conserved-sand-soil-water/underwater-settlement;frames',len(frames))
