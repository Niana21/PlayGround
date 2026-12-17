#!/usr/bin/env python3
"""Release67 acceptance: no silent gameplay/route changes; evidence is release-only."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v67';D=R/'reports/v0.67-release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
pins=load(A/'compiled-inputs.json');old=load(A/'baseline66.json')['compiled_inputs']
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in old.items()if sha(R/n)!=h}
expected={'crates/game/src/cavern.rs','crates/game/src/cavern_view66.rs','crates/game/src/cavern_art52.rs','crates/game/src/cavern_hud63.rs','Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/en.json','assets/i18n/ru.json'}
assert changed==expected,changed^expected
added=set(pins)-set(old)
assert added=={'crates/game/src/'+n+'.rs'for n in ['cavern_view67','cavern_occlusion67','cavern_lighting67','cavern_visibility67_tests','cavern_raster66_reference']},added
assert len(pins)==290 and not set(old)-set(pins)
assert all(pins[n]==h for n,h in old.items()if n.startswith('crates/sim/'))
assert all(pins[n]==h for n,h in old.items()if n.startswith('assets/')and not n.startswith('assets/i18n/'))
base=(A/'baseline66/cavern.rs').read_text();current=(R/'crates/game/src/cavern.rs').read_text()
def part(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
assert part(base,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')==part(current,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')
frozen=(R/'crates/game/src/cavern_raster66_reference.rs').read_text().replace('pub(super) fn draw_terrain','fn draw_terrain')
assert part(base,'fn draw_terrain(', '#[cfg(test)]\nfn material_finish').strip()==frozen[frozen.index('fn draw_terrain('):].strip()
text=(A/'release-tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)))
assert tests==1172 and 'FAILED'not in text,tests
assert (A/'release-fmt.log').read_text()==''
for n in ['clippy','clippy-audit42','build-desktop','build-android']:
 t=(A/f'release-{n}.log').read_text();assert 'error:'not in t and ('Finished'in t or 'BUILD SUCCESSFUL'in t),n
assert 'BUILD SUCCESSFUL'in(A/'release-build-android.log').read_text()
g=load(A/'release-generation-audit.json');assert g==load(R/'artifacts/v66/generation-audit.json')and len(g['maps'])==66
route=(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()
assert len(re.findall('OUTCOME Escaped',route))==8
nat=load(A/'release-natural-exploration.json');before=load(R/'artifacts/v66/natural-exploration.json')
passed=lambda j:{a['seed']for a in j['all_attempts']if a['passed']}
assert len(nat['all_attempts'])==7 and passed(nat)==passed(before)=={0,1,2,42}
assert nat['all_attempts']==before['all_attempts']
sr=load(A/'release-seam-roundtrips.json');assert len(sr['attempts'])==26 and sr['successful_round_trips']>=12
for n in ['reach-routes','depth-routes','flask-audit','combat-material-audit']:assert load(A/f'release-{n}.json')['status']=='PASS',n
assert load(A/'release-wand-audit.json')['states']==165669
cpu=load(A/'release-raster-cpu.json');assert cpu['status']=='PASS'and len(cpu['scenes'])==8
assert all(s['light_sources']<=16 and s['vision_bytes']+s['lighting_bytes']<2*1024*1024 for s in cpu['scenes'])
frames=load(D/'manifest.json');review=load(A/'release-manual-review.json')
assert frames['version']=='0.67.0'and frames['status']=='PASS'and len(frames['frames'])==15
assert frames['binary_sha256']==review['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
assert review['all_final_frames_reviewed']and len(review['frames'])==15
assert frames['raster_test_binary_sha256']==review['raster_test_binary_sha256']==sha(Path(frames['raster_test_binary_file']))
for f in frames['frames']:
 expected_hash=frames['binary_sha256']if f['capture_kind'].startswith('actual-Linux-client')else frames['raster_test_binary_sha256']
 assert f['capture_binary_sha256']==expected_hash
assert {f['file']:f['sha256']for f in frames['frames']}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in frames['frames']}
for f in frames['frames']:assert sha(R/f['file'])==f['sha256'],f['file']
assert frames['direct_raster_frames']==11 and frames['natural_client_frames']==4
seq=load(D/'sequence.json');assert seq['frames'][0]['foe_center_alpha']==seq['frames'][-1]['foe_center_alpha']==0
lighting=load(D/'lighting-sequence.json');assert lighting['frames'][1]['warm_across_wall']==0 and lighting['frames'][3]['sources']==0
apk=load(A/'apk-integrity.json');assert apk['version']=='0.67.0'and apk['version_code']==68 and apk['tests']==tests
assert sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k],k
result=dict(version='0.67.0',version_code=68,status='PASS',release_ready=True,tests=tests,new_tests=26,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(added),simulation_ai_generation_and_gameplay_identical_to66=True,draw_cache_preserved=True,unlit_terrain_reference_pixel_exact=True,generation_exact_worlds=66,main_routes_escaped=8,natural_roundtrips=4,natural_attempts=7,natural_successful_seeds=[0,1,2,42],all_natural_attempt_results_identical_to66=True,prepared_roundtrips=sr['successful_round_trips'],prepared_attempts=26,reviewed_png=15,natural_client_frames=4,direct_raster_frames=11,frame_binary_sha256=frames['binary_sha256'],raster_test_binary_sha256=frames['raster_test_binary_sha256'],apk_file=apk['file'],apk_sha256=apk['apk_sha256'],light_source_cap=16,physical_android_tested=False,minimum_120fps_verified=False,limits=['Original first-surface shadowcasting, inward1-3px feather and55ms reveal: not Noita engine code or verified parity.','Dynamic pixels hide immediately on loss of sight; terrain uses separate memory/fade. No disk persistence of fog.','Two-tint local lights with12fire/4projectilecap; source/receiver require current sight; no GI, refraction or smoke volumes.','Extra CPU pass vs66; kernel reports are not full frame/GPU/phoneFPS and no universal speedup is claimed.','AI still uses66sampled body sight; rendering head/pixel sight can differ at marginal corners. No AI supercover/backoff change.','Prepared direct-raster scenes are not real-input gameplay. Only4natural Linux client frames this release.','Not installed on phone/emulator; no multitouch/lifecycle/update/PSS/thermal/FPS proof; development/debug APK.'])
(A/'release-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('RELEASE67_AUDIT_PASS',json.dumps(result,ensure_ascii=False))
