#!/usr/bin/env python3
"""Held actual Linux windows; no natural-play or device-performance claims."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.29';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':93'
binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-v27-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':93','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*(['key','--delay','180',*map(str,a[1:])] if a and a[0]=='key' else list(map(str,a)))],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
(O/'runtime-checks.json').unlink(missing_ok=True)
biomes=['forest','desert','frost','mire','crypt','abyss','volcano','storm']
try:
 time.sleep(.6)
 for page,biome in enumerate(biomes):
  for pose in ['walk','windup']:
   lang='ru' if pose=='walk' else 'en';q='high' if lang=='ru' else 'low'
   with tempfile.TemporaryDirectory(prefix='ember-materials-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
    mode=f'{page}:{pose}'
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME=biome,EMBERFIELD_SMOKE_MATERIALS=mode)
    log=R/f'artifacts/v29/runtime-{biome}-{pose}.log'
    with log.open('w') as f:
     game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
     try:
      for _ in range(240):
       if game.poll() is not None:raise RuntimeError(log.read_text())
       p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
       if p.returncode==0:wid=p.stdout.splitlines()[0];break
       time.sleep(.1)
      else:raise RuntimeError('no window')
      x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(1.5)
      for attempt in range(30):
       if 'EMBERFIELD_SMOKE_MATERIALS_READY:'+mode in log.read_text():break
       x('key','Return');time.sleep(1.0)
      else:raise RuntimeError('did not reach prepared run: '+mode)
      hero=['warden','seer','reaver'][page%3]
      expected=f'EMBERFIELD_SMOKE_MATERIALS_READY:{mode}:hero={hero}:biome={biome}:count=6'
      assert expected in log.read_text(),log.read_text()
      for size in [(1280,720),(960,540)]:
       x('windowsize','--sync',wid,*size);time.sleep(1.0)
       name=f'materials-{biome}-{pose}-{lang}-{size[0]}.png';p=O/name
       subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
       im=Image.open(p).convert('RGB');assert im.size==size and len(im.getcolors(im.width*im.height))>100
       if size==(1280,720):
        border=im.crop((24,24,304,26)).tobytes()
        assert len(set(border))>3,'HUD pixel frame not rendered'
       records.append(dict(file=name,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),page=page,pose=pose,language=lang,quality=q,reduced_flashes=q=='low',biome=biome))
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==32
 for biome in biomes:
  assert Image.open(O/f'materials-{biome}-walk-ru-1280.png').tobytes()!=Image.open(O/f'materials-{biome}-windup-en-1280.png').tobytes()
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.29.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v29/compiled-inputs.json').read_bytes()).hexdigest(),source='Actual held Linux windows, 8 biome pages x2prepared states x2resolutions. All39enemy kinds across pages0..6, page7 repeats regional specimens. Three heroes selected by page. Not natural combat/Android/FPS; quality/language covary and do not provide isolated quality A/B.',physical_android_tested=False,fixture_ready_log_verified=True,checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS32actual Linux material/shadow fixture windows; visual review required')
finally:xvfb.terminate();xvfb.wait()
