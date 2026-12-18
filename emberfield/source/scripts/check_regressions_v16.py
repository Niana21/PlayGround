#!/usr/bin/env python3
"""Small extracted-function regression harness. Not a full old-game build or a playtest."""
from pathlib import Path
from zipfile import ZipFile
import subprocess,os,json,hashlib
R=Path(__file__).resolve().parents[1]
with ZipFile(R.parent/'EMBERFIELD-0.15.0-source.zip') as z:old=z.read('emberfield/crates/game/src/rendering.rs').decode()
new=(R/'crates/game/src/rendering.rs').read_text()
def function(s,name):
 a=s.index('fn '+name+'(');b=s.index('{',a);depth=1;i=b+1
 while depth:
  if s[i]=='{':depth+=1
  elif s[i]=='}':depth-=1
  i+=1
 return s[a:i]
prefix='''#[derive(Clone,Copy)]struct V2{x:f32,y:f32}
impl V2{fn new(x:f32,y:f32)->Self{Self{x,y}}}
impl std::ops::Add for V2{type Output=Self;fn add(self,b:Self)->Self{Self::new(self.x+b.x,self.y+b.y)}}
impl std::ops::Sub for V2{type Output=Self;fn sub(self,b:Self)->Self{Self::new(self.x-b.x,self.y-b.y)}}
type Vec2=V2;
mod emberfield_sim{use super::V2;pub struct DamageNumber{pub id:u64,pub pos:V2,pub age:f32,pub player:bool,pub critical:bool}}
'''
test='''fn main(){let n=[emberfield_sim::DamageNumber{id:1,pos:V2::new(0.0,0.0),age:0.0,player:true,critical:false},emberfield_sim::DamageNumber{id:2,pos:V2::new(0.0,0.0),age:0.0,player:false,critical:false}];let ids:Vec<_>=visible_damage_numbers(&n,V2::new(0.0,0.0),Vec2::new(100.0,100.0),1).map(|(n,_)|n.id).collect();assert_eq!(ids,vec![1],"hero damage must survive a one-label crowd budget");}'''
records=[]
for label,source,expected in [('before',old,False),('after',new,True)]:
 p=Path('/var/tmp/extracted-'+label+'-v16.rs');p.write_text(prefix+function(source,'visible_damage_numbers')+test)
 out=p.with_suffix('');subprocess.run(['rustc','--crate-name','feedback_regression',str(p),'-o',str(out)],check=True)
 r=subprocess.run([str(out)],capture_output=True,text=True);assert (r.returncode==0)==expected
 (R/f'artifacts/extracted-feedback-{label}-v16.log').write_text('Extracted visible_damage_numbers function; not full game build.\n'+r.stdout+r.stderr+f'\nexit={r.returncode}\n')
 records.append(dict(case=label,source_sha256=hashlib.sha256(source.encode()).hexdigest(),exit_code=r.returncode))
(R/'artifacts/feedback-regression-v16.json').write_text(json.dumps(records,indent=2)+'\n');print('PASS: delivered0.15function fails new hero-feedback assertion;current0.16function passes')
