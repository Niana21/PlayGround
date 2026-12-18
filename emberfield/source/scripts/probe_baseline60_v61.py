#!/usr/bin/env python3
"""25s full Linux client probe without screenshots/UI audit/concurrent builds.
This is application LOOP under software Vulkan, not phone/present FPS.
"""
from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v61';B=Path('/var/tmp/ember61-baseline60/emberfield');log=A/'runtime-baseline60-loop.log'
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',XDG_CONFIG_HOME='/var/tmp/ember-config',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true')
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
with log.open('w')as f:
 p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(200):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2);x('keydown','Return');time.sleep(.25);x('keyup','Return');time.sleep(25)
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
s=log.read_text();assert 'panicked'not in s and 'ERROR'not in s
rows=re.findall(r'FRAME_METRICS LOOP (\d+)/с · мс p50 ([\d.]+) / p95 ([\d.]+) / p99 ([\d.]+).*?n=(\d+)',s)
assert len(rows)>10,rows
last=rows[-1];d=dict(version='0.60.0',loop_hz=int(last[0]),p50_ms=float(last[1]),p95_ms=float(last[2]),p99_ms=float(last[3]),samples=int(last[4]),published_windows=len(rows),duration_seconds=25,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),source='Idle natural seed41 spawn, Linux llvmpipe1536x864, no screenshots/UI inspector/touch preview/concurrent builds during this25s probe. Ordinary capture metrics retained separately; NOT Android/presentFPS or active-combat benchmark.',physical_android_tested=False,minimum_120fps_verified=False)
(A/'baseline60-loop.json').write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n');print(json.dumps(d,ensure_ascii=False,indent=2))
