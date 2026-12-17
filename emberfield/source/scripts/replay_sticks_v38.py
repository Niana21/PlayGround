from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.38-materials';label=os.environ.get('EMBERFIELD_REPLAY_LABEL','')
suffix='-'+label if label else ''
log=R/f'artifacts/v38/runtime-touch-replay{suffix}.log'
e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_TOUCH_REPLAY='1')
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True).stdout.strip()
frames=[]
with log.open('w') as f:
 p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(200):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll() is not None:raise RuntimeError(log.read_text())
   time.sleep(.1)
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2);x('keydown','Return');time.sleep(.25);x('keyup','Return')
  start=time.monotonic()
  for delay,name in [(1.8,'sticks-both-held'),(4.2,'sticks-aim-down'),(6.8,'sticks-released')]:
   time.sleep(max(0,start+delay-time.monotonic()))
   path=O/(name+suffix+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
   frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual Linux client fed synthetic Bevy TouchInput events17/91 through production input adapter; NOT physical multitouch.'))
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
s=log.read_text();rows=re.findall(r'TOUCH_REPLAY_SAMPLE t=([\d.]+) left=(\w+) right=(\w+) dx=([-\d.]+) dy=([-\d.]+) ax=([-\d.]+) ay=([-\d.]+) shots=(\d+) fuel=([\d.]+)',s)
assert rows and any(r[1:3]==('true','true') and int(r[7])>0 for r in rows),rows
assert any(float(r[6])<-.2 for r in rows) and any(float(r[6])>.2 for r in rows)
assert any(float(r[0])>6.2 and r[1:3]==('false','false') for r in rows)
assert min(float(r[8]) for r in rows)<95
assert 'WAND_SELECTED slot=1' in s
assert any('left=true right=true' in line and 'wand=1' in line for line in s.splitlines() if 'TOUCH_REPLAY_SAMPLE' in line)
assert 'panicked' not in s and 'ERROR' not in s
result=dict(version='0.38.0',frames=frames,simultaneous_move_flight_aim_fire_verified=True,aim_changed_up_to_down=True,third_finger_wand_switch_while_holding_both=True,end_and_cancel_release_verified=True,physical_android_tested=False,samples=len(rows),limits='Synthetic events through Bevy on Linux; no physical touchscreen or Android lifecycle validation')
(O/('touch-replay'+suffix+'.json')).write_text(json.dumps(result,indent=2)+'\n');print('PASS twin-stick Bevy event replay',len(rows),'samples;3 actual frames')
