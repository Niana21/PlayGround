#!/usr/bin/env python3
"""Run AFTER builds/captures stop. Reproduce baseline from frozen71 Rust/manifests
plus unchanged assets and frozen71 locale edition. No phone/FPS.
"""
import subprocess,json,statistics,pathlib,hashlib,os,shutil
R=pathlib.Path(__file__).resolve().parents[1];A=R/'artifacts/v72';B=pathlib.Path('/var/tmp/ember72-baseline')
B.mkdir(exist_ok=True)
for n in ['Cargo.toml','Cargo.lock']:
 shutil.copy2(A/'baseline71'/n,B/n)
for tree in ['crates/sim','crates/game']:
 shutil.copytree(A/'baseline71'/tree,B/tree,dirs_exist_ok=True)
shutil.copytree(R/'assets',B/'assets',dirs_exist_ok=True)
shutil.copytree(A/'baseline71/assets',B/'assets',dirs_exist_ok=True)
shutil.copytree(A/'baseline71/.cargo',B/'.cargo',dirs_exist_ok=True)
shutil.copy2(R/'crates/sim/examples/sim_bench72.rs',B/'crates/sim/examples/sim_bench72.rs')
for ver,root in [(71,B),(72,R)]:
 with (A/f'bench-build{ver}.log').open('w')as f:
  subprocess.run(['cargo','build','--offline','--locked','--release','-p','emberfield-sim','--example','sim_bench72'],cwd=root,stdout=f,stderr=f,check=True)
 shutil.copy2(pathlib.Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/sim_bench72',f'/var/tmp/ember{ver}-bench')
pairs=[]
for i in range(9):
 row={}
 for v in ([71,72]if i%2==0 else[72,71]):row[str(v)]=json.loads(subprocess.check_output([f'/var/tmp/ember{v}-bench'],text=True))
 pairs.append(row);print('FINAL_CPU_PAIR',i+1,flush=True)
summary=[]
for name in ['idle71','combat71','crowd71']:
 get=lambda v,key:statistics.median(next(r[key]for r in p[str(v)]if r['scene']==name)for p in pairs)
 old=get(71,'p50_ns');new=get(72,'p50_ns');summary.append(dict(scene=name,baseline_p50_ms=old/1e6,candidate_p50_ms=new/1e6,candidate_p95_ms=get(72,'p95_ns')/1e6,delta_ms=(new-old)/1e6))
new=[]
for name in ['dig72','homing72','bounce72','stress-dig72','stress-homing72','stress-bounce72']:
 rows=[next(r for r in p['72']if r['scene']==name)for p in pairs]
 new.append(dict(scene=name,p50_ms=statistics.median(r['p50_ns']for r in rows)/1e6,p95_ms=statistics.median(r['p95_ns']for r in rows)/1e6,peak_shots=max(r['peak_shots']for r in rows)))
report=dict(pairs=pairs,summary=summary,new_workloads=new,binaries={str(v):hashlib.sha256(pathlib.Path(f'/var/tmp/ember{v}-bench').read_bytes()).hexdigest()for v in[71,72]},compiled_input_pins_sha256=hashlib.sha256((A/'compiled-inputs.json').read_bytes()).hexdigest(),profile='release opt3 thinLTO; full prepared Cave.step incl local field;120 measured ticks after30 warm ticks;median9 alternating process runs;not GPU/phone/FPS. Stress workloads refill160-shotpool outside timed step.',baseline_source_pins='baseline71/pins.json',not_a_universal_speedup_claim=True)
(A/'final-paired-sim-cpu.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(summary));print(json.dumps(new));print('FINAL_CPU_FINISHED')
