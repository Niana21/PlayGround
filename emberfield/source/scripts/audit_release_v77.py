#!/usr/bin/env python3
"""No widened terrain oracle and no inferred physical-device proof."""
from pathlib import Path
import hashlib,json,re
from zipfile import ZipFile
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v77';B=R/'artifacts/v76'
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
pins=load(A/'compiled-inputs.json');old=load(B/'compiled-inputs.json');features=load(A/'feature-ledger.json')['features']
assert len(pins)==330 and len(old)==326
for n,h in pins.items():assert sha(R/n)==h,n
assert len(features)==30 and len({x['id']for x in features})==30
for x in features:
 assert all(x.get(k)for k in ['cause','code','change','verification'])
 assert x['code'].startswith(('crates/game/src/','crates/sim/src/'))and(R/x['code']).is_file()
 assert pins[x['code']]!=old.get(x['code']),x['id']
# Terrain oracle stays immutable; simulation intentionally changes, generation does not.
assert pins['crates/game/src/cavern_reference60.rs']==old['crates/game/src/cavern_reference60.rs']
index=load(A/'audit-log-index.json');assert sha(A/index['archive'])==index['archive_sha256']
with ZipFile(A/index['archive'])as z:
 for name,h in index['files'].items():assert hashlib.sha256(z.read(name)).hexdigest()==h
 before=z.read('before-isolated.log').decode()
bugs=re.findall(r'test ([\w:]+) \.\.\. FAILED',before);assert len(bugs)==13
log=(A/'release-tests-all.log').read_text();assert 'FAILED'not in log
count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)));assert count==1416,count
for name in bugs:assert 'test '+name+' ... ok'in log,name
for x in features:assert re.search(r'test [\w:]*'+re.escape(x['verification'])+r' \.\.\. ok',log),x['id']
for name in ['clippy','clippy-audit42','tests-all','light-cpu','light-sequence','build-desktop','generation-audit','routes','routes-safe','natural-exploration','seam-roundtrips','reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit','build-android']:
 p=A/f'release-{name}.log';assert p.is_file()and p.stat().st_size>0,name
 assert not re.search(r'^error(?:\[|:)',p.read_text(),re.M),name
assert (A/'release-fmt.log').read_text()==''
assert load(A/'release-generation-audit.json')==load(B/'release-generation-audit.json')
for name in ['natural-exploration','seam-roundtrips']:
 a=load(B/f'release-{name}.json');b=load(A/f'release-{name}.json')
 key=lambda x:(x['seed'],tuple(x['seam']),x['start_right']) if name=='seam-roundtrips' else x['seed']
 field='attempts'if name=='seam-roundtrips'else'all_attempts'
 assert {key(x)for x in a[field]if x['passed']}<={key(x)for x in b[field]if x['passed']},name
for name in ['reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
assert len(re.findall('OUTCOME Escaped',(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()))==8
manifests=[R/'reports/v0.77-release/client-checks.json',R/'reports/v0.77-landscape/surface-checks.json',R/'reports/v0.77-landscape/province-checks.json']
frames=[]
binary_sha=sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
for path in manifests:
 c=load(path);assert c['binary_sha256']==binary_sha
 for f in c['frames']:assert sha(R/f['file'])==f['sha256']
 frames.extend(c['frames'])
assert len(frames)==41
for c in load(manifests[0])['checks']:assert c['modal_buttons_inside']and c['modal_targets_min44']and c['no_checked_button_overlap']
review=load(A/'release-manual-review.json');assert review['manifest_hashes']=={str(p.relative_to(R)):sha(p)for p in manifests}
assert {x['file']for x in review['frames']}=={x['file']for x in frames}
for f in review['frames']:assert sha(R/f['file'])==f['sha256']
objects=load(A/'paired-objects-cpu.json');sim=load(A/'paired-sim-cpu.json')
assert len(objects['pairs'])==3 and len(objects['summary'])==3
assert len(sim['pairs'])==9 and len(sim['summary'])==6
for bench in [objects,sim]:assert bench['compiled_input_pins_sha256']==sha(A/'compiled-inputs.json')
assert objects['shared_instrumentation_sha256']==sha(R/'crates/game/src/cavern_object77_bench.rs')
assert review['diagnostic_objects_reviewed']
for f in review['diagnostic_frames']:assert sha(R/f['file'])==f['sha256']
apk=load(A/'apk-integrity.json');assert apk['tests']==count and apk['compiled_input_pins_verified']==330
refs=load(A/'source-ledger.json');assert len(refs['sources'])==5 and refs['reference_assets_imported']==False
report=dict(version='0.77.0',version_code=78,generator_version=14,status='PASS',release_ready=True,substantive_changes=30,substantive_improvements=features,baseline_failed_contracts=bugs,tests=count,compiled_input_pins=330,simulation_sources_intentionally_changed=True,frozen60_oracle_unchanged=True,oracle_tolerances_not_widened=True,worlds_checked=66,main_routes_escaped=8,prepared_roundtrips=load(A/'release-seam-roundtrips.json')['successful_round_trips'],prepared_attempts=len(load(A/'release-seam-roundtrips.json')['attempts']),natural_roundtrips=load(A/'release-natural-exploration.json')['successful_natural_roundtrips'],natural_attempts=len(load(A/'release-natural-exploration.json')['all_attempts']),route_pilot_unchanged_and_extended_budget_explicit=True,actual_linux_captures=41,additional_diagnostic_renderer_atlas=True,paired_objects_summary=objects['summary'],paired_sim_summary=sim['summary'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,phone_fps_verified=False,exact_noita_parity=False,download_problem_resolved=False)
(A/'release-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('RELEASE77_PASS 30 runtime changes /1416 tests /330 pins /41 client frames /same66 worlds /8 Escaped /frozen oracle unchanged')
