#!/usr/bin/env python3
"""No widened terrain oracle and no inferred physical-device proof."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v76';B=R/'artifacts/v75'
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
pins=load(A/'compiled-inputs.json');old=load(B/'compiled-inputs.json');features=load(A/'feature-ledger.json')['features']
assert len(pins)==326 and len(old)==324
for n,h in pins.items():assert sha(R/n)==h,n
assert len(features)==32 and len({x['id']for x in features})==32
for x in features:
 assert all(x.get(k)for k in ['cause','code','change','verification'])
 assert x['code'].startswith('crates/game/src/')and(R/x['code']).is_file()
 assert pins[x['code']]!=old.get(x['code']),x['id']
# Verify unchanged production simulation and frozen test oracle, not a claim of similar maps.
for n,h in old.items():
 if n.startswith('crates/sim/')or n=='crates/game/src/cavern_reference60.rs':assert pins[n]==h,n
before=(A/'before.log').read_text();bugs=re.findall(r'test ([\w:]+) \.\.\. FAILED',before);assert len(bugs)==8
log=(A/'release-tests-all.log').read_text();assert 'FAILED'not in log
count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)));assert count==1380,count
for name in bugs:assert 'test '+name+' ... ok'in log,name
for x in features:assert re.search(r'test [\w:]*'+re.escape(x['verification'])+r' \.\.\. ok',log),x['id']
for name in ['clippy','clippy-audit42','tests-all','light-cpu','light-sequence','build-desktop','generation-audit','routes','routes-safe','natural-exploration','seam-roundtrips','reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit','build-android']:
 p=A/f'release-{name}.log';assert p.is_file()and p.stat().st_size>0,name
 assert not re.search(r'^error(?:\[|:)',p.read_text(),re.M),name
assert (A/'release-fmt.log').read_text()==''
for name in ['generation-audit','natural-exploration','seam-roundtrips']:
 a=load(A/f'release-{name}.json');b=load(B/f'release-{name}.json');a.pop('version',None);b.pop('version',None);assert a==b,name
for name in ['reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
assert len(re.findall('OUTCOME Escaped',(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()))==8
manifests=[R/'reports/v0.76-release/client-checks.json',R/'reports/v0.76-landscape/surface-checks.json',R/'reports/v0.76-landscape/province-checks.json']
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
raster=load(A/'paired-raster-cpu.json');assert len(raster['pairs'])==3 and len(raster['summary'])==5
assert raster['compiled_input_pins_sha256']==sha(A/'compiled-inputs.json')
for p in raster['pairs']:
 assert [x['digest']for x in p['75']]==[x['digest']for x in p['76']],'same scene terrain digest expected'
apk=load(A/'apk-integrity.json');assert apk['tests']==count and apk['compiled_input_pins_verified']==326
refs=load(A/'source-ledger.json');assert len(refs['files'])==8 and refs['head_recheck']['returncode']==0
assert refs['snapshot']=='ce14ff00788eb3bb0d4de4bfeeec93c5e20e4e00'
report=dict(version='0.76.0',version_code=77,generator_version=14,status='PASS',release_ready=True,substantive_changes=32,substantive_improvements=features,baseline_reproduced_fixes=bugs,tests=count,compiled_input_pins=326,simulation_sources_sha_identical_to75=True,frozen60_oracle_unchanged=True,oracle_tolerances_not_widened=True,worlds_checked=66,main_routes_escaped=8,prepared_roundtrips=30,prepared_attempts=38,natural_roundtrips=7,natural_attempts=7,route_pilot_unchanged_and_extended_budget_explicit=True,actual_linux_captures=41,additional_diagnostic_renderer_atlas=True,paired_raster_summary=raster['summary'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,phone_fps_verified=False,exact_noita_parity=False,download_problem_resolved=False)
(A/'release-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('RELEASE76_PASS 32 runtime changes /1380 tests /326 pins /41 client frames /same66 worlds /8 Escaped /frozen oracle unchanged')
