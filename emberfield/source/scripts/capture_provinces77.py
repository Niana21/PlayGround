#!/usr/bin/env python3
"""Actual generated-world Linux frames, no material editing or image retouching."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v77';D=R/'reports/v0.77-landscape';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[]
# Camera selection frozen from56 only; no terrain/actor data is injected.
world=json.loads((R/'artifacts/v56/province-audit.json').read_text())['worlds'][3]
assert world['seed']==41
scenes=[]
for r,y in zip(world['regions'],[450,450,950,950,1400,1400]):
 q=min(r['rooms'],key=lambda q:abs(q['position'][1]-y))
 scenes.append(('province-'+r['province'].lower(),41,q['room']))
q=min([q for r in world['regions']for q in r['rooms']],key=lambda q:abs(q['position'][0]-592)+abs(q['position'][1]-1050)*2)
scenes.append(('province-boundary',41,q['room']))
for name,seed,room in scenes:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v58-cache',EMBERFIELD_WORLD_SEED=str(seed),EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_UI_AUDIT='1')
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
   if name=='province-mycelium':time.sleep(.65);shot('-alive')

  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
if os.getenv('EMBERFIELD_NATURE_SCENE') and (D/'province-checks.json').exists():
 old=json.loads((D/'province-checks.json').read_text())['frames'];new={r['file']:r for r in frames};frames=[new.get(r['file'],r)for r in old]
(D/'province-checks.json').write_text(json.dumps(dict(version='0.77.0-candidate',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),world_materials_unedited=True,prepared_views_explicitly_labelled=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS province views and living ambient frames',len(frames))
