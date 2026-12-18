#!/usr/bin/env python3
"""Actual held Linux contexts, not earned combat, Android or frame-time evidence."""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.30-resonance';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':94'
e['LD_LIBRARY_PATH']='/var/tmp/ember-v27-libs/usr/lib/x86_64-linux-gnu:'+e.get('LD_LIBRARY_PATH','')
binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-v27-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':94','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*(['key','--delay','180',*map(str,a[1:])] if a and a[0]=='key' else list(map(str,a)))],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
(O/'runtime-checks.json').unlink(missing_ok=True)
modes=['nova-0','nova-3','super-0','super-3','flame-0','flame-3','intent-0','intent-1','flank','pincer','choices','build']
try:
 time.sleep(.6)
 for lang,q,biome in [('ru','high','forest'),('en','low','crypt'),('ru','high','storm'),('en','low','storm')]:
  for mode in (['flank','pincer'] if biome=='storm' else modes):
   prefix='storm-' if biome=='storm' else ''
   with tempfile.TemporaryDirectory(prefix='ember-resonance-') as root:
    profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
    env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME=biome,EMBERFIELD_SMOKE_RESONANCE=mode)
    log=R/f'artifacts/v30/runtime-{prefix}{mode}-{lang}.log'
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
      # Confirm that the actual start fixture ran, rather than trusting a fixed
      # number of menu keypresses that could be lost during software-GPU startup.
      for attempt in range(30):
       if 'EMBERFIELD_SMOKE_RESONANCE_READY:'+mode in log.read_text():break
       x('key','Return');time.sleep(1.0)
      else:raise RuntimeError('did not reach prepared run: '+mode+'/'+lang)
      time.sleep(1.0)
      if mode!='choices':
       nav=Path(root)/'navigation.png';subprocess.run(['import','-window',wid,str(nav)],env=e,check=True,timeout=45)
       im=Image.open(nav).convert('RGB');assert im.size==(1280,720)
       rgb=im.crop((40,105,290,135)).tobytes();assert sum(rgb[i:i+3]==bytes((191,51,82)) for i in range(0,len(rgb),3))>200,'not actual playing HUD'
      if mode=='build':x('key','b');time.sleep(.5)
      for size in [(1280,720),(960,540)]:
       x('windowsize','--sync',wid,*size);time.sleep(.65)
       name=f'resonance-{prefix}{mode}-{lang}-{size[0]}.png';p=O/name
       subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
       im=Image.open(p);assert im.size==size and len(im.convert('RGB').getcolors(im.width*im.height))>(32 if mode in ['choices','build'] else 100)
       records.append(dict(file=name,size=list(size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),mode=mode,screen='choosing' if mode=='choices' else 'build' if mode=='build' else 'playing',language=lang,quality=q,reduced_flashes=q=='low',biome=biome))
     finally:
      game.terminate()
      try:game.wait(timeout=10)
      except subprocess.TimeoutExpired:game.kill();game.wait()
    text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==56
 for lang in ['ru','en']:
  for a,b in [('nova-0','nova-3'),('nova-0','super-0'),('flame-0','flame-3'),('intent-0','intent-1'),('flank','pincer'),('choices','build')]:
   assert Image.open(O/f'resonance-{a}-{lang}-1280.png').tobytes()!=Image.open(O/f'resonance-{b}-{lang}-1280.png').tobytes(),(lang,a,b)
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.30.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v30/compiled-inputs.json').read_bytes()).hexdigest(),source='Actual held Linux windows:12contexts x2languages/quality/reduced-mode x2resolutions plus8Stormvertical-incursion frames. Injected nova/zone ages and enemy windups; real production sprite/pose/UI rendering. Warning fixtures at90%/20%remaining. Incursion times set to their actual biome-specific flank/pincer schedules. Choosing uses3prepared pulse upgrades. Build is entered with actualBkey after validating playingHUD. Not naturally earned combat or Android/performance evidence.',physical_android_tested=False,fixture_ready_log_verified=True,checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS56actual Linux resonance/intent/incursion/build/choice windows; visual review required')
finally:xvfb.terminate();xvfb.wait()
