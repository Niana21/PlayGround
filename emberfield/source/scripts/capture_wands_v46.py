#!/usr/bin/env python3
"""Actual client, prepared decks; UI clicks, production mixed shot objects, no retouch."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v46';D=R/'reports/v0.46-depths';B=Path('/var/tmp/ember-v33-target/debug/emberfield')
frames=[];layouts=[];checks=[]
for mode in ['mixed','wrap']:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_WAND_LAB=mode)
 log=A/f'runtime-wands-{mode}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def layout():return json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def states():return [json.loads(row)for row in re.findall('WAND_AUDIT (.+)',log.read_text())]
 def click(action):
  n=[n for n in layout()['nodes']if n['action']==action][-1];assert n['inside'];x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.1);x('mousedown',1);time.sleep(.22);x('mouseup',1);time.sleep(.7)
 def resize(w,h):x('windowsize','--sync',wid,w,h);time.sleep(1.2)
 def shot(name):
  time.sleep(.3);data=layout();assert data['nodes'];assert all(n['inside']and n['h']>=43.9 for n in data['nodes']),data
  path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),source=f'Actual Linux client with prepared {mode} wand deck/cleared strip, real UI clicks and production interpreter; NOT natural acquisition/Android.'))
  layouts.append(dict(frame=name,**data))
 with log.open('w')as f:
  p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(200):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);resize(1536,864);time.sleep(1);click('Start');time.sleep(1);click('Workshop');shot('wand-'+mode+'-editor')
   initial=states()[-1];assert initial['slots']==([0,1,2]if mode=='mixed'else[1,2,0]);assert initial['wrapped']==(mode=='wrap');assert initial['next_cost']==15
   resize(768,432);shot('wand-'+mode+'-compact');resize(1536,864)
   click('Resume');x('mousemove','--window',wid,1000,460);x('mousedown',1);time.sleep(.20);x('mouseup',1);time.sleep(.18);click('Workshop');shot('wand-'+mode+'-after-cast')
   groups=[s for s in states()if 0 in s['kinds']and 1 in s['kinds']];assert groups,log.read_text()[-5000:]
   assert all(9 in s['damage']and 7 in s['damage']for s in groups)
   checks.append(dict(mode=mode,initial_plan=initial,actual_mixed_shot_sample=groups[0],real_mouse_cast=True,prepared_deck=True))
   if mode=='mixed':
    click('Edit(0)');assert states()[-1]['deck'][0]=='ФОКУС'
    click('Edit(0)');assert states()[-1]['deck'][0]=='НАТИСК';shot('wand-power-editor')
    click('Wand(1)');shot('wand-rhythm-editor');resize(768,432);shot('wand-rhythm-compact');resize(1536,864)
    for _ in range(3):click('Edit(2)')
    invalid=states()[-1];assert invalid['deck']==['РИТМ','НАТИСК','ЗАЛП-2']and invalid['next_cost']==0
    shot('wand-no-projectile');resize(768,432);shot('wand-no-projectile-compact');resize(1536,864)
  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'WAND_LAB_PREPARED'in log.read_text()and'panicked'not in log.read_text()and'ERROR'not in log.read_text()
result=dict(version='0.46.0',frames=frames,layout_checks=layouts,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),actual_mixed_projectile_objects_verified=True,real_ui_rune_edits_verified=True,compact_editor_bounds_verified=True,wrap_preview_and_cast_verified=True,prepared_decks_and_empty_strip=True,physical_android_tested=False,minimum_120fps_verified=False)
(D/'wand-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS actualwandUI/mixedobjects/wrap/edits/compact',len(frames),'frames')
