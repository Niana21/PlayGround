#!/usr/bin/env python3
"""Evidence-based gen14 gate; never treats changed maps/audit pilots as identical."""
from pathlib import Path
import json,hashlib,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v75';B=R/'artifacts/v74'
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=load(A/'apk-integrity.json');f=load(A/'feature-ledger.json');pins=load(A/'compiled-inputs.json')
assert i['tests']==1345 and i['compiled_input_pins_verified']==324
assert len(f['features'])==20 and len({x['id']for x in f['features']})==20
for n,h in pins.items():assert sha(R/n)==h,n
for x in f['features']:assert (R/x['code']).is_file()
before=(A/'landscape-before.log').read_text();after=(A/'release-tests-all.log').read_text()
bugs=re.findall(r'test ([\w:]+) \.\.\. FAILED',before);assert len(bugs)==4
for bug in bugs:assert 'test '+bug+' ... ok' in after,bug
assert '2 passed; 4 failed' in before
for name in ['clippy','clippy-audit42','tests-all','light-cpu','light-sequence','build-desktop','generation-audit','routes','routes-safe','natural-exploration','seam-roundtrips','reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit','build-android']:
 p=A/f'release-{name}.log';assert p.is_file()and p.stat().st_size>0,name
 assert not re.search(r'^error(?:\[|:)',p.read_text(),re.M),name
assert (A/'release-fmt.log').read_text()==''
gen=load(A/'release-generation-audit.json');oldgen=load(B/'release-generation-audit.json')
assert len(gen['maps'])==66 and gen['all_actor_samples_clear'] and gen['generator_version']==14
# Topology/object planning unchanged; material raster MUST change for gen14.
assert [{k:v for k,v in m.items()if k!='material_fnv64'}for m in gen['maps']]==[{k:v for k,v in m.items()if k!='material_fnv64'}for m in oldgen['maps']]
assert all(x['material_fnv64']!=y['material_fnv64']for x,y in zip(gen['maps'],oldgen['maps']))
natural=load(A/'release-natural-exploration.json');oldnatural=load(B/'release-natural-exploration.json')
assert len(natural['all_attempts'])==7 and natural['successful_natural_roundtrips']==7
assert {x['seed']for x in oldnatural['all_attempts']if x['passed']}<={x['seed']for x in natural['all_attempts']if x['passed']}
seam=load(A/'release-seam-roundtrips.json');oldseam=load(B/'release-seam-roundtrips.json')
key=lambda x:(x['seed'],tuple(x['seam']),x['start_right'])
assert {key(x)for x in oldseam['attempts']if x['passed']}<={key(x)for x in seam['attempts']if x['passed_in_legacy_1500_budget']}
assert len(seam['attempts'])==38 and seam['successful_round_trips']==30
for name in ['reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
w=load(A/'release-wand-audit.json');assert w['decks']==4096 and w['states']==1978368 and w['independent_allocating_recursive_oracle_equal']
assert len(re.findall('OUTCOME Escaped',(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()))==8
manifests=[R/'reports/v0.75-release/client-checks.json',R/'reports/v0.75-landscape/surface-checks.json',R/'reports/v0.75-landscape/province-checks.json']
frames=[]
for p in manifests:
 c=load(p);assert c['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
 for x in c['frames']:assert sha(R/x['file'])==x['sha256']
 frames.extend(c['frames'])
assert len(frames)==41
for c in load(manifests[0])['checks']:assert c['modal_buttons_inside']and c['modal_targets_min44']and c['no_checked_button_overlap']
review=load(A/'release-manual-review.json');assert review['manifest_hashes']=={str(p.relative_to(R)):sha(p)for p in manifests}
assert {x['file']for x in review['frames']}=={x['file']for x in frames}
for x in review['frames']:assert sha(R/x['file'])==x['sha256']
bench=load(A/'paired-sim-cpu.json');assert len(bench['pairs'])==9 and len(bench['summary'])==6
assert bench['sim_input_pins']=={n:h for n,h in pins.items()if n.startswith('crates/sim/')or n in ['Cargo.toml','Cargo.lock','.cargo/config.toml']}
raster=load(A/'paired-raster-cpu.json');assert len(raster['pairs'])==3 and len(raster['summary'])==5
assert raster['compiled_input_pins_sha256']==sha(A/'compiled-inputs.json')
refs=load(A/'deeper-source-ledger.json');heads=load(A/'source-head-recheck.json')
assert len(heads['repositories'])==12 and all(x['returncode']==0 for x in heads['repositories'])
assert 'PASS_SOURCE_STRUCTURE_ONLY' in (A/'reference-structure.log').read_text()
report=dict(version='0.75.0',version_code=76,status='PASS',release_ready=True,substantive_improvements=f['features'],baseline_reproduced_fixes=bugs,tests=1345,compiled_input_pins=324,actual_linux_captures=41,worlds_checked=66,graph_actors_goals_unchanged=True,terrain_fingerprints_changed_intentionally=66,generator_version=14,main_routes_escaped=8,natural_roundtrips=7,natural_attempts=7,natural_in_original_1500_budget=sum(x['roundtrip']['passed_in_legacy_1500_budget']for x in natural['all_attempts']),previous_natural_roundtrips=5,prepared_roundtrips=30,prepared_attempts=38,prepared_in_original_1500_budget=sum(x['passed_in_legacy_1500_budget']for x in seam['attempts']),all_12_previous_prepared_successes_preserved_in_original_budget=True,pilot_budget_change='First1500ticks original; next1500nearest-cell policy, no gameplay reset/resource changes. Extended ratios not a like-for-like performance claim.',wand_decks=w['decks'],wand_oracle_states=w['states'],paired_cpu_summary=bench['summary'],paired_raster_summary=raster['summary'],apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,exact_noita_parity=False,download_problem_resolved=False,limits=f['limits'],evidence_hashes={str(p.relative_to(R)):sha(p)for p in sorted(A.glob('release-*.log'))})
(A/'release-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('RELEASE75_AUDIT_PASS 20changes/4baselineFAILfixed/1345tests/324pins/41frames')
