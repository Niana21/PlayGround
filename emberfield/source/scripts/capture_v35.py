#!/usr/bin/env python3
"""Actual Linux frames + real UI clicks. Prepared loot views explicitly labelled."""
from pathlib import Path
from PIL import Image
import os,subprocess,time,json,re,hashlib,tempfile
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.35-performance';O.mkdir(exist_ok=True,parents=True)
B=Path('/var/tmp/ember-v33-target/debug/emberfield');base=os.environ.copy();base.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_UI_AUDIT='1',XDG_CONFIG_HOME='/var/tmp/ember-config')
records=[];actions=[];layouts=[]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix='ember-v35-capture-') as td:
 for name,site,gold in [('ordinary',None,None),('find','0','100'),('shop','shop','100'),('poor-shop','shop','0')]:
  e=base.copy();e['XDG_DATA_HOME']=td
  if site is not None:e['EMBERFIELD_LOOT_INSPECT']=site;e['EMBERFIELD_LOOT_GOLD']=gold
  log=R/f'artifacts/v35/runtime-{name}.log'
  def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
  def key(k,d=.25):x('keydown',k);time.sleep(d);x('keyup',k);time.sleep(.7)
  def layout():return json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1])
  def click(action):
   n=next(n for n in layout()['nodes'] if n['action']==action)
   assert n['inside'],n
   x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.12);x('mousedown',1);time.sleep(.26);x('mouseup',1);time.sleep(.85)
  def shot(title):
   time.sleep(.35);data=layout();outside=[n for n in data['nodes'] if not n['inside']];assert not outside,(title,outside)
   path=O/(title+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=45)
   im=Image.open(path).convert('RGB');assert len(im.getcolors(im.width*im.height))>30
   kind='Ordinary Linux client, seed41, natural spawn; no prepared position or resources.' if site is None else f'Linux desktop-only inspector: prepared at offer {site}, starting gold {gold}; NOT natural progression or economy proof.'
   records.append(dict(file=str(path.relative_to(R)),sha256=sha(path),size=list(im.size),source=kind));layouts.append(dict(frame=title,**data))
  def resize(w,h):x('windowsize','--sync',wid,w,h);time.sleep(1.3)
  with log.open('w') as f:
   game=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
   try:
    for _ in range(200):
     if game.poll() is not None:raise RuntimeError(log.read_text())
     q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
     if q.returncode==0:wid=q.stdout.splitlines()[-1];break
     time.sleep(.1)
    else:raise RuntimeError('window timeout')
    x('windowfocus','--sync',wid);resize(1280,720);time.sleep(1)
    if name=='ordinary':shot('menu')
    click('Start');time.sleep(4)
    if name=='ordinary':
     shot('ordinary-start-metrics');assert 'FRAME_METRICS' in log.read_text()
     key('d',.8);key('space',.45);shot('ordinary-movement')
     click('Workshop');shot('ordinary-runes');resize(640,360);shot('ordinary-runes-compact');resize(1280,720);click('Resume')
     click('Chart');shot('ordinary-atlas');click('Resume');click('Pause');shot('ordinary-pause');resize(640,360);shot('ordinary-pause-compact');resize(1280,720)
     click('Metrics');assert not any(n['action']=='Trade' for n in layout()['nodes'])
     click('Restart');shot('new-world');seeds=re.findall(r'WORLD_STARTED seed=(\d+)',log.read_text());assert seeds==['41','2654435810'],seeds
     click('Pause');click('Retry');shot('repeat-seed');seeds=re.findall(r'WORLD_STARTED seed=(\d+)',log.read_text());assert seeds==['41','2654435810','2654435810'],seeds
     actions.append(dict(action='Real UI: new world + same-seed replay',seeds=seeds,verified=True))
    else:
     click('Workshop');shot(name+'-runes');resize(640,360);shot(name+'-runes-compact');resize(1280,720);click('Trade');shot(name+'-comparison');resize(640,360);shot(name+'-comparison-compact')
     take=[n['action'] for n in layout()['nodes'] if n['action'].startswith('Take(')]
     if name=='poor-shop':
      assert not take,take;assert 'WAND_TAKEN' not in log.read_text();actions.append(dict(action='Poor shop exposes no purchase button',verified=True))
     else:
      assert take
      first=take[0];click(first);shot(name+'-after-take-compact')
      assert all(n['action']!=first for n in layout()['nodes'])
      taken=re.findall(r'WAND_TAKEN index=(\d+) slot=(\d+) gold=(\d+)',log.read_text());assert len(taken)==1,taken
      expected=110 if name=='find' else 82
      assert int(taken[0][2])==expected,taken
      actions.append(dict(action='Real UI single-use '+name,offer=int(taken[0][0]),slot=int(taken[0][1]),gold_after=int(taken[0][2]),verified=True,prepared=True))
   finally:
    game.terminate()
    try:game.wait(timeout=10)
    except subprocess.TimeoutExpired:game.kill();game.wait()
  assert 'panicked' not in log.read_text() and 'ERROR' not in log.read_text(),log
result=dict(version='0.35.0',binary_sha256=sha(B),physical_android_tested=False,frames=records,actions=actions,layout_checks=layouts,limits=['Actual Linux llvmpipe, NOT Android FPS/touch/lifecycle evidence','Loot/shop positions and resources prepared via desktop-only inspector; not natural progression','UI rectangle checks cover captured sizes, not all devices'])
(O/'runtime-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('PASS',len(records),'actual frames;',len(actions),'verified UI scenarios; all captured action rectangles inside window')
