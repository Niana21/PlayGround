#!/usr/bin/env python3
"""Synthetic Bevy TouchInput through real UI/stick pipeline, NOT physical touch."""
from pathlib import Path
import subprocess,time,os,json,re,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.59-fluids';A=R/'artifacts/v59';B=Path('/var/tmp/ember-v33-target/debug/emberfield');log=A/'runtime-flask-touch.log'
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v59-cache',EMBERFIELD_FLASK_LAB59='water',EMBERFIELD_FLASK_AUDIT59='1',EMBERFIELD_FLASK_TOUCH59='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1')
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,capture_output=True,text=True,check=True,timeout=20).stdout.strip()
def rows():
 out=[]
 for s in re.findall(r'FLASK_AUDIT59 (.+)',log.read_text()):
  try:out.append(json.loads(s))
  except json.JSONDecodeError:pass
 return out
frames=[]
def shot(name):
 time.sleep(.15) # Let the next actual swapchain frame show the observed input/tick.
 path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),sample=rows()[-1],source='Actual Linux client, prepared finite fixture, synthetic TouchInput via real Bevy UI and twin sticks; NOT Android/physical touchscreen.'))
with log.open('w')as f:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(900):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,960,540);time.sleep(1.4);x('key','Return');end=time.monotonic()+60;captured=set()
  while time.monotonic()<end:
   if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
   text=log.read_text();events=re.findall(r'FLASK_TOUCH59_EVENT t=([.\d]+) stage=(\d+)',text);stage=int(events[-1][1])if events else -1;r=rows()
   if r:
    if stage>=3 and stage<4 and r[-1]['flask_amount']>20 and 'fill'not in captured:shot('touch-flask-filling');captured.add('fill')
    if stage==4 and 'released'not in captured:
     target=r[-1]['tick']+4
     while rows()[-1]['tick']<target:time.sleep(.015)
     shot('touch-flask-released');captured.add('released')
    if stage==8 and 'pour'not in captured and r[-1]['mode']=='Pour'and r[-1]['flask_report']=='ВЫЛИВАЕТСЯ'and r[-1]['flask_amount']<max(q['flask_amount']for q in r):shot('touch-flask-pouring');captured.add('pour')
    if stage==9:time.sleep(.8);shot('touch-flask-cancelled');break
   time.sleep(.04)
  else:raise AssertionError(text[-4000:])
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
r=rows();assert len(re.findall('FLASK_TOUCH59_EVENT ',log.read_text()))==10
assert max(q['flask_amount']for q in r)>20
assert all(q['shots']==0 for q in r)
assert all(q['water']+q['steam']+q['flask_amount']==1160 for q in r)
assert any(q['mode']=='Pour'for q in r)
sections=re.split(r'(FLASK_TOUCH59_EVENT[^\n]+)',log.read_text())
for i in range(1,len(sections),2):
 if 'stage=4 'in sections[i] or 'stage=9 'in sections[i]:
  amounts=[json.loads(s)['flask_amount']for s in re.findall(r'FLASK_AUDIT59 (.+)',sections[i+1])]
  assert len(amounts)>3 and len(set(amounts))==1,(sections[i],amounts)
last=[q['flask_amount']for q in r[-6:]];assert len(set(last))==1,last
assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'flask-touch-checks.json').write_text(json.dumps(dict(version='0.59.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scene=True,synthetic_touch_events=10,real_bevy_ui_and_stick_pipeline=True,no_wand_shots=True,water_equivalent_constant=1160,cancel_stops_use=True,ended_stops_use=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS synthetic Bevy UI Fill/Pour + rightstick/Ended/Canceled;NOphysicaltouch;frames',len(frames))
