#!/usr/bin/env python3
from pathlib import Path
import json,re,statistics
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v44'
rounds=[json.loads((A/n).read_text())for n in ['flow-audit.json','flow-paired-2.json','flow-paired-3.json']]
for d in rounds:
 assert d['status']=='PASS' and d['persistent_heat_cache_bytes']==0 and not d['minimum_120fps_verified']
 assert len(d['scenes'])==6 and all(s['ticks']==216 and s['exact_cell_and_turn_equality_every_tick'] and s['reference41']['samples']==s['optimized42']['samples']==200 for s in d['scenes'])
summary=[]
for i in range(6):
 name=rounds[0]['scenes'][i]['scene'];assert all(d['scenes'][i]['scene']==name for d in rounds)
 old=statistics.median(d['scenes'][i]['reference41']['p50_ms']for d in rounds);new=statistics.median(d['scenes'][i]['optimized42']['p50_ms']for d in rounds)
 summary.append(dict(scene=name,reference41_p50_ms=old,optimized42_p50_ms=new,cpu_time_reduction_percent=100*(1-new/old),reference41_p95_median_ms=statistics.median(d['scenes'][i]['reference41']['p95_ms']for d in rounds),optimized42_p95_median_ms=statistics.median(d['scenes'][i]['optimized42']['p95_ms']for d in rounds)))
sprites=[]
for i in range(1,4):
 s=(A/f'sprite-paired-{i}.log').read_text();line=next(n for n in s.splitlines()if 'SPRITE_PAIRED'in n)
 sprites.append({k:v if k=='digest'else float(v)if'.'in v else int(v)for k,v in re.findall(r'(\w+)=([\w.]+)',line)})
assert len({d['digest']for d in sprites})==1 and all(d['samples_each']==300 for d in sprites)
old=statistics.median(d['old_p50_ms']for d in sprites);new=statistics.median(d['new_p50_ms']for d in sprites)
result=dict(version='0.44.0',scope='Current44 rules with frozen pre-optimization41 algorithm vs inherited42 sparse algorithm,3round medians; NOT historical41vs44 balance; CPU kernels only,notclient/AndroidFPS',material_round_files=['flow-audit.json','flow-paired-2.json','flow-paired-3.json'],material_summary=summary,sprite_rounds=sprites,sprite_summary=dict(reference41_p50_ms=old,optimized42_p50_ms=new,cpu_time_reduction_percent=100*(1-new/old),scope='128synthetic mostly-offscreen instances, not representative whole-frame gain'),physical_android_tested=False,minimum_120fps_verified=False)
(A/'flow-summary.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('PASS3material+3spritepairedrounds, exactstates/pixels;NOTphoneFPS')
for d in summary:print(d['scene'],round(d['cpu_time_reduction_percent'],1),'% CPU reduction')
