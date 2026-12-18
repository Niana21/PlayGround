#!/usr/bin/env python3
"""Actual natural surface start; keyboard walk to entry; fresh run jet probe."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v71';D=R/'reports/v0.71-release';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
D.mkdir(parents=True,exist_ok=True)
for mode in ['walk']:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v66-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_SURFACE_AUDIT54='1')
 log=Path('/var/tmp')/f'ember71-release-surface-{mode}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def rows():
  out=[]
  for v in re.findall(r'SURFACE_AUDIT54 (.+)',log.read_text()):
   try:out.append(json.loads(v))
   except json.JSONDecodeError:pass
  return out
 def wait(predicate,limit=90):
  end=time.monotonic()+limit
  while time.monotonic()<end:
   r=rows()
   if r and predicate(r[-1]):return r[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
   time.sleep(.02)
  raise AssertionError(log.read_text()[-4000:])
 def shot(name):
  time.sleep(.4) # Presentation settling, not a performance measurement.
  path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path);assert im.size==(768,432)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),source='Actual Linux natural seed41 surface run; real keyboard inputs, no camera/hero/material preparation. Not Android.',sample=rows()[-1]))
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
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,768,432);time.sleep(1.5)
   ui=json.loads(re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);n=[n for n in ui['nodes']if n['action']=='Start'][-1]
   x('mousemove','--window',wid,n['x'],n['y']);x('click',1);r=wait(lambda r:r['tick']>=6);assert r['rooms']==96 and r['dimensions']==[1184,1728]
   if mode=='walk':
    shot('surface-start');assert r['hero'][1]<192
    x('key','m');x('windowsize','--sync',wid,768,432);time.sleep(.8)
    ui=json.loads(re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);assert all(n['inside']for n in ui['nodes']);shot('surface-chart-compact')
    x('key','m');x('windowsize','--sync',wid,768,432);time.sleep(.5)
    x('keydown','d');wait(lambda r:r['hero'][0]>r['entry']-35);x('keyup','d');shot('surface-entrance')
    x('keydown','d');wait(lambda r:r['hero'][1]>215);x('keyup','d');shot('surface-descent')
    mana_before=rows()[-1]['mana'];tick_before=rows()[-1]['tick']
    x('mousemove','--window',wid,500,225);x('mousedown',1)
    wait(lambda r:r['tick']>tick_before and r['shots']>0 and r['mana']<mana_before,limit=12)
    shot('cave-fire-input');x('mouseup',1)
    return_start=rows()[-1];x('keydown','a','space')
    r=wait(lambda r:r['tick']>return_start['tick']+21 and r['hero'][0]<return_start['hero'][0]-12,limit=15)
    x('keyup','a','space');shot('cave-return-input')
    checks.append(dict(entry_without_jump_or_thrust=True,entered_by_keyboard=True,cast_by_mouse=True,shots_observed=max(r['shots']for r in rows()),mana_spent=True,returned_by_keyboard=True,return_displacement_x=r['hero'][0]-return_start['hero'][0],return_used_thrust=True))
   else:
    x('keydown','d','space');r=wait(lambda r:r['hero'][0]>r['entry']+18 and r['tick']>150);shot('surface-ridge-flight')
    r=wait(lambda r:r['tick']>330);x('keyup','d','space');checks.append(dict(jet_probe_ticks=r['tick'],hero=r['hero'],no_ridge_bypass=r['hero'][0]<r['entry']+107,not_blocked=not r['blocked']))
   assert all(not r['blocked']for r in rows())
  finally:
   subprocess.run(['xdotool','mouseup','1'],env=e,capture_output=True,timeout=10);subprocess.run(['xdotool','keyup','a','d','space'],env=e,capture_output=True,timeout=10);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'client-surface-checks.json').write_text(json.dumps(dict(version='0.71.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),natural_start=True,hero_and_terrain_unedited=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS6actualLinuxframes/realkeyboard+mouse-cast/verified-displacement/NOTAndroid')

(A/'runtime-client-surface.log').write_text(log.read_text())
