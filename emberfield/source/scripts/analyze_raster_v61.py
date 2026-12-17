#!/usr/bin/env python3
"""Summarize paired historical60/new61 CPU data; do not infer device FPS."""
from pathlib import Path
import re,json,statistics,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v61'
names=['Natural surface seed41','Underground seed778 room13','Underground seed42 room27','Underground seed123456 room48','Underground seed41 room78','Prepared solid rock +24 fire cells','Moving camera seed42 room13','Empty-field control seed123456']
runs=[]
for run in [1,2,3]:
 text=(A/f'raster-paired-run{run}.log').read_text();assert '1 passed; 0 failed' in text
 rows=[]
 for line in text.splitlines():
  if 'RASTER61 ' not in line:continue
  row=dict(re.findall(r'(\w+)=([\w.]+)',line.split('RASTER61 ',1)[1]));row={k:(int(v)if k in ['scene','samples','cache_bytes']else v if k=='digest'else float(v))for k,v in row.items()};rows.append(row)
 assert len(rows)==8;runs.append(rows)
scenes=[]
for i,name in enumerate(names):
 rows=[r[i]for r in runs];assert len({r['digest']for r in rows})==1
 out=dict(scene=i,name=name,samples_per_path_per_run=200,paired_runs=3,exact_pixels_every_iteration=True,final_fnv64=rows[0]['digest'])
 for p in ['p50','p95','p99']:
  old=statistics.median(r['old_'+p]for r in rows);new=statistics.median(r['new_'+p]for r in rows)
  out[p]=dict(old_ms=round(old,6),new_ms=round(new,6),reduction_percent=round((1-new/old)*100,2))
 out['cold_single_sample_ms']=[dict(old=r['old_cold'],new=r['new_cold'])for r in rows];scenes.append(out)
d=dict(version='0.61.0',status='PASS',method='Same O2 Rust test binary alternates old/new draw order each iteration, independent warm ring caches;16warmup+200samples/path/scene/run;3runs;8scenes. No screenshot/client/build concurrent. Each frame checked byte-for-byte. Percentiles reported are medians of3per-run percentiles, NOT pooled percentiles.',historical_baseline='Production raster/DrawCache/stone from published0.60source, with unchanged shared helpers; frozen oracle test-only. See source-preservation.json.',total_compared_benchmark_frames=3*8*217,total_measured_frames_per_path=3*8*200,scene_results=scenes,old_owned_cache_bytes=1842912,new_owned_cache_bytes=1927584,added_owned_cache_bytes=84672,cache_limit_bytes=2000000,cold_samples_are_noisy_not_startup_benchmark=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['CPU raster microbenchmark, not GPU/present/full-loop/Android FPS','Cold fill can still stall; no startup/tail-latency guarantee','Row+deposit data only; no dynamic material/heat/light cache','Whole-app performance may be limited by software Vulkan'])
test_paths=[re.search(r'Running unittests src/lib.rs \((.+)\)',(A/f'raster-paired-run{n}.log').read_text()).group(1)for n in [1,2,3]]
assert len(set(test_paths))==1,'Final paired runs must use the same test executable'
p=Path(test_paths[0]);d['benchmark_binary_path']=str(p)
if p.exists():d['benchmark_binary_sha256']=hashlib.sha256(p.read_bytes()).hexdigest()
(A/'raster-paired-summary.json').write_text(json.dumps(d,indent=2)+'\n')
for s in scenes:print(s['scene'],s['name'],*(f"{p}:{s[p]['old_ms']:.3f}->{s[p]['new_ms']:.3f}ms (-{s[p]['reduction_percent']}%)"for p in ['p50','p95','p99']))
print('PASS 3paired runs,8scenes,byte-exact benchmarks')
