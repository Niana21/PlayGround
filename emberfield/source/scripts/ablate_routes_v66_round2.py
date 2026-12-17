#!/usr/bin/env python3
"""Temporary source ablations; always restore candidate bytes. Never release a trial."""
from pathlib import Path
from zipfile import ZipFile
import subprocess,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v66/ablations2';A.mkdir(parents=True,exist_ok=True)
paths=['crates/sim/src/cave_creatures.rs','crates/sim/src/cave_ecology.rs','crates/sim/src/cave.rs']
original={n:(R/n).read_bytes()for n in paths}
with ZipFile(R.parent/'EMBERFIELD-0.65.0-code-and-apk.zip')as z:baseline={n:z.read('source/'+n)for n in paths}
example=R/'crates/sim/examples/ablation_route66.rs'
s=(R/'crates/sim/examples/seam_explore65.rs').read_text()
a=s.index('    let cases = [');b=s.index('    for (seed, index, right)',a)
s=s[:a]+'    let cases = [(2,0,false),(42,0,true)];\n'+s[b:]
assert not example.exists();example.write_text(s)
results=[]
try:
 for mode in ['baseline_all','only_sight','only_backoff','only_memory']:
  for n,data in original.items():(R/n).write_bytes(data)
  if mode in ['baseline_all','only_sight','only_backoff']:(R/paths[0]).write_bytes(baseline[paths[0]])
  if mode in ['baseline_all','only_sight','only_memory']:(R/paths[1]).write_bytes(baseline[paths[1]])
  if mode in ['baseline_all','only_backoff','only_memory']:
   p=R/paths[2];text=p.read_text();assert text.count('sight::clear(&self.field, foe.pos, self.pos)')==3
   p.write_text(text.replace('sight::clear(&self.field, foe.pos, self.pos)','self.field.line_clear(foe.pos, self.pos)'))
  output=A/(mode+'.json')
  with(A/(mode+'.log')).open('w')as log:
   p=subprocess.run(['cargo','run','--offline','--locked','--release','-p','emberfield-sim','--example','ablation_route66','--',str(output)],cwd=R,stdout=log,stderr=log)
  j=json.loads(output.read_text())if output.exists()else{}
  row=dict(mode=mode,exit_code=p.returncode,successful_seeds=[a['seed']for a in j.get('all_attempts',[])if a['passed']],all_attempts=j.get('all_attempts',[]))
  results.append(row);(A/'summary.json').write_text(json.dumps(results,indent=2)+'\n');print(mode,row['successful_seeds'],flush=True)
finally:
 for n,data in original.items():(R/n).write_bytes(data)
 example.unlink(missing_ok=True)
 assert all((R/n).read_bytes()==data for n,data in original.items())
 print('CANDIDATE_SOURCE_RESTORED',flush=True)
