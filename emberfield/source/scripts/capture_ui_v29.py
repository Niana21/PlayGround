#!/usr/bin/env python3
"""Actual mouse navigation; normal menu states, no smoke state injection."""
from pathlib import Path
import os,subprocess,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.29-ui';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':98';binary='/var/tmp/ember-v27-target/debug/emberfield'
xvfb=subprocess.Popen(['Xvfb',':98','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
def key(k):
 x('keydown',k);time.sleep(.22);x('keyup',k);time.sleep(.8)
def click(xx,yy):
 x('mousemove','--window',wid,xx,yy);x('mousedown',1);time.sleep(.22);x('mouseup',1);time.sleep(1.)
records=[]
try:
 time.sleep(.6)
 for lang in ['ru','en']:
  with tempfile.TemporaryDirectory(prefix='ember-ui-') as root:
   p=Path(root)/'emberfield/profile.json';p.parent.mkdir();p.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality='high',low_fx=False,language=lang,screen_shake=False)))
   env=e.copy();env['XDG_DATA_HOME']=root
   for name in list(env):
    if name.startswith('EMBERFIELD_SMOKE_'):env.pop(name)
   log=R/f'artifacts/v29/runtime-ui-{lang}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     for _ in range(240):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      pp=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if pp.returncode==0:wid=pp.stdout.splitlines()[0];break
      time.sleep(.1)
     else:raise RuntimeError('no window')
     x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(4.)
     for screen,point in [('home',None),('biomes',(206,325)),('heroes',(110,383)),('armory',(295,383)),('settings',(205,441)),('bestiary',(205,500))]:
      if point:click(*point)
      p=O/f'ui-{screen}-{lang}-1280.png';subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
      im=Image.open(p).convert('RGB');assert im.size==(1280,720) and len(im.getcolors(im.width*im.height))>32
      records.append(dict(file=p.name,size=[1280,720],sha256=hashlib.sha256(p.read_bytes()).hexdigest(),mode=screen,language=lang,quality='high',held=False,input='actual mouse click' if point else 'normal home'))
      if point:key('Escape')
     assert len({r['sha256'] for r in records if r['language']==lang})==6,'menu click failed or duplicate capture'
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.29.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v29/compiled-inputs.json').read_bytes()).hexdigest(),source='12 actual normal menu windows, two languages; mouse clicks on home buttons and Escape back. Fresh profile selected, no smoke state injection. Manual screen-label verification required. Not Android/touch/FPS evidence.',physical_android_tested=False,checked=records),indent=2)+'\n')
 print('PASS12normal menu windows via actual mouse; manual label review required')
finally:xvfb.terminate();xvfb.wait()
