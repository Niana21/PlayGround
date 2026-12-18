#!/usr/bin/env python3
"""Actual Linux client, old prepared wand lab, real keyboard/mouse edits.
No Android/touch/GPU/FPS claim. 44px buttons checked at small landscape sizes.
"""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.72-release';D.mkdir(parents=True,exist_ok=True);A=R/'artifacts/v72';B=Path('/var/tmp/ember-v33-target/debug/emberfield')
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v66-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_WAND_LAB='normal')
log=A/'runtime-workshop72.log';frames=[];checks=[]
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def entries(tag):
 out=[]
 for v in re.findall(tag+r' (.+)',log.read_text()):
  try:out.append(json.loads(v))
  except json.JSONDecodeError:pass
 return out
def wait(tag,fn,limit=60):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  rows=entries(tag)
  if rows and fn(rows[-1]):return rows[-1]
  if p.poll()is not None:raise RuntimeError(log.read_text()[-4000:])
  time.sleep(.05)
 raise AssertionError((tag,log.read_text()[-4000:]))
def button(action):
 ui=wait('UI_LAYOUT_AUDIT',lambda u:any(n['action']==action and n['h']>0 for n in u['nodes']))
 n=next(n for n in ui['nodes']if n['action']==action and n['h']>0)
 x('mousemove','--window',wid,n['x'],n['y']);x('click',1);time.sleep(.2)
def capture(name,size):
 x('windowsize','--sync',wid,*size);time.sleep(1.)
 ui=wait('UI_LAYOUT_AUDIT',lambda u:(u['width'],u['height'])==size)
 visible=[n for n in ui['nodes']if n['h']>0 and (n['action'].startswith(('Wand(','Edit(','SwapRunes('))or n['action']in ['Resume','Trade'])]
 assert visible and all(n['inside']for n in visible),(name,visible)
 assert all(n['h']>=44 and n['w']>=44 for n in visible),(name,visible)
 for i,a in enumerate(visible):
  for b in visible[i+1:]:
   dx=min(a['x']+a['w']/2,b['x']+b['w']/2)-max(a['x']-a['w']/2,b['x']-b['w']/2)
   dy=min(a['y']+a['h']/2,b['y']+b['h']/2)-max(a['y']-a['h']/2,b['y']-b['h']/2)
   assert dx<=1 or dy<=1,(name,'overlap',a,b)
 path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);assert Image.open(path).size==size
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(size),source='Actual Linux prepared wand laboratory, keyboard/mouse edits; not natural progression or physical Android',audit=entries('WAND_AUDIT')[-1]))
 checks.append(dict(frame=name,all_modal_buttons_inside=True,targets_at_least44px=True,no_button_overlap=True,visible_buttons=len(visible)))
with log.open('w')as out:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=out,stderr=out)
 try:
  end=time.monotonic()+90
  while time.monotonic()<end:
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,768,432);wait('UI_LAYOUT_AUDIT',lambda u:u['width']==768 and u['height']==432);time.sleep(.3);button('Start');wait('WAND_AUDIT',lambda r:r['tick']>0);x('key','Tab');wait('UI_LAYOUT_AUDIT',lambda u:any(n['action']=='Edit(0)' and n['h']>0 for n in u['nodes']));time.sleep(.3)
  capture('workshop72-initial-desktop',(1280,720))
  # Legacy lab starts [Twin,Spark,Ember]. Reach new recipe through real hotkeys.
  for key,count in [('z',8),('x',14),('c',15)]:
   for _ in range(count):x('key',key);time.sleep(.11)
  expected=['НАВЕДЕНИЕ','ПРОБОЙ РЯДА','ИСКРА']
  state=wait('WAND_AUDIT',lambda r:r['deck']==expected)
  assert state['plan_count']==1 and state['next_cost']==35
  capture('workshop72-new-recipe-desktop',(1280,720))
  capture('workshop72-new-recipe-compact',(768,432))
  capture('workshop72-new-recipe-small',(640,360))
  mana=state['mana'];button('SwapRunes(0, 2)')
  changed=wait('WAND_AUDIT',lambda r:r['deck']==list(reversed(expected)))
  assert changed['mana']==mana
  capture('workshop72-reordered-small',(640,360))
  checks.append(dict(real_hotkey_recipe_selected=True,real_swap_button_used=True,swap_preserved_mana=True,old_deck=expected,new_deck=changed['deck']))
 finally:
  subprocess.run(['xdotool','keyup','a','d','space','z','x','c'],env=e,capture_output=True,timeout=10);p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
report=dict(version='0.72.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared=True,physical_android_tested=False)
(D/'workshop72-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS_WORKSHOP72',len(frames),'actual-client frames,16-card selection/swap,44px/inside/nonoverlap')
