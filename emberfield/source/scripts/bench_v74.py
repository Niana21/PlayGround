#!/usr/bin/env python3
"""Paired 73/74 simulation CPU, NOT GPU/device/FPS. Run after builds/captures."""
from pathlib import Path
import subprocess,os,json,statistics,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v74';B=Path('/var/tmp/ember74-baseline');bins={}
assert (B/'Cargo.toml').is_file(),'Restore baseline73-source.zip from excluded research cache first.'
for v,root in [(73,B),(74,R)]:
 with (A/f'bench-build{v}.log').open('w')as log:subprocess.run(['cargo','build','--offline','--locked','--release','-p','emberfield-sim','--example','sim_bench72'],cwd=root,stdout=log,stderr=log,check=True)
 data=(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/sim_bench72').read_bytes();dst=Path(f'/var/tmp/ember{v}-bench74');dst.write_bytes(data);dst.chmod(0o755);bins[str(v)]=hashlib.sha256(data).hexdigest()
pairs=[]
for i in range(9):
 row={}
 for v in ([73,74]if i%2==0 else[74,73]):row[str(v)]=json.loads(subprocess.check_output([f'/var/tmp/ember{v}-bench74'],text=True))
 pairs.append(row);print('CPU74_PAIR',i+1,flush=True)
summary=[]
for scene in ['idle71','combat71','crowd71','stress-dig72','stress-homing72','stress-bounce72']:
 def get(v,key):return statistics.median(next(r[key]for r in pair[str(v)]if r['scene']==scene)for pair in pairs)/1e6
 summary.append(dict(scene=scene,baseline73_p50_ms=get(73,'p50_ns'),candidate74_p50_ms=get(74,'p50_ns'),candidate74_p95_ms=get(74,'p95_ns'),delta_ms=get(74,'p50_ns')-get(73,'p50_ns')))
report=dict(version='0.74.0',summary=summary,pairs=pairs,binaries=bins,sim_input_pins={n:h for n,h in json.loads((A/'compiled-inputs.json').read_text()).items()if n.startswith('crates/sim/')or n in ['Cargo.toml','Cargo.lock','.cargo/config.toml']},profile='release opt3/thinLTO; prepared deterministic Cave.step workloads; 30 warm +120 measured ticks; median9 alternating runs; pool refill outside timing. No rendering/GPU/physical Android/FPS measurement.',compiled_input_pins_sha256=hashlib.sha256((A/'compiled-inputs.json').read_bytes()).hexdigest(),not_universal_speedup_claim=True)
(A/'paired-sim-cpu.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(summary));print('CPU74_DONE')
