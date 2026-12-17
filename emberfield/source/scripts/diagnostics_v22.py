#!/usr/bin/env python3
"""Summarize current diagnostics, measuring rather than assuming baseline parity."""
from pathlib import Path
import json,csv,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts';V='0.22.0'
def rows(n):return list(csv.DictReader((A/n).open()))
def parity(before,after,count):
 b=rows(before);a=rows(after);assert len(a)==len(b)==count
 assert a[0].keys()==b[0].keys()
 differences=[i for i,(x,y) in enumerate(zip(b,a)) if x!=y]
 return dict(cases=count,equal_cases=count-len(differences),differing_rows=differences,byte_identical=(A/before).read_bytes()==(A/after).read_bytes())
combat=parity('animation-baseline-v21-for-v22.csv','animation-replay-v22.csv',288)
treasure=parity('treasure-baseline-v21-for-v22.csv','treasure-replay-v22.csv',2304)
orbit=parity('orbit-baseline-v21-for-v22.csv','orbit-replay-v22.csv',288)
assert orbit['equal_cases']==288 and treasure['equal_cases']==2304
r=rows('routing-extended-v22.csv');assert len(r)==1440 and all(x['version']==V and x['arrived']=='true' for x in r)
b=rows('build-matrix-v22.csv');assert len(b)==840 and all(x['ticks']=='1800' for x in b)
p=rows('pacing-v22.csv');assert len(p)==96
s=(A/'stress-v22.log').read_text();blocks=s.split('EMBERFIELD ')[1:];assert len(blocks)==8 and all(x.startswith(V+' ') and 'ticks=9000 simulated_seconds=300' in x for x in blocks)
names=['orbit-baseline-v21-for-v22.csv','orbit-replay-v22.csv','animation-baseline-v21-for-v22.csv','animation-replay-v22.csv','treasure-baseline-v21-for-v22.csv','treasure-replay-v22.csv','routing-extended-v22.csv','build-matrix-v22.csv','pacing-v22.csv','stress-v22.log']
d=dict(version=V,combat_parity=combat,orbit_parity=orbit,combat_fixture_ticks=25920,treasure_parity=treasure,routes=1440,build_scenarios=840,pacing_outcomes={k:sum(x['result']==k for x in p) for k in ['Won','Lost']},stress_biomes=8,stress_seconds_each=300,physical_android_tested=False,artifacts={n:hashlib.sha256((A/n).read_bytes()).hexdigest() for n in names})
(A/'diagnostics-v22.json').write_text(json.dumps(d,indent=2)+'\n')
print('PASS diagnostic matrix; measured combat parity',combat['equal_cases'],'/288; treasure',treasure['equal_cases'],'/2304; routes1440/build840/pacing96/stress8x300s')
