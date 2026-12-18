#!/usr/bin/env python3
"""Real Linux client controls + screenshots; not Android/touch/FPS proof.
Checks reachable modal buttons at small landscape sizes and actual new page navigation.
"""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v76';D=R/'reports/v0.76-release';D.mkdir(parents=True,exist_ok=True)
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
def capture(name,size,actions,prepared=False,settle=1.):
 x('windowsize','--sync',wid,*size);time.sleep(settle)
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
 capture('01-title-desktop',(1280,720),['Start','Book(Seeds)','Book(Guide)','Book(Journal)','Book(Field)','Book(Settings)'])
 capture('02-title-small',(640,360),['Start','Book(Seeds)','Book(Guide)','Book(Journal)','Book(Field)','Book(Settings)'])
 button('Book(Settings)');capture('03-settings-small',(640,360),['Quiet','Trace','CloseBook']);button('Quiet');button('Trace');button('CloseBook')
 button('Start');time.sleep(.5);capture('04-natural-entry',(768,432),['Book(Vessel)','Book(Field)','Kick','Probe'])
 x('key','v');x('keydown','d');time.sleep(1.);x('keyup','d');x('key','v');time.sleep(.2)
 button('Book(Field)');capture('05-field-hub-small',(640,360),['Probe','Mark','Book(Route)','Book(Tasks)','CloseBook'])
 button('Book(Route)');capture('06-own-trace-and-marks',(640,360),['Mark','Book(Logistics)','CloseBook']);button('CloseBook')
 button('Book(Field)');button('Book(Tasks)');capture('07-field-tasks',(640,360),['CloseBook']);button('CloseBook')
 button('Book(Field)');button('Book(Samples(0))');capture('08-unknown-sample',(640,360),['Book(Samples(1))','Probe','CloseBook']);button('CloseBook')
 button('Book(Field)');button('Book(Regions(0))');capture('09-locked-region-story',(640,360),['Book(Regions(1))','CloseBook']);button('CloseBook')
 button('Book(Field)');button('Book(Bestiary(0))');capture('10-locked-bestiary',(640,360),['Book(Bestiary(1))','CloseBook']);button('CloseBook')
 button('Book(Field)');button('Book(Incidents)');capture('11-real-chronology',(640,360),['Book(Logistics)','CloseBook']);button('Book(Logistics)');capture('12-expedition-logistics',(640,360),['CloseBook']);button('CloseBook')
 x('key','b');time.sleep(.3);capture('13-reserve-and-metered-small',(640,360),['Outlet','Douse','Metered','ReserveWater','CloseBook']);button('Metered');button('ReserveWater');capture('14-reserve-settings',(768,432),['CloseBook']);button('CloseBook')
 x('key','k');capture('15a-local-kick-attempt',(768,432),['Kick','Probe'],False,settle=.04)
 x('key','Escape');time.sleep(.3);button('Home');capture('15-return-menu',(640,360),['Start','Book(Field)','Book(Settings)'])
finally:stop()
start('workshop',{'EMBERFIELD_WAND_LAB':'normal'})
try:
 button('Start');x('key','Tab');time.sleep(.4)
 capture('16-workshop-small',(640,360),['Edit(0)','Edit(1)','Edit(2)','Resume','Book(Forecast)'],True)
 button('Edit(0)');capture('17-rune-palette-small',(640,360),['ChooseRune(0, Spark)','ChooseRune(0, Dig)','Book(Palette(0, 1))','CloseBook'],True)
 button('Book(Palette(0, 1))');capture('18-rune-palette-modifiers',(640,360),['ChooseRune(0, Bounce)','ChooseRune(0, Empty)','CloseBook'],True)
 button('ChooseRune(0, Bounce)');capture('19-edited-and-undo',(640,360),['UndoRunes','Book(Forecast)','Resume'],True)
 button('UndoRunes');button('Book(Forecast)');capture('20-cast-timeline-and-mana',(640,360),['CloseBook'],True)
finally:stop()
start('water',{'EMBERFIELD_FLASK_LAB59':'water'})
try:
 button('Start');x('key','t');time.sleep(.3);button('Book(Field)');button('Book(Samples(0))');
 for j in range(1,5):button(f'Book(Samples({j}))')
 capture('21-prepared-real-water-probe',(640,360),['Probe','CloseBook'],True);button('CloseBook')
 button('Book(Field)');button('Book(Regions(0))');button('Book(Regions(1))');capture('26-contact-region-story',(640,360),['CloseBook'],True);button('CloseBook')
 button('Book(Field)');button('Book(Tasks)');capture('27-confirmed-water-protocol',(640,360),['CloseBook'],True);button('CloseBook')
 x('key','b');time.sleep(.3);capture('22-real-reservoir',(640,360),['Metered','ReserveWater','CloseBook'],True)
finally:stop()
start('trade',{'EMBERFIELD_LOOT_INSPECT':'shop','EMBERFIELD_LOOT_GOLD':'100'})
try:
 button('Start');x('key','Tab');time.sleep(.2);button('Trade');capture('23-trade-small',(640,360),['Workshop'],True)
 action=next(n['action']for n in rows()[-1]['nodes']if n['action'].startswith('Take(')and n['h']>0)
 button(action);button('Confirm'+action);capture('24-reclaim-small',(640,360),['Reclaim','Workshop','Book(Exchange)'],True);button('Book(Exchange)');capture('25-exchange-detail-small',(640,360),['Reclaim','CloseBook'],True)
finally:stop()
report=dict(version='0.76.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),physical_android_tested=False,prepared_frames_are_not_progression_proof=True)
(D/'client-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('ACTUAL_CLIENT74_CAPTURE_PASS',len(frames))
