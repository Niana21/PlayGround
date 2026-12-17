#!/usr/bin/env python3
"""Final evidence gate: executed facts, not a claim of Android testing."""
from pathlib import Path
import json,hashlib,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v73';B=R/'artifacts/v72'
load=lambda p:json.loads(p.read_text())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=load(A/'apk-integrity.json');f=load(A/'feature-ledger.json');pins=load(A/'compiled-inputs.json')
assert i['tests']==1301 and i['compiled_input_pins_verified']==315
assert len(f['substantive_features'])==22 and len(f['baseline_reproduced_bugs'])==6 and len(f['deepened_mechanics'])==6
for n,h in pins.items():assert sha(R/n)==h,n
before=(A/'bugs-before.log').read_text();after=(A/'release-tests-all.log').read_text()
for bug in f['baseline_reproduced_bugs']:
 t=bug['regression_test'];assert re.search(r'test .*'+t+r' \.\.\. FAILED',before),t;assert re.search(r'test .*'+t+r' \.\.\. ok',after),t
assert '1 passed; 6 failed' in before
for name in ['clippy','clippy-audit42','tests-all','light-cpu','light-sequence','build-desktop','generation-audit','routes','routes-safe','natural-exploration','seam-roundtrips','reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit','build-android']:
 p=A/f'release-{name}.log';assert p.is_file() and p.stat().st_size>0,name
 assert not re.search(r'^error(?:\[|:)',p.read_text(),re.M),name
assert (A/'release-fmt.log').read_text()==''
gen=load(A/'release-generation-audit.json');oldgen=load(B/'release-generation-audit.json')
assert len(gen['maps'])==66 and gen['all_actor_samples_clear']
assert gen['maps']==oldgen['maps'],'Generator fingerprints/actors changed'
natural=load(A/'release-natural-exploration.json');oldnatural=load(B/'release-natural-exploration.json')
assert {x['seed']for x in oldnatural['all_attempts']if x['passed']}<={x['seed']for x in natural['all_attempts']if x['passed']}
seam=load(A/'release-seam-roundtrips.json');oldseam=load(B/'release-seam-roundtrips.json')
assert len(seam['attempts'])==26 and all(not x['passed']or y['passed']for x,y in zip(oldseam['attempts'],seam['attempts']))
for name in ['reach-routes','depth-routes','wand-audit','combat-material-audit','flask-audit']:
 assert load(A/f'release-{name}.json')['status']=='PASS'
w=load(A/'release-wand-audit.json');assert w['decks']==4096 and w['states']==1978368 and w['independent_allocating_recursive_oracle_equal']
assert len(re.findall('OUTCOME Escaped',(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()))==8
captures=load(R/'reports/v0.73-release/client-checks.json');assert len(captures['frames'])==25
for frame in captures['frames']:assert sha(R/frame['file'])==frame['sha256']
assert captures['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
for check in captures['checks']:
 assert check['modal_buttons_inside']and check['modal_targets_min44']and check['no_checked_button_overlap']
review=load(A/'release-manual-review.json');assert review['capture_manifest_sha256']==sha(R/'reports/v0.73-release/client-checks.json')
bench=load(A/'paired-sim-cpu.json');assert len(bench['pairs'])==9 and len(bench['summary'])==6
assert bench['compiled_input_pins_sha256']==sha(A/'compiled-inputs.json')
report=dict(version='0.73.0',version_code=74,status='PASS',release_ready=True,substantive_improvements=f['substantive_features'],confirmed_baseline_fixes=f['baseline_reproduced_bugs'],deepened_mechanics=f['deepened_mechanics'],tests=1301,compiled_input_pins=315,actual_linux_captures=25,worlds_checked_unchanged=66,main_routes_escaped=8,natural_roundtrips=natural['successful_natural_roundtrips'],natural_attempts=7,previous_natural_roundtrips=oldnatural['successful_natural_roundtrips'],prepared_roundtrips=seam['successful_round_trips'],prepared_attempts=26,all_previously_successful_attempts_preserved=True,wand_decks=w['decks'],wand_oracle_states=w['states'],paired_cpu_summary=bench['summary'],paired_cpu_not_rendering_or_android_fps=True,apk_sha256=i['apk_sha256'],rejected_changes=f['rejected_changes'],physical_android_tested=False,exact_noita_parity=False,download_problem_resolved=False,limits=f['known_limits'],evidence_hashes={str(p.relative_to(R)):sha(p)for p in sorted(A.glob('release-*.log'))})
(A/'release-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('RELEASE73_AUDIT_PASS: 22 features / 6 reproduced fixes / 6 mechanics / 1301 tests / 315 pins / 25 actual client captures')
