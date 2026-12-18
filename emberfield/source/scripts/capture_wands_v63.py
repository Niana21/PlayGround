#!/usr/bin/env python3
"""Actual client with explicit prepared mana/decks; real keyboard/mouse actions."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v63';D=R/'reports/v0.63-motion';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
expected={'mixed':(2,15.),'wrap':(2,15.),'skip':(1,3.),'partial':(1,7.),'paid-empty':(0,7.),'no-wrap':(0,0.)}
for mode,(count,cost)in expected.items():
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_WAND_LAB=mode)
 log=A/f'runtime-wands-{mode}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def states():return [json.loads(s)for s in re.findall(r'WAND_AUDIT (.+)',log.read_text())]
 def ui():return json.loads(re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def wait(pred):
  end=time.monotonic()+40
  while time.monotonic()<end:
   rows=states()
   if rows and pred(rows[-1]):return rows[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-3000:])
   time.sleep(.02)
  raise AssertionError(log.read_text()[-4000:])
 def shot(name):
  time.sleep(.35);u=ui();assert u['nodes']and all(n['inside']and n['h']>=43.9 for n in u['nodes']),u
  path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),mode=mode,state=states()[-1],source='Actual Linux client0.63. Prepared clear strip/deck/mana; lowmana fixtures have regen0. Normal projectile code; real Tab/mouse after start. Not natural acquisition/Android/FPS.'))
 with log.open('w')as f:
  x('keyup','a','d','space','Tab','Return');x('mouseup',1);p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(250):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.2);x('key','Return');wait(lambda s:s['tick']>4);x('key','Tab');time.sleep(.5)
   initial=states()[-1];assert initial['plan_count']==count and initial['next_cost']==cost,(mode,initial)
   if mode=='no-wrap':assert not initial['wrapped']and initial['slots']==[2]
   if mode=='skip':assert initial['skipped']==[True,False]
   shot('wand-'+mode+'-editor');x('windowsize','--sync',wid,768,432);time.sleep(.8);shot('wand-'+mode+'-compact');x('windowsize','--sync',wid,1536,864);time.sleep(.5)
   x('key','Tab');time.sleep(.4);x('mousemove','--window',wid,1000,460);x('mousedown',1)
   fired=wait(lambda s:len(s['kinds'])>0 if count else s['recharge_wait']>0 or s['cast_wait']>0)
   x('mouseup',1);x('key','Tab');time.sleep(.4);shot('wand-'+mode+'-after-cast')
   if mode in ['mixed','wrap']:assert 0 in fired['kinds']and 1 in fired['kinds']
   if mode in ['skip','partial']:assert fired['kinds']==[0]and fired['damage']==[9.]and fired['mana']==0.,fired
   if mode=='paid-empty':assert not fired['kinds']and fired['mana']==0.
   if mode=='no-wrap':assert not fired['kinds']and fired['mana']==3.
   checks.append(dict(mode=mode,initial_plan=initial,actual_after_real_fire=fired,real_inputs=True,prepared=True))
  finally:
   x('mouseup',1);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'WAND_LAB_PREPARED'in log.read_text()and'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'wand-checks.json').write_text(json.dumps(dict(version='0.63.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),frames=frames,checks=checks,prepared_mana_decks_not_natural=True,actual_production_projectiles_verified=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n');print('PASS62sixwandcases/editor/compact/actualfire',len(frames),'frames')
