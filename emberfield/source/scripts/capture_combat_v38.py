#!/usr/bin/env python3
"""Actual client combat, mouse-driven; artificial arena explicitly labelled."""
from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.38-materials';A=R/'artifacts/v38';frames=[];checks=[]
for name in ['danger','duel']:
 e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_COMBAT_INSPECT='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
 log=A/f'runtime-combat-{name}.log'
 def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
 def latest():
  lines=re.findall(r'COMBAT_AUDIT (.+)',log.read_text());return lines[-1] if lines else ''
 def until(predicate):
  end=time.monotonic()+10
  while time.monotonic()<end:
   row=latest()
   if predicate(row):return row
   if p.poll() is not None:raise RuntimeError(log.read_text())
   time.sleep(.015)
  raise AssertionError((name,latest()))
 def shot(title):
  before=latest();x('keydown','Escape');time.sleep(.12);x('keyup','Escape');time.sleep(.65)
  layout=json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);assert any(n['action']=='Resume' for n in layout['nodes'])
  path=D/(title+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual Linux client, mouse-driven combat in desktop-only ARTIFICIAL cleared arena, seed41; paused immediately after observed event to flush software GPU frames; NOT natural progression/Android.'))
  checks.append(dict(frame=title,before=before,after=latest(),paused_to_flush_render_pipeline=True))
  x('keydown','Escape');time.sleep(.12);x('keyup','Escape');time.sleep(.10)
 def fire_once():
  x('mousemove','--window',wid,1100,472);time.sleep(.15);x('mousedown',1);time.sleep(.08);x('mouseup',1)
 with log.open('w') as f:
  p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(200):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    time.sleep(.1)
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2)
   layout=json.loads(re.findall('UI_LAYOUT_AUDIT (.+)',log.read_text())[-1]);n=next(n for n in layout['nodes'] if n['action']=='Start')
   x('mousemove','--window',wid,n['x'],n['y']);time.sleep(.15);x('mousedown',1);time.sleep(.20);x('mouseup',1);x('mousemove','--window',wid,1100,472)
   if name=='danger':
    until(lambda s:bool(re.search(r'warning=0\.[345]',s)));shot('combat-warning')
    until(lambda s:'hp=91 ' in s and 'Damage' in s);shot('combat-damage')
   else:
    fire_once();until(lambda s:'foehp=9 ' in s and 'Hit' in s);shot('combat-hit')
    fire_once();until(lambda s:'foes=0 ' in s);shot('combat-defeated')
  finally:
   p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked' not in log.read_text() and 'ERROR' not in log.read_text()
result=dict(version='0.38.0',frames=frames,checks=checks,warning_then_real_projectile_damage_verified=True,hit_then_defeat_verified=True,physical_android_tested=False,prepared_artificial_arena=True)
(D/'combat-checks.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('PASS4 actual combat frames; warning->damage and hit->defeat; artificial arena')
