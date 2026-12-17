#!/usr/bin/env python3
from pathlib import Path
import json,re,statistics
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v42'
rounds=[]
for i in range(1,4):
 s=(A/f'terrain-paired-{i}.log').read_text();rows=[]
 for line in s.splitlines():
  if 'CPU_PAIRED' not in line:continue
  row={}
  for k,v in re.findall(r'(\w+)=([\w.]+)',line):row[k]=v if k=='digest' else float(v) if '.' in v else int(v)
  rows.append(row)
 assert len(rows)==5 and all(r['samples_each']==300 for r in rows)
 rounds.append(rows)
summary=[]
for scene in range(5):
 assert len({r[scene]['digest'] for r in rounds})==1
 old=statistics.median(r[scene]['old_p50_ms'] for r in rounds);new=statistics.median(r[scene]['new_p50_ms'] for r in rounds)
 summary.append(dict(scene=scene,reference42_p50_ms=old,optimized42_p50_ms=new,p50_reduction_percent=100*(1-new/old),optimized42_p95_median_ms=statistics.median(r[scene]['new_p95_ms'] for r in rounds),optimized42_p99_median_ms=statistics.median(r[scene]['new_p99_ms'] for r in rounds)))
log=(A/'runtime-ordinary.log').read_text();samples=re.findall(r'FRAME_METRICS LOOP (\d+)/с · мс p50 ([\d.]+) / p95 ([\d.]+) / p99 ([\d.]+).*?n=(\d+)',log,re.DOTALL)
# Match each record separately (DOTALL above could span records only after the same n-field).
assert samples
last=samples[-1];loop=dict(loop_hz=int(last[0]),p50_ms=float(last[1]),p95_ms=float(last[2]),p99_ms=float(last[3]),samples=int(last[4]),source='Last emitted metrics window from actual ordinary Linux llvmpipe capture; screenshot/UI instrumentation overhead present, NOT comparable controlled41vs42')
capture_loop=loop
loop=json.loads((A/'loop-probe.json').read_text())
assert not loop['minimum_120fps_verified'] and loop['samples']>=100
result=dict(capture_linux_loop=capture_loop,capture_contention='No intentional concurrent builds during0.42GUI capture; screenshot/UI audit overhead retained separately',version='0.42.0',scope='Current42 direct reference vs cached42 SAME384x216 pixels; NOT historical41vs42 terrain speedup; material and sprite pairs are separate',rounds=rounds,summary=summary,linux_loop=loop,physical_android_tested=False,minimum_120fps_verified=False,simulation_hz=30,internal_resolution=[384,216])
(A/'performance-summary.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('PASS 3 paired rounds /5scenes; full-client LOOP',loop,';120FPS NOT verified')
