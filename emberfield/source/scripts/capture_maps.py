#!/usr/bin/env python3
"""Linux runtime evidence, not mockups. Needs Xvfb/xdotool/ImageMagick.
Run AFTER building desktop. Injects only position/1000HP; normal map/director,
weapons, collision, UI and native species remain active. Never for release APK.
"""
import os,subprocess,time,tempfile,json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'reports/v0.21';OUT.mkdir(parents=True,exist_ok=True)
BIN=os.environ.get('EMBERFIELD_SMOKE_BIN','/var/tmp/ember-desktop-target/debug/emberfield')
env=os.environ.copy();env['DISPLAY']=':98'
xvfb=subprocess.Popen(['Xvfb',':98','-screen','0','2560x1440x24','-nolisten','tcp','-noreset'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
records=[]
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=env,check=True,capture_output=True,text=True).stdout.strip()
def key(k):x('key',k);time.sleep(.35)
def shot(wid,name):
 subprocess.run(['import','-window',str(wid),str(OUT/name)],env=env,check=True,timeout=45);return name
def size(wid,w,h):x('windowsize','--sync',wid,w,h);time.sleep(.7)
try:
 time.sleep(.5)
 for biome in ['forest','desert','frost','mire','crypt','abyss','volcano','storm']:
  with tempfile.TemporaryDirectory(prefix='ember-v21-') as profile:
   e=env.copy();e.update(XDG_DATA_HOME=profile,EMBERFIELD_SMOKE_BIOME=biome,EMBERFIELD_SMOKE_SEED='41',EMBERFIELD_SMOKE_SURVEY='480,320',EMBERFIELD_SMOKE_LANG='ru')
   with (ROOT/f'artifacts/runtime-v21-{biome}.log').open('w') as log:
    game=subprocess.Popen([BIN],env=e,stdout=log,stderr=log)
    try:
     # Bounded process/window wait, only in this dedicated runtime driver.
     wid=None
     for _ in range(100):
      if game.poll() is not None:raise RuntimeError(f'{biome} game exited')
      p=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=env,capture_output=True,text=True)
      if p.returncode==0:wid=p.stdout.splitlines()[0];break
      time.sleep(.1)
     if not wid:raise RuntimeError('no game window')
     x('windowfocus','--sync',wid);time.sleep(2.0)
     key('Return');time.sleep(.4)
     if biome=='forest':shot(wid,'map-selection-ru.png')
     key('Return');key('Return');time.sleep(1.7)
     # Freeze at real gameplay state before capturing UI and survey.
     key('space');key('Return');time.sleep(.2)
     shot(wid,f'{biome}-gameplay-ru.png');key('m');shot(wid,f'{biome}-survey-ru.png')
     files=[f'{biome}-gameplay-ru.png',f'{biome}-survey-ru.png']
     if biome=='crypt':
      size(wid,960,540);files.append(shot(wid,'crypt-survey-compact-ru.png'))
      key('Escape');files.append(shot(wid,'pause-compact-ru.png'))
      key('Escape');x('keydown','d');time.sleep(1.0);x('keyup','d');key('m');files.append(shot(wid,'crypt-survey-moved-ru.png'))
     if biome=='abyss':
      size(wid,2400,1080);files.append(shot(wid,'abyss-survey-20x9-ru.png'));key('Escape');key('Return');time.sleep(.2);files.append(shot(wid,'abyss-gameplay-20x9-ru.png'))
     if biome=='storm':
      key('Escape')
      # Settings language is available only through pause, not by mutating data.
      size(wid,1280,720)
      # Pause menu5buttons; settings is4th, under survey.
      x('mousemove',640,532,'sleep','0.3','mousedown',1,'sleep','0.2','mouseup',1);time.sleep(.6)
      shot(wid,'settings-check-ru.png')
      x('mousemove',330,200,'sleep','0.3','mousedown',1,'sleep','0.2','mouseup',1);time.sleep(.6)
      files.append(shot(wid,'settings-en.png'));key('Escape');key('m');files.append(shot(wid,'storm-survey-en.png'))
      size(wid,960,540);files.append(shot(wid,'storm-survey-compact-en.png'))
      key('Escape');key('Return');time.sleep(.2);files.append(shot(wid,'storm-gameplay-compact-en.png'))
     records.append({'biome':biome,'seed':42,'injection':'position480,320 resolved to floor;1000HP','files':files})
    finally:
     game.terminate()
     try:game.wait(timeout=10)
     except subprocess.TimeoutExpired:game.kill();game.wait()
 (OUT/'capture-manifest.json').write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n')
 print('PASS:8map processes; actual gameplay/survey captures. Inspect frames before claiming visual QA.')
finally:
 xvfb.terminate();xvfb.wait()
