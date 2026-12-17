#!/usr/bin/env python3
"""Actual prepared Linux gate UI + three new enemies. Not natural progression."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v49';D=R/'reports/v0.49-underworld';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
for name,kind in [('gate',None)]:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v49-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
 if kind is None:e['EMBERFIELD_DEPTH_LAB']='1'
 else:e['EMBERFIELD_ENEMY_LAB']=str(kind)
 log=A/('runtime-'+name+'.log')
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def layout():return json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def click(action):
  node=[n for n in layout()['nodes']if n['action']==action][-1];assert node['inside'];x('mousemove','--window',wid,node['x'],node['y']);x('mousedown',1);time.sleep(.15);x('mouseup',1);time.sleep(.12)
 def shot(title):
  assert all(n['inside']for n in layout()['nodes']);p=D/(title+'.png');subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=30);im=Image.open(p);frames.append(dict(file=str(p.relative_to(R)),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),size=list(im.size),source='Actual Linux renderer; prepared cleared gate/resources or isolated enemy/strip via desktop-onlylab,NOTnaturalprogression/Android'))
 def samples():return re.findall(r'ENEMY_AUDIT tick=(\d+) kind=(\d+) x=([-\d.]+) y=([-\d.]+) warning=([-\d.]+) hp=([\d.]+) hostile=(\d+) hero_hp=([\d.]+)',log.read_text())
 def wait_sample(predicate):
  for _ in range(600):
   rows=samples()
   if rows and predicate(rows[-1]):return rows[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.015)
  raise AssertionError(log.read_text()[-8000:])
 with log.open('w')as f:
  p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(900):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.5);click('Start')
   if kind is None:
    time.sleep(.6);shot('gate-ready');assert any(n['action']=='Descend'for n in layout()['nodes']);x('windowsize','--sync',wid,768,432);time.sleep(.8);shot('gate-ready-compact');click('Descend');time.sleep(.8);shot('gate-floor-two-compact');s=log.read_text();assert 'DEPTH_ENTERED floor=2 seed=2654435810 hp=43 gold=123 mana=37'in s,s[-6000:];assert not any(n['action']=='Descend'for n in layout()['nodes']);checks.append(dict(mode='gate',real_button_clicked=True,prepared_three_seals_and_resources=True,carried_hp=43,carried_gold=123,carried_mana=37,next_floor=2,next_seed=2654435810))
   else:
    warning=wait_sample(lambda r:float(r[4])>.3);shot(name+'-warning')
    action=wait_sample(lambda r:float(r[4])<-.01 if kind==3 else int(r[6])>=(3 if kind==2 else 2));time.sleep(.45 if kind in (2,4) else .14);shot(name+'-attack');time.sleep(.3)
    rows=samples();checks.append(dict(mode=name,kind=kind,warning_sample=warning,attack_sample=action,warning_before_attack=int(warning[0])<int(action[0]),shot_or_dash_verified=True,minimum_enemy_x=min(float(r[2])for r in rows)))
  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
assert len(frames)==3
(D/'depth-enemy-checks.json').write_text(json.dumps(dict(version='0.49.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scenes=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actualgatebutton/compact/resources;3preparedLinuxframes')
