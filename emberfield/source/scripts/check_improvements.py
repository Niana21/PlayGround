#!/usr/bin/env python3
"""Release0.15 audit: current evidence, paired0.14fixtures, explicit art budgets."""
from pathlib import Path
import csv,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts'
def rows(n):return list(csv.DictReader((A/n).open()))
def paired(p,count):
 b=rows(p+'-before-v15.csv');a=rows(p+'-after-v15.csv');assert len(a)==len(b)==count
 keys=['biome','seed','radius','case','start_x','start_y']
 assert [[x[k] for k in keys] for x in b]==[[x[k] for k in keys] for x in a]
 assert all(x['version']=='0.14.0' for x in b) and all(x['version']=='0.15.0' for x in a)
 reg=[{k:y[k] for k in keys} for x,y in zip(b,a) if x['arrived']=='true' and y['arrived']!='true']
 return dict(total=count,before=sum(x['arrived']=='true' for x in b),after=sum(x['arrived']=='true' for x in a),regressions=reg)
routing=paired('routing',288);isolated=paired('routing-isolated',288);extended=paired('routing-extended',1440)
assert isolated['after']==288 and extended['after']==1440
assert not routing['regressions'] and not isolated['regressions'] and not extended['regressions']
c={k:rows(f'crowd-{k}-v15.csv') for k in ['before','after']};assert all(len(v)==16 for v in c.values())
for b,a in zip(c['before'],c['after']):
 assert (b['biome'],b['radius'])==(a['biome'],a['radius'])
 assert a['version']=='0.15.0' and a['ticks']=='1800' and a['actors']=='64' and a['wall_violations']=='0'
 assert int(a['ever_near_100'])>=int(b['ever_near_100'])
gem={k:rows(f'gemchase-{k}-v15.csv')[0] for k in ['before','after']}
assert gem['after']['version']=='0.15.0' and gem['after']['collected']=='true' and gem['after']['xp']=='2' and float(gem['after']['seconds'])<4
matrix=rows('build-matrix-v15.csv');assert len(matrix)==840 and all(x['ticks']=='1800' for x in matrix)
pacing=rows('pacing-v15.csv');assert len(pacing)==96
stress=[]
blocks=(A/'stress-after-v15.log').read_text().split('EMBERFIELD ')[1:];assert len(blocks)==8
for block in blocks:
 assert block.startswith('0.15.0 ') and 'ticks=9000 simulated_seconds=300' in block and 'panicked' not in block
 m=re.search(r'tick_ms p50=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)',block)
 stress.append(dict(biome=re.search(r'biome=(\w+)',block)[1],**dict(zip(['p50','p95','p99','max'],map(float,m.groups())))))
text=(A/'tests-v15.log').read_text();count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)));assert count==379 and 'FAILED' not in text
assert 'test result: FAILED.' in (A/'warning-regression-before-v15.log').read_text()
assert 'forest_boss_gives_a_real_warning_before_radial_volley ... ok' in text
for n in ['sim','game']:
 t=(A/f'clippy-{n}-v15.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t
assert not (A/'fmt-v15.log').read_text()
assert '100action regions disjoint' in (A/'assets-v15.log').read_text()
for name in ['previews-before-v15.log','previews-after-v15.log','art-determinism-v15.log']:assert (A/name).read_text().startswith('PASS')
art=json.loads((A/'art-audit-v15.json').read_text());assert art['changed_main_regions']==156 and art['action_regions']==100 and len(art['terrain_changed'])==8
rt=json.loads((R/'reports/v0.15/runtime-checks.json').read_text());assert rt['version']=='0.15.0' and len(rt['checked'])==25
act=json.loads((R/'reports/v0.15/action-runtime-checks.json').read_text());assert act['version']=='0.15.0' and len(act['checked'])==8
combat=json.loads((R/'reports/v0.15/combat-runtime-checks.json').read_text());assert combat['version']=='0.15.0' and len(combat['checked'])==2
android=json.loads((A/'package-integrity-v15.json').read_text());assert android['version']=='0.15.0' and android['version_code']==16 and android['apk_signature_valid']
report=dict(version='0.15.0',date='2026-12-07',tests=dict(total=count,sim=328,game=51,new=11),routing=routing,isolated=isolated,extended=extended,
 crowds=dict(scenarios=16,actors_total=1024,contact_before=sum(int(x['ever_near_100']) for x in c['before']),contact_after=sum(int(x['ever_near_100']) for x in c['after']),wall_violations_after=0),
 gem=gem,stress=stress,build_scenarios=840,mortal_scenarios=96,mortal_outcomes={k:sum(x['result']==k for x in pacing) for k in ['Won','Lost']},art=art,
 runtime_frames=25,action_runtime_fixtures=8,evolving_combat_fixtures=2,regression_demonstrated_before_fix='Forest boss immediate untelegraphed volley',
 preview_audit='Initial stale-preview suspicion disproven; first test checked overwritten intermediate composition and was discarded. Corrected test passes delivered0.14andcurrent0.15. Removed dead generation work, not a confirmed game bug.',
 limits=['Finite path fixtures, not universal proof','Server CPU, not phone FPS/PSS/thermals or80%coverage','Action page adds2.1875MiBRGBA and may change texture batching','Gallery is source art;8extra runtime action scenes have explicit injected states/TimeStop','No new species, not24new enemies;24existing clips redrawn','No fullFlashingVFX-off, audio, unfinished-run restore or store signing'])
(A/'improvement-summary-v15.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(report,ensure_ascii=False,indent=2))
