#!/usr/bin/env python3
"""Actual desktop real-time scheduler under normal/forced-delayed rendering.
Prepared cleared strip, no foes. Does not claim phoneFPS or normal-world balance.
"""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v43';D=R/'reports/v0.43-tempo';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];scenes=[]
for name,delay in [('clock-normal',0),('clock-delayed',160)]:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TEMPO_LAB='1',EMBERFIELD_FRAME_DELAY_MS=str(delay),EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
 log=A/f'runtime-{name}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
 def key(k):x('keydown',k);time.sleep(.35);x('keyup',k)
 def layout():return json.loads(re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def click(action):
  n=next(n for n in layout()['nodes']if n['action']==action);x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.2);x('mousedown',1);time.sleep(.4);x('mouseup',1);time.sleep(.8)
 with log.open('w')as f:
  p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(200):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2);key('Return');time.sleep(1);key('Escape');time.sleep(1);click('Metrics');click('Resume');time.sleep(12)
   before=log.read_text();rows=re.findall(r'FRAME_METRICS LOOP (\d+)/с .*?SIM ([\d.]+)Гц · долг ([\d.]+)мс · срез ([\d.]+)мс',before);assert len(rows)>6,(name,rows)
   last=rows[-1];hz=float(last[1]);drop=float(last[3]);assert 27.5<=hz<=31.5,(name,last);assert drop<=50,(name,last)
   if delay:assert int(last[0])<10,(name,last)
   path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);assert Image.open(path).size==(1536,864)
   frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source=f'Actual Linux client prepared empty tempo strip; forced desktop delay{delay}ms/frame, no foes. Production real-clock scheduler/metrics, NOT Android or natural combat.'))
   scenes.append(dict(scene=name,forced_frame_delay_ms=delay,observed_loop_hz=int(last[0]),observed_simulation_hz=hz,debt_ms=float(last[2]),discarded_ms=drop,published_windows=len(rows),capture_after_active_seconds=12))
  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
result=dict(version='0.43.0',frames=frames,scenes=scenes,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),normal_and_delayed_clock_rate_verified=True,prepared_empty_strip=True,physical_android_tested=False,minimum_120fps_verified=False,limits='Synthetic desktop delay, not hardware/Android FPS; severe overload remains bounded and explicitly discards time.')
(D/'clock-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS2actualclockframes;normal+delayedSIMnear30Hz',scenes)
