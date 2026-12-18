#!/usr/bin/env python3
"""Paired 72/73 simulation CPU, NOT GPU/device/FPS. Run after builds/captures."""
from pathlib import Path
import subprocess,os,json,statistics,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v73';B=Path('/var/tmp/ember73-baseline');bins={}
assert (B/'Cargo.toml').is_file(),'Restore baseline72-production.tar.gz from excluded research cache first.'
for v,root in [(72,B),(73,R)]:
 with (A/f'bench-build{v}.log').open('w')as log:subprocess.run(['cargo','build','--offline','--locked','--release','-p','emberfield-sim','--example','sim_bench72'],cwd=root,stdout=log,stderr=log,check=True)
 data=(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/sim_bench72').read_bytes();dst=Path(f'/var/tmp/ember{v}-bench73');dst.write_bytes(data);dst.chmod(0o755);bins[str(v)]=hashlib.sha256(data).hexdigest()
pairs=[]
for i in range(9):
 row={}
 for v in ([72,73]if i%2==0 else[73,72]):row[str(v)]=json.loads(subprocess.check_output([f'/var/tmp/ember{v}-bench73'],text=True))
 pairs.append(row);print('CPU73_PAIR',i+1,flush=True)
summary=[]
for scene in ['idle71','combat71','crowd71','stress-dig72','stress-homing72','stress-bounce72']:
 def get(v,key):return statistics.median(next(r[key]for r in pair[str(v)]if r['scene']==scene)for pair in pairs)/1e6
 summary.append(dict(scene=scene,baseline72_p50_ms=get(72,'p50_ns'),candidate73_p50_ms=get(73,'p50_ns'),candidate73_p95_ms=get(73,'p95_ns'),delta_ms=get(73,'p50_ns')-get(72,'p50_ns')))
report=dict(version='0.73.0',summary=summary,pairs=pairs,binaries=bins,profile='release opt3/thinLTO; prepared deterministic Cave.step workloads; 30 warm +120 measured ticks; median9 alternating runs; pool refill outside timing. No rendering/GPU/physical Android/FPS measurement.',compiled_input_pins_sha256=hashlib.sha256((A/'compiled-inputs.json').read_bytes()).hexdigest(),not_universal_speedup_claim=True)
(A/'paired-sim-cpu.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(summary));print('CPU73_DONE')
