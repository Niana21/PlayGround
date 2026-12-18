#!/usr/bin/env python3
"""Actual generated-world Linux frames, no material editing or image retouching."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';D=R/'reports/v0.57-visuals';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[]
# Camera selection frozen from56 only; no terrain/actor data is injected.
worlds={w['seed']:w for w in json.loads((R/'artifacts/v56/biome-audit.json').read_text())['worlds']}
def site(seed,scene,biome):
 return next(s['room']for s in worlds[seed]['sites']if s['scene']==scene and s['biome']==biome)
scenes=[('living-start',41,None),('root-grove',41,site(41,'Grove','Mine')),('lake-cascade',41,site(41,'Waterfall','Cistern')),('fungal-lake',778,site(778,'Reservoir','Cistern')),('basalt-geode',41,site(41,'Geode','Cinders')),('oil-basin',778,site(778,'OilWorks','Cinders')),('shale-roots',778,site(778,'Grove','Mine')),('limestone-hall',41,site(41,'Pillars','Cistern')),('mine-traces',41,site(41,'Gallery','Mine')),('bone-cave',41,site(41,'SandShelf','Mine')),('rift-cave',778,site(778,'Crystals','Cistern')),('deep-shelf',778,site(778,'Pillars','Cinders')),('ancient-root',2,'root'),('ancient-crown',2,'crown')]
if os.getenv('EMBERFIELD_NATURE_SCENE'):scenes=[s for s in scenes if s[0]==os.environ['EMBERFIELD_NATURE_SCENE']]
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
   x('mousemove','--window',wid,n['x'],n['y']);x('mousedown',1);time.sleep(.22);x('mouseup',1);time.sleep(.22 if isinstance(room,str) else 2);shot('')

  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
if os.getenv('EMBERFIELD_NATURE_SCENE') and (D/'nature-checks.json').exists():
 old=json.loads((D/'nature-checks.json').read_text())['frames'];new={r['file']:r for r in frames};frames=[new.get(r['file'],r)for r in old]
(D/'nature-checks.json').write_text(json.dumps(dict(version='0.57.0',frames=frames,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),world_materials_unedited=True,prepared_views_explicitly_labelled=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actual generated-world frames',len(frames))
