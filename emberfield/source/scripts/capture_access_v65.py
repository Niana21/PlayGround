#!/usr/bin/env python3
"""Real Linux client + actual keyboard/mouse. Prepared native-floor arrival,
not surface arrival; no gameplay edits after preparation. Failures not hidden.
"""
from pathlib import Path
from PIL import Image
import os,subprocess,time,re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v65';D=R/'reports/v0.65-world';B=Path('/var/tmp/ember-v33-target/debug/emberfield');frames=[];checks=[]
for seed,index,right in [(0,1,False),(42,0,True)]:
 e=os.environ.copy()
 for k in list(e):
  if k.startswith('EMBERFIELD_'):e.pop(k)
 e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',LP_NUM_THREADS='2',MESA_SHADER_CACHE_DISABLE='true',EMBERFIELD_WORLD_SEED=str(seed),EMBERFIELD_ACCESS_LAB65=str(index),EMBERFIELD_TOUCH_PREVIEW='1',EMBERFIELD_UI_AUDIT='1')
 if right:e['EMBERFIELD_ACCESS_RIGHT65']='1'
 log=A/f'runtime-access-{seed}.log';held=set();samples=[]
 def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
 def rows():return [json.loads(s)for s in re.findall(r'ACCESS65_AUDIT (.+)\n',log.read_text())]
 def wait(test,seconds=40):
  end=time.monotonic()+seconds
  while time.monotonic()<end:
   rr=rows()
   if rr and test(rr[-1]):return rr[-1]
   if p.poll()is not None:raise RuntimeError(log.read_text()[-3000:])
   time.sleep(.015)
  raise AssertionError(log.read_text()[-3000:])
 def key(k,on):
  if on and k not in held:x('keydown',k);held.add(k)
  if not on and k in held:x('keyup',k);held.remove(k)
 def release():
  for k in ['a','d','space']:key(k,False)
  x('mouseup',1)
 def shot(label):
  release();time.sleep(.4);path=D/f'access-{seed}-{label}.png';subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=20);im=Image.open(path).convert('RGB');assert len(im.crop((300,180,1200,700)).getcolors(1000000))>100,'blankterrain'
  r=rows()[-1];samples.append(r);frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=list(im.size),sample=r,source='Actual Linux client. Prepared native rock landing; enemies/flora suppressed, natural terrain/stock stats/resources. Real keyboard/mouse after preparation; not natural surface arrival, Android or FPS.'))
 with log.open('w')as output:
  x('keyup','a','d','space','Return','Escape');x('mouseup',1);p=subprocess.Popen([str(B)],cwd=R,env=e,stdout=output,stderr=output)
  try:
   for _ in range(300):
    q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
    if q.returncode==0:wid=q.stdout.splitlines()[-1];break
    if p.poll()is not None:raise RuntimeError(log.read_text()[-3000:])
    time.sleep(.1)
   else:raise RuntimeError('no window')
   x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);wait(lambda r:r['menu']);time.sleep(2.5);x('key','Return');r=wait(lambda r:r['grounded']and r['fuel']>96);assert not r['corridor_clear'];shot('home-before')
   phase=1;recharge=False;opened=False;arrived=False;returned=False;last=-1;end=time.monotonic()+180
   while time.monotonic()<end:
    r=rows()[-1]
    if r['tick']==last:time.sleep(.012);continue
    last=r['tick'];sx,sy,sw,_=r['rect'];px,py=r['hero'];vx,vy=r['vel'];hx,hy=r['home'];ax,ay=r['away'];fuel=r['fuel']
    if r['corridor_clear']and not opened:opened=True;phase=2;shot('corridor-open');continue
    if phase==3 and r['grounded']and fuel>96 and (px-ax)**2+(py-ay)**2<9:arrived=True;phase=4;shot('away-refilled');continue
    if phase==5 and r['grounded']and fuel>96 and (px-hx)**2+(py-hy)**2<9:returned=True;shot('home-returned');break
    towards_right=(not right)if phase<4 else right
    fx=sx+sw+4 if towards_right else sx-4
    crossed=px>=fx if towards_right else px<=fx
    if phase==2 and crossed:phase=3
    if phase==4 and crossed:phase=5
    if fuel<24:recharge=True
    if r['grounded']and fuel>96:recharge=False
    if phase==1:tx,ty=(hx,hy)if recharge else((sx+sw+7 if right else sx-7),sy)
    elif phase in [2,4]:tx,ty=fx,sy
    elif phase==3:tx,ty=ax,ay
    else:tx,ty=hx,hy
    dx=tx-px
    if phase in [2,4]and abs(py-sy)>2:dx=0
    landing=(phase in [3,5]or phase==1 and recharge)and abs(px-tx)<2 and py<ty+1
    thrust=not recharge and not landing and py+vy*.1>ty-.3
    # Digital keys, not direct state writes. Brake early near staging/corridor.
    effective=dx-vx*.055
    key('d',effective>1.0);key('a',effective< -1.0);key('space',thrust)
    if phase==1 and not recharge:
     sweep=((r['tick']//7)%5)*4-8;face=sx-1 if right else sx+sw+1
     mx=(face-round(r['camera'][0])+192)*4;my=(sy+sweep-round(r['camera'][1])+108)*4
     x('mousemove','--window',wid,round(mx),round(my));x('mousedown',1)
    else:x('mouseup',1)
    if r['hp']<=0 or r['tick']>3000:break
   release();checks.append(dict(seed=seed,index=index,start_right=right,prepared_arrival=True,opened=opened,away_landed_and_refilled=arrived,home_returned_and_refilled=returned,real_keyboard_and_mouse=True,end=rows()[-1]));assert returned,checks[-1]
  finally:
   x('keyup','a','d','space','Return','Escape');x('mouseup',1);p.terminate()
   try:p.wait(timeout=10)
   except subprocess.TimeoutExpired:p.kill();p.wait()
 assert 'panicked'not in log.read_text()and'ERROR'not in log.read_text()
(D/'access-checks.json').write_text(json.dumps(dict(version='0.65.0',binary_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),frames=frames,checks=checks,prepared_native_floor_arrival=True,real_keyboard_and_mouse=True,physical_android_tested=False,minimum_120fps_verified=False),indent=2)+'\n');print('PASS65 realclient',len(frames),'frames',len(checks),'roundtrips')
