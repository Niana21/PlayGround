#!/usr/bin/env python3
"""Run only after all builds/captures have exited. Objects CPU and sim CPU separately."""
from pathlib import Path
import hashlib,json,subprocess,statistics,os,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v77';B=Path('/var/tmp/ember77-baseline');T=Path(os.environ['CARGO_TARGET_DIR']);sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
old=json.loads((A/'baseline76.json').read_text())['production_pins']
for n,h in old.items():
 if n=='crates/game/src/cavern.rs':
  raw=(B/n).read_bytes();extra=b'\n#[cfg(test)]\n#[path="cavern_object77_bench.rs"]\nmod object77_bench;\n';assert raw.endswith(extra)and hashlib.sha256(raw[:-len(extra)]).hexdigest()==h
 else:assert sha(B/n)==h,n
assert sha(B/'crates/game/src/cavern_object77_bench.rs')==sha(R/'crates/game/src/cavern_object77_bench.rs')
objects={};sims={}
for v,root in [(76,B),(77,R)]:
 p=subprocess.run(['cargo','test','--offline','--locked','-p','emberfield','--lib','--no-run','--message-format=json'],cwd=root,capture_output=True,text=True);(A/f'object-build{v}.log').write_text(p.stdout+p.stderr);assert p.returncode==0
 rows=[json.loads(l)for l in p.stdout.splitlines()if l.startswith('{')];src=next(Path(x['executable'])for x in rows if x.get('executable')and x.get('profile',{}).get('test'));dst=Path(f'/var/tmp/ember{v}-objects77');dst.write_bytes(src.read_bytes());dst.chmod(0o755);objects[v]=dst
 with(A/f'sim-build{v}.log').open('w')as log:subprocess.run(['cargo','build','--offline','--locked','--release','-p','emberfield-sim','--example','sim_bench72'],cwd=root,stdout=log,stderr=log,check=True)
 dst=Path(f'/var/tmp/ember{v}-sim77');dst.write_bytes((T/'release/examples/sim_bench72').read_bytes());dst.chmod(0o755);sims[v]=dst
assert sha(objects[76])!=sha(objects[77]);assert sha(sims[76])!=sha(sims[77])
opairs=[]
for i in range(3):
 pair={}
 for v in ([76,77]if i%2==0 else[77,76]):
  env=os.environ.copy();env['EMBERFIELD_OBJECT77_FRAMES']=f'/var/tmp/ember77-object-frames/{v}'
  p=subprocess.run([str(objects[v]),'cavern::object77_bench::object77_cpu_benchmark','--ignored','--exact','--nocapture','--test-threads=1'],env=env,capture_output=True,text=True);(A/f'object-{i}-{v}.log').write_text(p.stdout+p.stderr);assert p.returncode==0
  rows=[]
  for l in p.stdout.splitlines():
   if 'OBJECT77 scene='in l:
    d=dict(re.findall(r'(\w+)=([\w.]+)',l));rows.append(dict(scene=int(d['scene']),p50_ms=float(d['p50_ms']),p95_ms=float(d['p95_ms']),digest=d['digest']))
  assert len(rows)==3;pair[str(v)]=rows
 opairs.append(pair);print('OBJECT_PAIR77',i+1,flush=True)
osummary=[dict(scene=k,baseline76_p50_ms=statistics.median(p['76'][k]['p50_ms']for p in opairs),candidate77_p50_ms=statistics.median(p['77'][k]['p50_ms']for p in opairs),candidate77_p95_ms=statistics.median(p['77'][k]['p95_ms']for p in opairs))for k in range(3)]
base=dict(compiled_input_pins_sha256=sha(A/'compiled-inputs.json'),physical_android_tested=False,phone_fps_verified=False)
(A/'paired-objects-cpu.json').write_text(json.dumps(dict(**base,version='0.77.0',pairs=opairs,summary=osummary,binaries={str(v):sha(p)for v,p in objects.items()},shared_instrumentation_sha256=sha(R/'crates/game/src/cavern_object77_bench.rs'),scope='Objects/emissive/hero/flask CPU only, no terrain/shading/UI/GPU. Identical common input fixture; legacy76 has no event medium/velocity snapshots.20warm+180measured,3alternating pairs. Digests intentionally differ visually, not a same-pixel optimization claim.'),indent=2)+'\n')
spairs=[]
for i in range(9):
 pair={}
 for v in ([76,77]if i%2==0 else[77,76]):pair[str(v)]=json.loads(subprocess.check_output([str(sims[v])],text=True))
 spairs.append(pair);print('SIM_PAIR77',i+1,flush=True)
ssummary=[]
for scene in ['idle71','combat71','crowd71','stress-dig72','stress-homing72','stress-bounce72']:
 def get(v,key):return statistics.median(next(r[key]for r in pair[str(v)]if r['scene']==scene)for pair in spairs)/1e6
 ssummary.append(dict(scene=scene,baseline76_p50_ms=get(76,'p50_ns'),candidate77_p50_ms=get(77,'p50_ns'),candidate77_p95_ms=get(77,'p95_ns')))
(A/'paired-sim-cpu.json').write_text(json.dumps(dict(**base,version='0.77.0',pairs=spairs,summary=ssummary,binaries={str(v):sha(p)for v,p in sims.items()},scope='Cave.step CPU only; same initial gen14 fixtures,30warm+120measured ticks,9alternating pairs. Includes intentional timer/cosmetic/feedback changes. Not rendered frame/GPU/Android/FPS.'),indent=2)+'\n')
print(json.dumps(dict(objects=osummary,sim=ssummary)),flush=True)
