#!/usr/bin/env python3
"""Actual generated-world Linux frames, no material editing or image retouching."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';D=R/'reports/v0.57-visuals';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[]
# Camera selection frozen from56 only; no terrain/actor data is injected.
world=next(w for w in json.loads((R/'artifacts/v56/landmark-audit.json').read_text())['worlds']if w['seed']==41)
scenes=[('landmark-'+r['province'].lower(),41,r['room'])for r in world['sites']]
for pair,y in [(set(['Timber','Shale']),450),(set(['Karst','Mycelium']),950),(set(['Basalt','Oil']),1400)]:
 es=[e for e in world['ecotones']if {e['from'],e['to']}==pair and e['rooms'][0]//8==e['rooms'][1]//8]
 assert es,pair
 e=min(es,key=lambda e:abs(e['position'][1]-y))
 scenes.append(('contact-'+str(y),41,e['rooms'][0]))
for name,seed,room in scenes:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v57-cache',EMBERFIELD_WORLD_SEED=str(seed),EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_UI_AUDIT='1')
 if isinstance(room,str):e['EMBERFIELD_ANCIENT_INSPECT']=room
 elif room is not None:e['EMBERFIELD_WORLD_INSPECT']=str(room)
 log=A/f'runtime-nature-{name}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def layout():return json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
 def shot(suffix):
  data=layout();assert all(n['inside']for n in data['nodes']);path=D/(name+suffix+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);im=Image.open(path);assert im.size==(1536,864)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),seed=seed,prepared_room=room,source='Actual Linux generated world; natural spawn, seed set explicitly.'if room is None else f'Actual generated-world Linux renderer seed{seed}; prepared camera {room}. Terrain/materials/props not edited; NOT natural progression/Android.'))
 with log.open('w')as f:
  p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(900):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(1.5);n=[n for n in layout()['nodes']if n['action']=='Start'][-1]
   x('mousemove','--window',wid,n['x'],n['y']);x('mousedown',1);time.sleep(.22);x('mouseup',1);time.sleep(.35);shot('')
   if name.startswith('landmark-'):time.sleep(1.2);shot('-later')

  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
if os.getenv('EMBERFIELD_NATURE_SCENE') and (D/'landmark-checks.json').exists():
 old=json.loads((D/'landmark-checks.json').read_text())['frames'];new={r['file']:r for r in frames};frames=[new.get(r['file'],r)for r in old]
(D/'landmark-checks.json').write_text(json.dumps(dict(version='0.57.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),world_materials_unedited=True,prepared_views_explicitly_labelled=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS six landmark states plus three graphcontact views',len(frames))
