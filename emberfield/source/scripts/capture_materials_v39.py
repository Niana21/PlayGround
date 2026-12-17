#!/usr/bin/env python3
"""Actual renderer on a prepared material laboratory, not natural gameplay."""
from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.39-thermal';A=R/'artifacts/v39';frames=[];states=[]
e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_MATERIAL_LAB='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
log=A/'runtime-material-lab.log'
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
def latest():
 lines=re.findall('MATERIAL_AUDIT (.+)',log.read_text());return {k:int(v) for k,v in re.findall(r'(\w+)=(\d+)',lines[-1])} if lines else {}
def pause():x('keydown','Escape');time.sleep(.12);x('keyup','Escape');time.sleep(.65)
with log.open('w') as f:
 p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(200):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   time.sleep(.1)
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2)
  data=json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);n=next(n for n in data['nodes'] if n['action']=='Start')
  x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.15);x('mousedown',1);time.sleep(.12);x('mouseup',1);x('mousemove','--window',wid,768,500)
  for target in [1,30,90,180]:
   end=time.monotonic()+25
   while latest().get('tick',0)<target:
    assert p.poll() is None and time.monotonic()<end,latest();time.sleep(.015)
   pause();state=latest();states.append(state);path=D/f'materials-{target:03}.png'
   subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
   frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual Linux client; ARTIFICIAL material laboratory, ordinary pause after requested tick to flush softwareGPU; NOT natural world progression/Android.'))
   if target!=180:pause()
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked' not in log.read_text() and 'ERROR' not in log.read_text()
# Open rectangle: gas may cross top/side boundary. Conservation belongs to sealed fixtures.
assert all(s['water']+s['steam']>0 for s in states)
assert states[-1]['tick']>=180
result=dict(version='0.39.0',frames=frames,states=states,water_equivalent_conserved_in_lab=False,regional_water_counts_reported_not_closed_system=True,regional_water_equivalent=[s['water']+s['steam'] for s in states],regional_sand_counts_reported_not_closed_system=True,prepared_artificial_lab=True,physical_android_tested=False,notes=['Oil/wood intentionally burn; their counts not conserved','Water+steam and sand counts are REGIONAL: material can cross open rectangle; global conservation tested by isolated sealed fixtures, NOT claimed for this screenshot crop','Paused after target tick; exact sampled state recorded, not exact timestamp video','No pressure/worldwide thermal solver/rigidbody claim; bounded contact heat added'])
(D/'material-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS4 actual lab frames; open-region water/steam and sand boundary flux explicitly reported')
