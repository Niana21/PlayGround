#!/usr/bin/env python3
"""Real Linux client controls + screenshots; not Android/touch/FPS proof.
Checks reachable modal buttons at small landscape sizes and actual new page navigation.
"""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v73';D=R/'reports/v0.73-release';D.mkdir(parents=True,exist_ok=True)
B=Path('/var/tmp/ember-v33-target/debug/emberfield');e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v66-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
frames=[];checks=[]
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for v in re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text()):
  try:out.append(json.loads(v))
  except json.JSONDecodeError:pass
 return out
def wait(pred,limit=80):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  rr=rows()
  if rr and pred(rr[-1]):return rr[-1]
  if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
  time.sleep(.1)
 raise AssertionError(log.read_text()[-5000:])
def node(action):return max((n for n in rows()[-1]['nodes'] if n['action']==action and n['h']>0),key=lambda n:n['w'],default=None)
def button(action):
 wait(lambda u:any(n['action']==action and n['h']>0 for n in u['nodes']))
 n=node(action);assert n['inside'],(action,n)
 x('mousemove','--window',wid,n['x'],n['y']);x('click',1);time.sleep(.6)
def capture(name,size,actions,prepared=False):
 x('windowsize','--sync',wid,*size);time.sleep(1.)
 ui=wait(lambda u:(u['width'],u['height'])==size)
 ns=[max((n for n in ui['nodes']if n['action']==action and n['h']>0),key=lambda n:n['w'])for action in actions]
 assert len(ns)==len(actions),(name,actions,ns)
 assert all(n['inside']and n['h']>=44 and n['w']>=44 for n in ns),(name,ns)
 for i,a in enumerate(ns):
  for b in ns[i+1:]:
   dx=min(a['x']+a['w']/2,b['x']+b['w']/2)-max(a['x']-a['w']/2,b['x']-b['w']/2)
   dy=min(a['y']+a['h']/2,b['y']+b['h']/2)-max(a['y']-a['h']/2,b['y']-b['h']/2)
   assert dx<=1 or dy<=1,(name,'overlap',a,b)
 path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);assert Image.open(path).size==size
 frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(size),prepared=prepared,source='Actual Linux client / keyboard and mouse / software Vulkan. Not physical Android.'))
 checks.append(dict(frame=name,modal_buttons_inside=True,modal_targets_min44=True,no_checked_button_overlap=True,checked_actions=actions))
def start(name,extra=None):
 global log,p,wid
 log=A/('runtime-'+name+'.log');env=e.copy();env.update(extra or {})
 f=log.open('w');p=subprocess.Popen([str(B)],cwd=R,env=env,stdout=f,stderr=f);f.close()
 end=time.monotonic()+100
 while time.monotonic()<end:
  q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
  if q.returncode==0:wid=q.stdout.splitlines()[-1];break
  if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
  time.sleep(.1)
 else:raise RuntimeError('window timeout')
 x('windowfocus','--sync',wid);x('windowsize','--sync',wid,768,432);wait(lambda u:u['width']==768);time.sleep(.5)
def stop():
 x('keyup','a','d','space','w');p.terminate()
 try:p.wait(timeout=10)
 except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text(),log.read_text()[-5000:]
