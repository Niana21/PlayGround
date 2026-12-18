"""Real renderer + real timed bomb update, artificial paired blast laboratory."""
from pathlib import Path
import os,subprocess,time,json,re,hashlib
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.41-ecology';A=R/'artifacts/v41'
e=os.environ.copy();e.update(DISPLAY=':95',LD_LIBRARY_PATH='/var/tmp/ember-linux-libs/usr/lib/x86_64-linux-gnu',WGPU_BACKEND='vulkan',EMBERFIELD_WORLD_SEED='41',EMBERFIELD_BLAST_LAB='1',EMBERFIELD_UI_AUDIT='1',EMBERFIELD_TOUCH_PREVIEW='1')
log=A/'runtime-blast-lab.log';frames=[];states=[]
def x(*a):return subprocess.run(['xdotool',*map(str,a)],env=e,capture_output=True,text=True,check=True,timeout=15).stdout.strip()
def latest():
 rows=re.findall('BLAST_AUDIT (.+)',log.read_text());return dict(re.findall(r'(\w+)=([\w.]+)',rows[-1]))if rows else {}
def escape(flush):
 x('keydown','Escape');time.sleep(.06);x('keyup','Escape')
 if flush:time.sleep(.65)
with log.open('w')as f:
 p=subprocess.Popen(['/var/tmp/ember-v33-target/debug/emberfield'],cwd=R,env=e,stdout=f,stderr=f)
 try:
  end=time.monotonic()+30
  while time.monotonic()<end:
   q=subprocess.run(['xdotool','search','--name','EMBERFIELD'],env=e,capture_output=True,text=True)
   if q.returncode==0:wid=q.stdout.splitlines()[-1];break
   assert p.poll()is None;time.sleep(.1)
  else:raise RuntimeError('No window')
  x('windowfocus','--sync',wid);x('windowsize','--sync',wid,1536,864);time.sleep(2)
  x('keydown','Return');time.sleep(.06);x('keyup','Return')
  for index,(name,predicate)in enumerate([
   ('blast-before',lambda s:int(s.get('tick','0'))>=1),
   ('blast-left-shield',lambda s:s.get('shots')=='1' and int(s.get('cues','0'))>0),
   ('blast-right-crater',lambda s:s.get('shots')=='0' and int(s.get('cues','0'))>0),
   ('blast-aftermath',lambda s:int(s.get('tick','0'))>=90)]):
   end=time.monotonic()+30
   while not predicate(latest()):
    assert p.poll()is None and time.monotonic()<end,(name,latest());time.sleep(.01)
   if index in (1,2):
    target=int(latest()['tick'])+4
    while int(latest().get('tick','0'))<target:
     assert p.poll()is None and time.monotonic()<end;time.sleep(.01)
   escape(True);state=latest();states.append(dict(frame=name,state=state));path=D/(name+'.png')
   subprocess.run(['import','-window',wid,str(path)],env=e,check=True,timeout=30)
   frames.append(dict(file=str(path.relative_to(R)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),size=[1536,864],source='Actual Linux renderer in artificial paired-bomb lab; timed Shot fuse goes through ordinary simulation, pause flushes render queue. Menu covers right area; not Android or natural progression.'))
   if index!=3:escape(False)
 finally:
  p.terminate()
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:p.kill();p.wait()
assert 'panicked'not in log.read_text()and 'ERROR'not in log.read_text()
assert all(row['state']['shield']=='Bedrock'for row in states)
assert states[0]['state']['shots']=='2'and states[0]['state']['rock']=='Rock'
assert states[1]['state']['shots']=='1'and int(states[1]['state']['cues'])>0
assert states[2]['state']['shots']=='0'and states[2]['state']['rock']=='Air'
assert all(float(row['state']['hp'])==100. for row in states)
(D/'blast-checks.json').write_text(json.dumps(dict(version='0.41.0',frames=frames,states=states,real_timed_fuse=True,bedrock_survived=True,rock_face_destroyed=True,prepared_artificial_lab=True,physical_android_tested=False,limits='Paused screenshot queue, actual logged tick recorded; right panel can cover crater. No physical Android or pressure-solver claim.'),ensure_ascii=False,indent=2)+'\n')
print('PASS4 real paired-bomb frames; timed fuses/Bedrock shield/Rock face; artificial scene')
