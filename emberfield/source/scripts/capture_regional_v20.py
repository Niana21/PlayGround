#!/usr/bin/env python3
"""Real Linux windows, explicit fixture states, pointer planning and healing survey.
Not natural earned builds, AI pose reachability or a phone performance test.
"""
from pathlib import Path
import subprocess,os,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.20';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':94';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':94','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
records=[]
only=os.environ.get('EMBERFIELD_CAPTURE_ONLY')
if only and (O/'regional-runtime-checks.json').exists():
 records=json.loads((O/'regional-runtime-checks.json').read_text())['checked']
 records=[r for r in records if r.get('mode')!=only]
def shot(game,wid,name,**meta):
 assert game.poll() is None
 p=O/name
 for attempt in range(4):
  subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
  if meta.get('fixture')!='regional':break
  im=Image.open(p).convert('RGB');w,h=im.size
  count=sum(r>100 and r>g*1.5 and r>b*1.2 for r,g,b in im.crop((int(w*.02),int(h*.12),int(w*.25),int(h*.20))).getdata())
  if count>int(1000*(w/1280)**2):
   meta['verified_healthbar_pixels']=count
   meta['resize_settle_retries']=attempt
   break
  # Resize can precede Bevy's first newly-sized GPU frame under compiler load.
  # Retry rendering, never keyboard/menu actions or overwrite a semantic failure silently.
  time.sleep(1.2)
 else:raise AssertionError((name,'not settled gameplay HUD',count))
 records.append(dict(file=name,size=list(Image.open(p).size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
def click(wid,x1,y1):
 x('mousemove','--window',wid,x1,y1);time.sleep(.2);x('mousedown',1);time.sleep(.15);x('mouseup',1);time.sleep(.4)
try:
 time.sleep(.6)
 modes=[('regional',f'{group}:{pose}','en' if pose=='release' else 'ru') for group in ['rime-mire','reef-coil','boss-a','boss-b'] for pose in ['walk','windup','release']]+[('evolution','rank','ru'),('evolution','support','en'),('guide','healing','ru')]
 for group,mode,lang in modes:
  if only and mode!=only:continue
  with tempfile.TemporaryDirectory(prefix='ember-regional-v20-') as root:
   q='low' if mode.endswith('release') else 'high'
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality=q,low_fx=q=='low',language=lang,reduced_flashes=q=='low',screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   env['EMBERFIELD_SMOKE_'+group.upper()]=mode
   log=R/f'artifacts/runtime-regional-v20-{group}-{mode.replace(":","-")}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     wid=None
     for _ in range(150):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     assert wid;x('windowfocus','--sync',wid);time.sleep(3)
     for _ in range(3):x('key','Return');time.sleep(1.0)
     time.sleep(.6)
     if group=='evolution':
      x('key','b');time.sleep(.4)
      shot(game,wid,f'plan-initial-{lang}.png',fixture=group,mode=mode)
      # Positions are audited from actual captures, not treated as successful merely on click.
      click(wid,850,155)
      shot(game,wid,f'plan-pinned-{lang}.png',fixture=group,mode='pointer pin first recipe; inspect')
      x('windowsize','--sync',wid,960,540);time.sleep(1.5)
      shot(game,wid,f'plan-compact-{lang}.png',fixture=group,mode='first page pinned; inspect')
      click(wid,630,325)
      shot(game,wid,f'plan-page2-{lang}.png',fixture=group,mode='pointer next recipe page; inspect')
      click(wid,630,117)
      shot(game,wid,f'plan-replaced-{lang}.png',fixture=group,mode='pointer switch plan to Inferno; inspect')
      click(wid,630,117)
      shot(game,wid,f'plan-unpinned-{lang}.png',fixture=group,mode='pointer toggle plan off; inspect')
     elif group=='guide':
      shot(game,wid,'healing-guide-ru.png',fixture=group,mode='20HP/heal256east/chest384north')
      x('key','m');time.sleep(.4)
      shot(game,wid,'healing-survey-ru.png',fixture=group,mode='same target as HUD')
      x('windowsize','--sync',wid,960,540);time.sleep(1.5)
      shot(game,wid,'healing-survey-compact-ru.png',fixture=group,mode='compact local map')
     else:
      name=mode.replace(':','-')
      shot(game,wid,f'{name}-{lang}.png',fixture=group,mode=mode,quality=q,reduced_flashes=q=='low')
      x('windowsize','--sync',wid,960,540);time.sleep(1.5)
      shot(game,wid,f'{name}-compact-{lang}.png',fixture=group,mode=mode,quality=q,reduced_flashes=q=='low')
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert '0.20.0' in text and all(t not in text for t in ['panicked','ERROR','Profile error:']),text
 report=dict(version='0.20.0',physical_android_tested=False,source='Actual Linux windows; explicit render fixtures. Regional enemies:4/6/4/4 actors10000HP, outgoing player damage0, position480,320. walk:speed0 and attack_clock10000, animations live. windup/release:TimeStop10000 and injected windup0.3 or action_left0.16, not earned AI states. Evolution:injected ranks, real guarded pointer action. Healing:injected lowHP plus two real ground drops, normal guide/survey. Not phone FPS.',checked=records)
 (O/'regional-runtime-checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS',len(records),'actual Linux frames; inspect pointer/compact/map outcomes')
finally:xvfb.terminate();xvfb.wait()
