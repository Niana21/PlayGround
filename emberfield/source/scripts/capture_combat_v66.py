#!/usr/bin/env python3
"""Real client/normal enemy stats, explicitly prepared finite contact scenes."""
from pathlib import Path
from PIL import Image
import subprocess,os,time,re,json,hashlib,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v66';D=R/'reports/v0.66-cover';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
for mode in (['dry','oil','wet','guard','wash'] if '--include-wash' in sys.argv else ['dry','oil','wet','guard']):
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',XDG_CACHE_HOME='/var/tmp/ember-v66-cache',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_COMBAT_LAB60=mode)
 log=A/f'runtime-material-combat-{mode}.log'
 def x(*args):return subprocess.run(['xdotool',*map(str,args)],env=e,check=True,capture_output=True,text=True,timeout=20).stdout.strip()
 def rows():
  out=[]
  for s in re.findall(r'COMBAT_AUDIT60 (.+)',log.read_text()):
   try:out.append(json.loads(s))
   except json.JSONDecodeError:pass
  return out
 def wait(predicate,limit=50):
  end=time.monotonic()+limit
  while time.monotonic()<end:
   r=rows()
   if r and predicate(r[-1]):return r[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-3000:])
   time.sleep(.015)
  raise AssertionError(log.read_text()[-5000:])
 def ticks(n):t=rows()[-1]['tick'];return wait(lambda r:r['tick']>=t+n)
 def foe(r):return r['foes'][0]if r['foes']else None
 def shot(name):
  x('key','Escape');time.sleep(.4) # Freeze actual state for software-GPU presentation; not FPS.
  time.sleep(.28);path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30);frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),mode=mode,sample=rows()[-1],source='Actual Linux client; prepared finite arena, normal enemy health/speed/cooldown/AI; real mouse/keys after start; wash vessel prepared by finite reservoir transfer; NOT natural combat or physical Android; paused presentation,768x432softwareGPUwindow.'));x('key','Escape')
 with log.open('w')as f:
  x('keyup','a','d','space','Return','Escape');x('mouseup',1);p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=f,stderr=f)
  try:
   for _ in range(900):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text())
    time.sleep(.1)
   else:raise RuntimeError('window timeout')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,768,432);time.sleep(1.3);x('key','Return');wait(lambda r:r['tick']>=3)
   if mode=='wash':
    for _ in range(12):
     r=rows()[-1];dx=foe(r)['pos'][0]-12-r['hero'][0]
     if abs(dx)<2.9:break
     k='d' if dx>0 else 'a'
     x('keydown',k,'sleep','0.06','keyup',k);ticks(4)
    r=rows()[-1];assert abs(r['hero'][0]+12-foe(r)['pos'][0])<3,r
   shot(mode+'-before-ember')
   before=rows()[-1];hp=foe(before)['hp'];x('key','2');x('mousemove','--window',wid,550,236);ticks(2);x('mousedown',1,'sleep','0.10','mouseup',1)
   hit=wait(lambda r:bool(r['foes'])and foe(r)['hp']<hp-6.)
   if mode in ['dry','oil','wash']:assert foe(hit)['burning']>0,hit
   if mode in ['wet','guard']:assert foe(hit)['burning']==0,hit
   if mode=='wash':x('key','f')
   shot(mode+'-after-actual-ember')
   if mode=='wash':
    assert hit['flask']>40
    x('mousedown',1)
    washed=wait(lambda r:bool(r['foes'])and foe(r)['wet']>.2 and foe(r)['burning']==0);x('mouseup',1);assert washed['flask']<hit['flask'];shot('wash-water-stops-burning')
    ticks(12);shot('wash-oil-removal-and-recovery')
    checks.append(dict(mode=mode,real_flask_extinguished=True,water_initial_total=500,flask_before=hit['flask'],flask_after=washed['flask'],enemy_hp_after=foe(washed)['hp']))
   else:
    target=hit['tick']+120;r=wait(lambda r:r['tick']>=target);shot(mode+'-four-seconds-later')
    if mode=='dry':assert r['foes']and foe(r)['burning']==0 and foe(r)['hp']>0
    if mode=='oil':assert not r['foes'],r
    if mode=='guard':assert all(q['burning']==0 for row in rows()for q in row['foes'])
    checks.append(dict(mode=mode,hp_before_hit=hp,after_four_seconds=r['foes'],gold=r['gold']))
  finally:
   x('keyup','a','d','space','Return','Escape');x('mouseup',1);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 rr=rows();assert len(rr)>15
 total=500 if mode=='wash'else 45 if mode=='wet'else 0
 assert all(r['water']+r['steam']+r['flask']==total for r in rr),(mode,total)
 ui=[json.loads(s)for s in re.findall(r'UI_LAYOUT_AUDIT (.+)',log.read_text())];assert all(j['meter_top']>=j['hud_bottom']+3 for j in ui if j.get('hud_bottom',0)>10),ui[-2:]
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
 # No shot can be initiated during sustained burning after incoming Ember.
 burning_rows=[r for r in rr if r['foes']and foe(r)['burning']>0]
 assert all(foe(r)['warning']==0 for r in burning_rows)
(D/'combat-material-checks.json').write_text(json.dumps(dict(version='0.66.0',frames=frames,checks=checks,binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),prepared_scenes=True,normal_enemy_stats_and_timers=True,real_keyboard_mouse=True,water_equivalent_all_recorded_samples_conserved=True,physical_android_tested=False,minimum_120fps_verified=False),ensure_ascii=False,indent=2)+'\n')
print('PASS actualclient accepted modes', [c['mode'] for c in checks], 'normalenemystats;frames',len(frames))
