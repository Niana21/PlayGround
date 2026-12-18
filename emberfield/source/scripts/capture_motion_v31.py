#!/usr/bin/env python3
"""Actual realtime desktop input sequence, three heroes. No forced animation frame.
Start position/1000HP are prepared through existing SURVEY debug hook; simulation
runs normally, including collisions/attacks. Not a device/FPS/natural-progression test.
"""
from pathlib import Path
import os,subprocess,tempfile,time,json,hashlib
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.31-motion';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':95';binary='/var/tmp/ember-v27-target/debug/emberfield'
xvfb=subprocess.Popen(['Xvfb',':95','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*(['key','--delay','180',*map(str,a[1:])] if a and a[0]=='key' else list(map(str,a)))],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
(O/'runtime-checks.json').unlink(missing_ok=True)
try:
 time.sleep(.6)
 for hero in ['warden','seer','reaver']:
  with tempfile.TemporaryDirectory(prefix='ember-motion-') as root:
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality='high',low_fx=False,language='en',hero=hero,reduced_flashes=False,screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   log=R/f'artifacts/v31/runtime-motion-{hero}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    key=None
    try:
     for _ in range(240):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     else:raise RuntimeError('no window')
     x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1280,720);time.sleep(1.5)
     nav=Path(root)/'navigation.png'
     for attempt in range(30):
      subprocess.run(['import','-window',wid,str(nav)],env=e,check=True,timeout=45)
      im=Image.open(nav).convert('RGB');border=im.crop((40,105,290,135)).tobytes()
      if im.size==(1280,720) and sum(border[i:i+3]==bytes((191,51,82)) for i in range(0,len(border),3))>200:break
      x('key','Return');time.sleep(1.0)
     else:raise RuntimeError('not actual playing HUD: '+hero)
     frames=[]
     for sample,direction in enumerate(['w','w','a','a','s','s','d','d']):
      if key!=direction:
       if key:x('keyup',key)
       x('keydown',direction);key=direction
      time.sleep(.14)
      name=f'motion-{hero}-{sample}-en-1280.png';p=O/name
      subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
      im=Image.open(p).convert('RGB');assert im.size==(1280,720)
      frames.append(im)
      records.append(dict(file=name,size=[1280,720],sha256=hashlib.sha256(p.read_bytes()).hexdigest(),hero=hero,sample=sample,input=direction,language='en',quality='high',reduced_flashes=False,held=False))
     assert len({im.tobytes() for im in frames})==8,'renderer/input sequence did not advance'
     sheet=Image.new('RGB',(1040,520),'#26343d');d=ImageDraw.Draw(sheet)
     for j,im in enumerate(frames):
      xx=j%4*260;yy=j//4*260
      sheet.paste(im.crop((575,265,705,385)).resize((260,240),Image.Resampling.NEAREST),(xx,yy+20));d.text((xx+3,yy+3),f'{hero} / {j} / '+records[-8+j]['input'],fill='#d6d1b9')
     sheet.save(f'/var/tmp/v31-runtime-motion-{hero}.png')
    finally:
     if key:
      subprocess.run(['xdotool','keyup',key],env=e,capture_output=True,timeout=15)
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert not any(s in text for s in ['panicked','ERROR','Profile error:']),text
 assert len(records)==24
 (O/'runtime-checks.json').write_text(json.dumps(dict(version='0.31.0',binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),compiled_inputs_sha256=hashlib.sha256((R/'artifacts/v31/compiled-inputs.json').read_bytes()).hexdigest(),source='24actual realtime Linux screenshots,3heroes x8samples with actual W/W/A/A/S/S/D/D key input. Prepared start/1000HP via SURVEY, no held-state hook or forced frame/phase. Normal simulation/collisions/autocombat. Sampling intervals not timing benchmarks; not Android/natural progression.',physical_android_tested=False,checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS24actual realtime Linux input samples; inspect hero crops; not FPS/Android evidence')
finally:xvfb.terminate();xvfb.wait()
