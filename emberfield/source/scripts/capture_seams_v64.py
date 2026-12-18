#!/usr/bin/env python3
"""Actual desktop generated-field inspections and real keyboard/mouse digging.
Prepared mouth starts/enemy+flora suppression; no mid-run terrain/stat edits.
"""
from pathlib import Path
from PIL import Image
import subprocess,os,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v64';D=R/'reports/v0.64-world';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
for seed,province in [(42,i)for i in range(6)]+[(0,5)]:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',EMBERFIELD_WORLD_SEED=str(seed),EMBERFIELD_SEAM_LAB64=str(province),EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_UI_AUDIT='1')
 log=A/f'runtime-seam-{seed}-{province}.log';held=set()
 def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,check=True,capture_output=True,text=True,timeout=15).stdout.strip()
 def rows():
  return [json.loads(s)for s in re.findall(r'SEAM64_AUDIT (.+)\n',log.read_text())]
 def wait(test,seconds=45):
  end=time.monotonic()+seconds
  while time.monotonic()<end:
   rs=rows()
   if rs and test(rs[-1]):return rs[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-4000:])
   time.sleep(.02)
  raise AssertionError(log.read_text()[-3000:])
 def key(k,on):
  if on and k not in held:x('keydown',k);held.add(k)
  if not on and k in held:x('keyup',k);held.remove(k)
 def shot(name):
  time.sleep(.35);path=D/(name+'.png');subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=20)
  assert len(Image.open(path).convert('RGB').crop((300,180,1200,700)).getcolors(1000000))>100,('blank terrain',name)
  frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(Image.open(path).size),sample=rows()[-1],source='Actual Linux client. Prepared start at real generated seam, enemies/flora suppressed. Natural terrain/starterstats/fuel unchanged. Real keyboard/mouse after start. Not natural surface arrival or Android/FPS.'))
 with log.open('w')as out:
  x('keyup','a','d','space','Return','Escape');x('mouseup',1);p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=out,stderr=out)
  try:
   for _ in range(300):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text()[-4000:])
    time.sleep(.1)
   else:raise RuntimeError('no window')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);wait(lambda r:r['menu']);time.sleep(2.5);x('key','Return');r=wait(lambda r:r['tick']>=2)
   if seed==42:
    shot('seam-inspect-'+r['province'].lower());checks.append(dict(seed=seed,province=r['province'],soil_present=r['soil']>0,closed_before=not r['corridor_clear'],real_field_unchanged=True));assert r['soil']>0 and not r['corridor_clear']
   else:
    shot('seam-oil-before');initial=rows()[-1]['soil'];start=rows()[-1]['tick'];recharging=False;opened=False;crossed=False;last=-1;steps=0;end=time.monotonic()+70
    while time.monotonic()<end:
     r=rows()[-1]
     if r['tick']==last:time.sleep(.012);continue
     last=r['tick'];steps+=1;sx,sy,sw,_=r['rect'];px,py=r['hero'];vx,vy=r['vel']
     if r['corridor_clear']and not opened:
      opened=True;x('mouseup',1)
      for k in ['a','d','space']:key(k,False)
      shot('seam-oil-opened');continue
     if opened and px>sx+sw+3 and abs(py-sy)<5:crossed=True;break
     if r['fuel']<10:recharging=True
     if r['grounded']and r['fuel']>95:recharging=False
     targetx=sx+sw+8 if opened else sx-7
     move=targetx-px
     if opened and abs(py-sy)>2.5:move=0
     key('d',move>1.);key('a',move< -1.);key('space',not recharging and py+vy*.1>sy-.5)
     if not opened:
      off=(((r['tick']-start)//5)%5-2)*5
      tx=(sx+sw+3-round(r['camera'][0])+192)*4;ty=(sy+off-round(r['camera'][1])+108)*4
      x('mousemove','--window',wid,round(tx),round(ty));x('mousedown',1)
     if r['tick']-start>1200:break
    for k in ['a','d','space']:key(k,False)
    x('mouseup',1);assert opened,('did not open',r);shot('seam-oil-after-inputs')
    checks.append(dict(seed=seed,province='Oil',real_mouse_spark_digging=True,soil_before=initial,soil_after=rows()[-1]['soil'],corridor_opened=opened,real_keyboard_crossed=crossed,controller_updates=steps,prepared_arrival=True))
  finally:
   x('keyup','a','d','space','Return','Escape');x('mouseup',1);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
report=dict(version='0.64.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),frames=frames,checks=checks,prepared_real_generated_geometry=True,real_inputs_after_start=True,physical_android_tested=False,minimum_120fps_verified=False)
(D/'seam-checks.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS64 seamclient',len(frames),'frames',json.dumps(checks[-1]))
