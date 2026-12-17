#!/usr/bin/env python3
"""Accept material-shadow70 only from its final frozen69 differential and actual builds."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v70';D=R/'reports/v0.70-release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
pins=load(A/'compiled-inputs.json');old=load(A/'baseline69.json')['compiled_inputs'];assert len(pins)==303
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in old.items()if pins[n]!=h}
expected={'Cargo.lock','Cargo.toml','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/en.json','assets/i18n/ru.json'}|{'crates/game/src/'+n+'.rs'for n in ['cavern','cavern_view67','cavern_occlusion68']}
assert changed==expected,changed^expected
assert set(pins)-set(old)=={'crates/game/src/cavern_material70_tests.rs','crates/game/src/shadow70_reference_view69.rs'}
assert not set(old)-set(pins)
for n,h in old.items():
 if n.startswith('crates/sim/')or(n.startswith('assets/')and not n.startswith('assets/i18n/')):assert pins[n]==h,n
for name in ['cavern','cavern_view67','cavern_occlusion68']:
 assert sha(A/'baseline69'/(name+'.rs'))==old['crates/game/src/'+name+'.rs']
original=(A/'baseline69/cavern_view67.rs').read_text().split('\n#[cfg(test)]\nmod tests')[0]
assert original.strip()==(R/'crates/game/src/shadow70_reference_view69.rs').read_text().strip()
part=lambda s,a,b:s[s.index(a):s.index(b,s.index(a))]
before=(A/'baseline69/cavern.rs').read_text();after=(R/'crates/game/src/cavern.rs').read_text()
assert part(before,'fn draw_terrain_lit(', '#[cfg(test)]\nfn material_finish')==part(after,'fn draw_terrain_lit(', '#[cfg(test)]\nfn material_finish')
assert part(before,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')==part(after,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')
# Actual production render order and mechanics unchanged: only test-module declarations differ.
added_reference='#[cfg(test)]\n#[allow(dead_code)]\n#[path = "shadow70_reference_view69.rs"]\nmod shadow70_reference_view69;\n'
added_tests='#[cfg(test)]\n#[path = "cavern_material70_tests.rs"]\nmod material70_tests;\n'
assert after.count(added_reference)==after.count(added_tests)==1
assert after.replace(added_reference,'').replace(added_tests,'')==before
assert pins['crates/game/src/cavern_lighting67.rs']==old['crates/game/src/cavern_lighting67.rs']
assert sha(A/'baseline69/Cargo.lock')==old['Cargo.lock']
assert (R/'Cargo.lock').read_text()==(A/'baseline69/Cargo.lock').read_text().replace('version = "0.69.0"','version = "0.70.0"')
text=(A/'release-tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)));assert tests==1203 and 'FAILED'not in text,tests
assert (A/'release-fmt.log').read_text()==''
for name in ['clippy','clippy-audit42','build-desktop','build-android']:
 s=(A/f'release-{name}.log').read_text();assert 'error:'not in s and ('Finished'in s or 'BUILD SUCCESSFUL'in s),name
assert 'BUILD SUCCESSFUL'in(A/'release-build-android.log').read_text()
g=load(A/'release-generation-audit.json');assert g==load(R/'artifacts/v69/release-generation-audit.json')and len(g['maps'])==66
routes=(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text();assert len(re.findall('OUTCOME Escaped',routes))==8
natural=load(A/'release-natural-exploration.json');previous=load(R/'artifacts/v69/release-natural-exploration.json');assert natural['all_attempts']==previous['all_attempts']and len(natural['all_attempts'])==7
assert {x['seed']for x in natural['all_attempts']if x['passed']}=={0,1,2,42}
seams=load(A/'release-seam-roundtrips.json');assert len(seams['attempts'])==26 and seams['successful_round_trips']>=12
for name in ['reach-routes','depth-routes','flask-audit','combat-material-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
assert load(A/'release-wand-audit.json')['states']==165669
cpu=load(A/'release-material-cpu.json');assert len(cpu['scenes'])==5 and cpu['pairs']==15 and cpu['frames_per_sample']==16
assert all(s['owned_vision_bytes_before']==s['owned_vision_bytes_after']for s in cpu['scenes'])
assert all(s['after70_p50']<=s['before69_p50']*1.10 for s in cpu['scenes']),'Predetermined kernel budget10percent exceeded; investigate'
quality=load(D/'material-sequence.json');assert len(quality['frames'])==12
assert all(f['changed_rgb_pixels']>0 and f['preserved_bulk_pixels']>0 and f['non_bulk_exact69']and f['entity_masks_exact69'] for f in quality['frames'])
manifest=load(D/'manifest.json');review=load(A/'release-manual-review.json');assert manifest['version']=='0.70.0'and manifest['status']=='PASS'
assert len(manifest['frames'])==len(review['frames'])==18 and review['all_final_frames_reviewed']
assert manifest['direct_raster_frames']==12 and manifest['natural_client_frames']==6
assert manifest['binary_sha256']==review['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
assert manifest['raster_test_binary_sha256']==review['raster_test_binary_sha256']==sha(Path(manifest['raster_test_binary_file']))
assert {f['file']:f['sha256']for f in manifest['frames']}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in manifest['frames']}
for f in manifest['frames']:
 assert sha(R/f['file'])==f['sha256'];expected=manifest['binary_sha256']if f.get('capture_kind','').startswith('actual-Linux-client')else manifest['raster_test_binary_sha256'];assert f['capture_binary_sha256']==expected
client=load(D/'client-surface-checks.json');assert len(client['frames'])==6 and client['natural_start']and client['hero_and_terrain_unedited']
c=client['checks'][0];assert c['cast_by_mouse']and c['shots_observed']>0 and c['mana_spent']and c['returned_by_keyboard']and c['return_displacement_x']<-12
apk=load(A/'apk-integrity.json');assert apk['version']=='0.70.0'and apk['version_code']==71 and apk['tests']==tests and sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k],k
result=dict(version='0.70.0',version_code=71,status='PASS',release_ready=True,tests=tests,new_tests=9,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(set(pins)-set(old)),simulation_ai_generator_and_gameplay_identical_to69=True,non_bulk_terrain_factors_exact69=True,bulk_material_rgb_preserved=True,entity_current_and_temporal_masks_exact69=True,lighting_code_unchanged=True,unlit_terrain_draw_unchanged=True,draw_cache_preserved=True,generation_exact_worlds=66,main_routes_escaped=8,natural_roundtrips=4,natural_attempts=7,all_natural_attempt_results_identical_to69=True,prepared_roundtrips=seams['successful_round_trips'],prepared_attempts=26,reviewed_png=18,direct_raster_frames=12,natural_client_frames=6,real_mouse_cast_and_keyboard_return_observed=True,owned_shadow_buffer_bytes=1801741,added_shadow_buffer_bytes=0,light_source_cap=16,frame_binary_sha256=manifest['binary_sha256'],raster_test_binary_sha256=manifest['raster_test_binary_sha256'],apk_file=apk['file'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Interior4cardinal opaque-neighbour rule is a custom material/fog policy, not Noita shader reconstruction.','Bulk mineral colours and cave contours more readable before exploration: intended user choice, not zero information change.','Air/liquid/gas/exposed rims preserve69fog, actual current+temporal entity masks exact69; no extra sources/glow/GI/refraction.','CPU measures Vision snapshot/update/shade only, not Lighting.prepare,terrain/object draw,GPU,fullframe or phoneFPS. Different scope from69kernel audit.','12prepared raster comparisons use frozen69Vision, not69executable.6actualLinux frames not a full combat route.','AI body/render head LOS distinction unchanged.','Development/debug APK, no physical Android/emulator install/update,multitouch,lifecycle,PSS,thermal or FPS evidence.'])
(A/'release-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('RELEASE70_AUDIT_PASS',json.dumps(result,ensure_ascii=False))
