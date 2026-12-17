#!/usr/bin/env python3
"""Actual client keyboard/resize UI stress, never Android/performance proof."""
from pathlib import Path
import os,subprocess,time,re,json,hashlib,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v63';baseline='--baseline' in sys.argv;tag='baseline62'if baseline else'current63';B=Path('/var/tmp/ember63-baseline62/emberfield')if baseline else Path('/var/tmp/ember-v33-target/debug/emberfield');log=A/f'runtime-ui-stress-{tag}.log'
e=os.environ.copy()
for k in list(e):
 if k.startswith('EMBERFIELD_'):e.pop(k)
e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_HUD_AUDIT63='1',EMBERFIELD_TOUCH_PREVIEW='1')
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
with log.open('w')as f:
 x('keyup','a','d','space','Return','Tab');x('mouseup',1);p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
 try:
  for _ in range(250):
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   if p.poll()is not None:raise RuntimeError(log.read_text()[-5000:])
   time.sleep(.1)
  else:raise RuntimeError('window timeout')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,768,432);time.sleep(1);x('key','Return');time.sleep(.8)
  operations=[]
  for round in range(4):
   for key in ['1','2','g','f','3']*3:x('key',key);operations.append(key);time.sleep(.09)
   for key in ['Tab','Tab','m','m','Escape','Escape']:x('key',key);operations.append(key);time.sleep(.16)
   width,height=([1536,864]if round%2==0 else[768,432]);x('windowsize','--sync',wid,width,height);operations.append(f'resize{width}x{height}');time.sleep(.45)
  # Real movement/flight/reversal, no terrain or hero fixture.
  for key in ['d','a']:
   x('keydown',key,'space');time.sleep(.7);x('keyup',key,'space');time.sleep(.3)
  time.sleep(.5)
 finally:
  x('keyup','a','d','space');p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
s=log.read_text();assert 'panicked'not in s and 'ERROR'not in s
layouts=[json.loads(s)for s in re.findall(r'UI_LAYOUT_AUDIT (.+)',s)];active=[j for j in layouts if any(n['action']=='Wand(0)'and n['w']>0 and n['h']>0 for n in j['nodes'])]
short=[j for j in active if j['hud_bottom']<=30];out=dict(version='0.62.0'if baseline else'0.63.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),operations=operations,layout_change_events=len(layouts),active_dock_layout_events=len(active),short_hud_layout_events=len(short),short_hud_definition='Active dock exists and computed HUD text bottom <=30px; old UI audit logs changes, NOT every frame or guaranteed visible blank screenshot.',physical_android_tested=False,presentation_fps_measured=False)
if not baseline:
 rows=[json.loads(t)for t in re.findall(r'HUD63_AUDIT (.+)',s)];active_rows=[r for r in rows if not r['menu']];assert len(active_rows)>100
 assert all(r['hud_count']==1 and r['nonempty']==1 and r['dock_count']==1 for r in active_rows)
 assert len({r['hud_entity']for r in rows})==1 and len({r['dock_entity']for r in rows})==1
 assert all(r['flask_inside']for r in active_rows),[r for r in active_rows if not r['flask_inside']][-3:]
 out.update(per_frame_postlayout_samples=len(rows),active_samples=len(active_rows),blank_text_samples=0,hud_entity_replacements=0,dock_entity_replacements=0,flask_bounds_pass=True,scope='Same keyboard/resize script plus real every-frame postlayout new instrumentation;empty Text/identity/bounds verified. Not physicaltouch/presentationFPS or proof of all rendererframes.')
(A/f'ui-stress-{tag}.json').write_text(json.dumps(out,indent=2)+'\n');print(json.dumps(out,indent=2))
