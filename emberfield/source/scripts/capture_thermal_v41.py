"""Unpaused thermal laboratory: no menu covering the heated surface.
Screenshots and nearest debug tick are asynchronous, not exact frame-state snapshots.
"""
from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.41-ecology';A=R/'artifacts/v41'
e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_MATERIAL_LAB='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
log=A/'runtime-thermal-live.log';frames=[];states=[]
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
def latest():
 rows=re.findall('MATERIAL_AUDIT (.+)',log.read_text());return {k:int(v)for k,v in re.findall(r'(\w+)=(\d+)',rows[-1])}if rows else {}
with log.open('w')as f:
 p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
 try:
  end=time.monotonic()+30
  while time.monotonic()<end:
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   assert p.poll()is None;time.sleep(.1)
  else:raise RuntimeError('No window')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2)
  x('keydown','Return');time.sleep(.12);x('keyup','Return')
  for target,name in [(30,'thermal-live-hot'),(180,'thermal-live-later')]:
   end=time.monotonic()+30
   while latest().get('tick',0)<target:
    assert p.poll()is None and time.monotonic()<end;time.sleep(.015)
   before=latest();path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);after=latest()
   states.append(dict(target=target,before=before,after=after))
   frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual unpaused Linux renderer; artificial laboratory. Nearest logged ticks bracket screenshot request, not exact rendered physics state. NOT Android.'))
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked'not in log.read_text() and 'ERROR'not in log.read_text()
(D/'thermal-live-checks.json').write_text(json.dumps(dict(version='0.41.0',frames=frames,states=states,prepared_artificial_lab=True,physical_android_tested=False),ensure_ascii=False,indent=2)+'\n')
print('PASS2 unpaused thermal laboratory frames; asynchronous source states recorded')
