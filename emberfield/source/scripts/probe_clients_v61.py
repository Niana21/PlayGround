#!/usr/bin/env python3
"""ABBA 25s natural-idle full client measurements. Linux LOOP, NOT present FPS."""
from pathlib import Path
import os,subprocess,time,json,re,hashlib,statistics
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v61'
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',XDG_CONFIG_HOME='/var/tmp/ember-config',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true')
def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
results=[]
for ix,version in enumerate(['60','61','61','60']):
 B=Path('/var/tmp/ember61-baseline60/emberfield')if version=='60'else Path('/var/tmp/ember-v33-target/debug/emberfield');log=A/f'runtime-loop-{ix}-{version}.log'
 with log.open('w')as f:
  x('keyup','a','d','w','s','space','Return');p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(250):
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
 rows=re.findall(r'FRAME_METRICS LOOP (\d+)/с · мс p50 ([\d.]+) / p95 ([\d.]+) / p99 ([\d.]+).*?растр ([\d.]+) · шаги ([\d.]+).*?n=(\d+).*?SIM ([\d.]+)Гц · долг ([\d.]+)мс · срез ([\d.]+)мс',s);assert len(rows)>10
 r=rows[-1];out=dict(version='0.'+version+'.0',index=ix,loop_hz=int(r[0]),p50_ms=float(r[1]),p95_ms=float(r[2]),p99_ms=float(r[3]),raster_cpu_p95_ms=float(r[4]),simulation_cpu_p95_ms=float(r[5]),samples=int(r[6]),simulation_hz=float(r[7]),simulation_debt_ms=float(r[8]),simulation_dropped_ms=float(r[9]),binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),duration_seconds=25,log=str(log.relative_to(R)));results.append(out);print(json.dumps(out),flush=True)
summary={}
for v in ['0.60.0','0.61.0']:
 rr=[r for r in results if r['version']==v];summary[v]={k:statistics.median(r[k]for r in rr)for k in ['p50_ms','p95_ms','p99_ms','raster_cpu_p95_ms','simulation_cpu_p95_ms','simulation_hz','simulation_dropped_ms']}
d=dict(version='0.61.0',status='PASS',protocol='ABBA exactpublished60/new61/new61/exactpublished60;each25s idle natural seed41spawn;Linux1536x864/llvmpipe/LP_NUM_THREADS2/shaderdiskcachedisabled;2smetricwarmup;no capture/UIaudit/touchpreview/concurrent builds or CPU audits;lastwindowperrun;medianof2runpercentiles,notpooled',runs=results,median_of_two_run_percentiles=summary,physical_android_tested=False,presentation_fps_measured=False,minimum_120fps_verified=False,scope='Natural idle only; application loop and CPU timings, not active combat/phone/GPU presentation. OS scheduling and software Vulkan remain noise sources.')
(A/'client-loop-paired.json').write_text(json.dumps(d,indent=2)+'\n');print('PASS61 ABBA Linux LOOP comparison;notphoneFPS',flush=True)
