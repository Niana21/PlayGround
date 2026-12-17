#!/usr/bin/env python3
"""Actual Linux windows: real combat ledger from explicitly boosted/speed-zero
fixtures, guarded navigation, Results return and pointer rerolls. Not phone FPS,
natural earned equipment or human balance playtesting.
"""
from pathlib import Path
import os,subprocess,tempfile,time,json,hashlib
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'reports/v0.22';O.mkdir(parents=True,exist_ok=True)
e=os.environ.copy();e['DISPLAY']=':94';binary=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
xvfb=subprocess.Popen(['Xvfb',':94','-screen','0','1600x1000x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
def click(wid,xx,yy):
 x('mousemove','--window',wid,xx,yy);time.sleep(.2);x('mousedown',1);time.sleep(.15);x('mouseup',1);time.sleep(.6)
records=[]
def shot(game,wid,name,stats=False,**meta):
 assert game.poll() is None
 p=O/name
 for attempt in range(4):
  subprocess.run(['import','-window',wid,str(p)],env=e,check=True,timeout=45)
  if not stats:break
  im=Image.open(p).convert('RGB');w,h=im.size
  area=im.crop((int(w*.02),int(h*.89),int(w*.30),int(h*.97)))
  cyan=sum(abs(r-87)<6 and abs(g-224)<6 and abs(b-212)<6 for r,g,b in area.getdata())
  if cyan>1000*(w/1280)**2:
   meta['footer_pixels']=cyan;meta['resize_settle_retries']=attempt;break
  time.sleep(1.2)
 else:raise AssertionError((name,'stats footer clipped or old-size frame',cyan))
 records.append(dict(file=name,size=list(Image.open(p).size),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),**meta))
try:
 time.sleep(.6)
 modes=[('stats',m,l) for l in ['ru','en'] for m in ['mixed','empty','large','late','results']]+[('reroll',m,l) for l in ['ru','en'] for m in ['viable','exhausted']]
 for group,mode,lang in modes:
  if os.environ.get('EMBERFIELD_STATS_ONLY') and '-'.join([group,mode,lang]) != os.environ['EMBERFIELD_STATS_ONLY']:continue
  with tempfile.TemporaryDirectory(prefix='ember-quality-v22-') as root:
   profile=Path(root)/'emberfield/profile.json';profile.parent.mkdir();profile.write_text(json.dumps(dict(version=4,best_seconds=0,total_kills=0,runs=0,quality='balanced',low_fx=False,language=lang,reduced_flashes=True,screen_shake=False)))
   env=e.copy();env.update(XDG_DATA_HOME=root,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_BIOME='forest')
   env['EMBERFIELD_SMOKE_'+group.upper()]=mode
   log=R/f'artifacts/runtime-stats-v22-{group}-{mode}-{lang}.log'
   with log.open('w') as f:
    game=subprocess.Popen([binary],env=env,stdout=f,stderr=f)
    try:
     for _ in range(150):
      if game.poll() is not None:raise RuntimeError(log.read_text())
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     else:raise RuntimeError('no window')
     x('windowfocus','--sync',wid);time.sleep(3)
     x('key','Return');time.sleep(1);x('key','Return');time.sleep(1)
     if group=='stats':x('key','7');time.sleep(.3)
     x('key','Return');time.sleep(1.2)
     name=f'{group}-{mode}-{lang}'
     if group=='stats':
      if mode!='results':x('key','b');time.sleep(.6)
      shot(game,wid,name+'-entry.png',mode=mode,language=lang,screen='Results' if mode=='results' else 'Build')
      if mode=='mixed' and lang=='ru':click(wid,900,665)
      else:x('key','i');time.sleep(.6)
      shot(game,wid,name+'.png',stats=True,mode=mode,language=lang,screen='RunStats')
      if mode=='late' and lang=='ru':click(wid,550,665)
      else:x('key','t');time.sleep(.6)
      shot(game,wid,name+'-owned.png',stats=True,mode=mode,language=lang,screen='Equipment-time DPS')
      x('windowsize','--sync',wid,960,540);time.sleep(1.5)
      shot(game,wid,name+'-owned-compact.png',stats=True,mode=mode,language=lang,screen='Equipment-time DPS')
      x('key','t');time.sleep(.6)
      shot(game,wid,name+'-compact.png',stats=True,mode=mode,language=lang,screen='RunStats')
      x('key','Escape');time.sleep(.6)
      shot(game,wid,name+'-return.png',mode=mode,language=lang,screen='Results' if mode=='results' else 'Build')
     else:
      shot(game,wid,name+'-before.png',mode=mode,language=lang,screen='Choosing')
      if mode=='viable':
       # The sole tools button is centered; inspect before/after item set + charge.
       click(wid,640,535)
       shot(game,wid,name+'-after.png',mode=mode,language=lang,screen='Choosing pointer reroll; inspect')
      x('windowsize','--sync',wid,960,540);time.sleep(1.5)
      shot(game,wid,name+'-compact.png',mode=mode,language=lang,screen='Choosing')
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
   text=log.read_text();assert '0.22.0' in text and all(t not in text for t in ['panicked','ERROR','Profile error:']),text
 (O/'stats-runtime-checks.json').write_text(json.dumps(dict(version='0.22.0',physical_android_tested=False,source='Actual Linux windows. mixed/results:24actors seeded around player, weapon ranks3, crit0.15, HP10000, actors speed0/HP10or8000/attackclock10000, initial bomb and dash then180real fixed ticks; no direct ledger injection. Vanguard selected by actual key7 in Vows. results:shortened finish time, normal result transition. late:Flame3 onlyafter90of180ticks,otherweaponspresentfromstart;realclock andcombat. large:explicit display-only ledger values123456789x(index+1)/9876543hits/123456+kills,not earned. empty:no combat injection except HP. reroll:explicit4or3-item pool and Choosing, real reroll action. Not natural progression or phone performance.',checked=records),ensure_ascii=False,indent=2)+'\n')
 print('PASS',len(records),'actual stats/return/reroll frames; manual pointer/table verification required')
finally:xvfb.terminate();xvfb.wait()
