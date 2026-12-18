#!/usr/bin/env python3
"""Extra actual client frames: two prepared biomes, safe-area and small-window UI."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.38-materials';frames=[];checks=[]
for name,room,w,h,insets in [('cistern',24,1536,864,[0,0,0,0]),('cinders',43,1536,864,[0,0,0,0]),('wide-safe',None,1560,720,[44,0,44,24]),('small',None,640,360,[0,0,0,0])]:
 e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_SMOKE_SAFE_INSETS=','.join(map(str,insets)))
 if room is not None:e['EMBERFIELD_WORLD_INSPECT']=str(room)
 log=R/f'artifacts/v38/runtime-{name}.log'
 def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
 def data():return json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def click(action):
  n=[n for n in data()['nodes'] if n['action']==action][-1];x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.18);x('mousedown',1);time.sleep(.25);x('mouseup',1);time.sleep(.7)
 def shot(suffix):
  time.sleep(.5);d=data();assert all(n['inside'] for n in d['nodes'])
  for n in d['nodes']:
   assert n['x']-n['w']/2>=insets[0]-1 and n['x']+n['w']/2<=w-insets[2]+1,(name,n)
   assert n['y']-n['h']/2>=insets[1]-1 and n['y']+n['h']/2<=h-insets[3]+1,(name,n)
  path=O/f'{name}-{suffix}.png';subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
  assert Image.open(path).size==(w,h)
  source=f'Actual Linux renderer; prepared desktop inspector room{room}, NOT natural progression.' if room is not None else 'Actual ordinary Linux client; desktop-only touch UI preview/synthetic safe-insets, NOT physical Android.'
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[w,h],source=source));checks.append(dict(frame=str(path.relative_to(R)),insets=insets,all_buttons_inside_safe_rectangle=True,**d))
 with log.open('w') as f:
  p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(200):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll() is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,w,h);time.sleep(2)
   if room is None:shot('menu')
   click('Start');time.sleep(1);shot('play')
   if room is None:
    click('Pause');shot('pause');click('Workshop');assert any(n['action'].startswith('Edit(') for n in data()['nodes']),data();shot('runes');click('Resume');click('Chart');shot('atlas')
  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked' not in log.read_text() and 'ERROR' not in log.read_text()
result=dict(version='0.38.0',frames=frames,layout_checks=checks,physical_android_tested=False,limits='Prepared biome positions and synthetic insets, not physical touchscreen/OS safe-area verification')
(O/'extra-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS',len(frames),'extra client frames;buttons inside safe rectangles')