start('natural')
try:
 capture('01-title-desktop',(1280,720),['Start','Book(Seeds)','Book(Guide)','Book(Journal)'])
 capture('02-title-small',(640,360),['Start','Book(Seeds)','Book(Guide)','Book(Journal)'])
 button('Book(Guide)');capture('03-guide-small',(640,360),['CloseBook'])
 button('CloseBook');button('Book(Seeds)');capture('04-seeds-small',(640,360),['Seed(0)','Seed(4294967295)','NewSelected','CloseBook'])
 button('Seed(41)');button('CloseBook');button('Start');time.sleep(.5)
 capture('05-natural-entry',(768,432),['Book(Vessel)','Book(Journal)'])
 x('key','j');time.sleep(.5);capture('06-journal-small',(640,360),['NextNote','Chapter(-1)','Chapter(1)','CloseBook'])
 button('NextNote');capture('07-contact-locked-note',(768,432),['NextNote','CloseBook'])
 button('CloseBook');x('key','b');time.sleep(.5);capture('08-vessel-small',(640,360),['Outlet','Douse','CloseBook'])
 button('Outlet');capture('09-selected-water',(768,432),['Outlet','Douse','CloseBook'])
 button('Douse');x('key','Escape');time.sleep(.5);capture('10-pause-small',(640,360),['Resume','Book(Seeds)','Book(Retry)','Home'])
 button('Book(Retry)');capture('11-retry-confirmation',(640,360),['Retry','CloseBook']);button('CloseBook')
 button('Home');capture('12-return-menu-keeps-run',(768,432),['Start','Book(Journal)'])
 button('Start');x('keydown','d');time.sleep(1.5);x('keyup','d');x('keydown','space');time.sleep(.25);capture('13-flight-action',(768,432),['Book(Vessel)']);x('keyup','space')
finally:stop()
start('workshop',{'EMBERFIELD_WAND_LAB':'normal'})
try:
 button('Start');x('key','Tab');time.sleep(.4)
 capture('14-forecast-workshop',(1280,720),['Edit(0)','Edit(1)','Edit(2)','Resume'],True)
 capture('15-forecast-workshop-small',(640,360),['Edit(0)','Edit(1)','Edit(2)','Resume'],True)
finally:stop()
start('ending',{'EMBERFIELD_DEPTH_LAB':'1'})
try:
 button('Start');time.sleep(.5)
 # Existing prepared depth lab is an escaped-state inspection, not natural completion.
 if node('Descend'):
  capture('16-prepared-gate-ending',(768,432),['Descend','Home'],True)
finally:stop()
start('water',{'EMBERFIELD_FLASK_LAB59':'water'})
try:
 button('Start');time.sleep(.2)
 capture('17-prepared-swim-action',(768,432),['Book(Vessel)'],True)
 x('key','g');x('mousemove','--window',wid,530,216);x('mousedown',1);time.sleep(.7);x('mouseup',1)
 x('key','b');time.sleep(.3);capture('18-real-water-stock',(768,432),['Outlet','Douse','CloseBook'],True)
finally:stop()
start('wash',{'EMBERFIELD_COMBAT_LAB60':'wash'})
try:
 button('Start');x('key','b');time.sleep(.3);capture('19-finite-reserve-before-use',(768,432),['Outlet','Douse','CloseBook'],True)
 button('Douse');x('mousemove','--window',wid,520,216);x('mousedown',1);time.sleep(.45);x('mouseup',1)
 x('key','b');time.sleep(.3);capture('20-finite-reserve-after-use',(768,432),['Outlet','Douse','CloseBook'],True)
finally:stop()
start('trade',{'EMBERFIELD_LOOT_INSPECT':'shop','EMBERFIELD_LOOT_GOLD':'100'})
try:
 button('Start');x('key','Tab');time.sleep(.3);button('Trade')
 takes=[n['action']for n in rows()[-1]['nodes']if n['action'].startswith('Take(')and n['h']>0]
 capture('21-trade-desktop',(1280,720),['Workshop']+takes,True)
 capture('22-trade-small',(640,360),['Workshop']+takes,True)
 action=next(n['action']for n in rows()[-1]['nodes']if n['action'].startswith('Take(')and n['h']>0)
 button(action);confirm='Confirm'+action
 capture('23-purchase-confirmation',(640,360),[confirm,'CloseBook'],True)
 button(confirm);capture('24-reclaim-old-wand',(768,432),['Reclaim','Workshop'],True)
 button('Reclaim');capture('25-reclaimed-without-refill',(768,432),['Reclaim','Workshop'],True)
finally:stop()
report=dict(version='0.73.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),physical_android_tested=False,prepared_frames_are_not_progression_proof=True)
(D/'client-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('ACTUAL_CLIENT73_CAPTURE_PASS',len(frames))
