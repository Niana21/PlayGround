#!/usr/bin/env python3
"""Three alternating75/76 CPU-terrain pairs, existing CURRENT direct oracle in each."""
from pathlib import Path
import os,json,subprocess,hashlib,re,statistics
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v76';bins={}
for v,root in [(75,Path('/var/tmp/ember76-baseline')),(76,R)]:
 p=subprocess.run(['cargo','test','--offline','--locked','-p','emberfield','--lib','--no-run','--message-format=json'],cwd=root,capture_output=True,text=True)
 (A/f'raster-build{v}.log').write_text(p.stdout+p.stderr);assert p.returncode==0
 rows=[json.loads(l)for l in p.stdout.splitlines()if l.startswith('{')];src=next(Path(x['executable'])for x in rows if x.get('executable')and x.get('profile',{}).get('test'))
 dst=Path(f'/var/tmp/ember{v}-raster76');dst.write_bytes(src.read_bytes());dst.chmod(0o755);bins[v]=dst
pairs=[]
for i in range(3):
 pair={}
 for v in ([75,76]if i%2==0 else[76,75]):
  p=subprocess.run([str(bins[v]),'cavern::perf_tests::terrain_cpu_benchmark','--ignored','--exact','--nocapture','--test-threads=1'],capture_output=True,text=True)
  (A/f'raster-{i}-{v}.log').write_text(p.stdout+p.stderr);assert p.returncode==0
  rows=[]
  for l in p.stdout.splitlines():
   if 'CPU_PAIRED scene=' in l:
    d=dict(re.findall(r'(\w+)=([\w.]+)',l));rows.append(dict(scene=int(d['scene']),p50_ms=float(d['new_p50_ms']),p95_ms=float(d['new_p95_ms']),cold_ms=float(d['new_cold_ms']),digest=d['digest']))
  assert len(rows)==5,(v,p.stdout[-1000:]);pair[str(v)]=rows
 pairs.append(pair);print('RASTER76_PAIR',i+1,flush=True)
summary=[dict(scene=k,baseline75_p50_ms=statistics.median(p['75'][k]['p50_ms']for p in pairs),candidate76_p50_ms=statistics.median(p['76'][k]['p50_ms']for p in pairs),candidate76_p95_ms=statistics.median(p['76'][k]['p95_ms']for p in pairs))for k in range(5)]
report=dict(version='0.76.0',pairs=pairs,summary=summary,binaries={str(v):hashlib.sha256(p.read_bytes()).hexdigest()for v,p in bins.items()},compiled_input_pins_sha256=hashlib.sha256((A/'compiled-inputs.json').read_bytes()).hexdigest(),scope='CPU-only terrain raster; each version current direct oracle exact. Three alternating runs,300samples/scene after20warmups. Same gen14 scenes; production simulation sources SHA-identical; isolates terrain pipeline changes, not whole frame, GPU, Android or FPS.',physical_android_tested=False)
(A/'paired-raster-cpu.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(summary))
