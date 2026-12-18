#!/usr/bin/env python3
"""Strict71: actual sparse-light correctness, narrow hostile fix, immutable70terrain/world."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v71';D=R/'reports/v0.71-release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
pins=load(A/'compiled-inputs.json');old=load(A/'baseline70.json')['compiled_inputs'];assert len(pins)==306
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in old.items()if pins[n]!=h}
expected={'Cargo.lock','Cargo.toml','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/en.json','assets/i18n/ru.json','crates/game/src/cavern.rs','crates/game/src/cavern_lighting67.rs','crates/sim/src/cave.rs'}
assert changed==expected,changed^expected
assert set(pins)-set(old)=={'crates/game/src/cavern_light71_tests.rs','crates/game/src/light71_reference70.rs','crates/sim/src/cave_projectile71_tests.rs'}
assert not set(old)-set(pins)
for n,h in old.items():
 if (n.startswith('crates/sim/')and n!='crates/sim/src/cave.rs')or(n.startswith('assets/')and not n.startswith('assets/i18n/')):assert pins[n]==h,n
for n in ['cavern_view67','cavern_occlusion68','cavern_material70_tests','shadow70_reference_view69','cavern_shadow69_tests','cavern_view66']:
 name='crates/game/src/'+n+'.rs';assert pins[name]==old[name]
for name,source in [('cavern.rs','crates/game/src/cavern.rs'),('cave.rs','crates/sim/src/cave.rs'),('cavern_lighting67.rs','crates/game/src/cavern_lighting67.rs'),('Cargo.lock','Cargo.lock')]:assert sha(A/'baseline70'/name)==old[source]
original=(A/'baseline70/cavern_lighting67.rs').read_text().split('\n#[cfg(test)]\nmod tests')[0]
assert original.strip()==(R/'crates/game/src/light71_reference70.rs').read_text().strip()
added='\n#[cfg(test)]\n#[allow(dead_code)]\n#[path = "light71_reference70.rs"]\nmod light71_reference70;\n'
after=(R/'crates/game/src/cavern.rs').read_text();assert after.count(added)==1
assert after.replace(added,'')==(A/'baseline70/cavern.rs').read_text()
# Every production simulation byte except the single bounded hit-visibility guard is70.
after=(R/'crates/sim/src/cave.rs').read_text();decl='\n#[cfg(test)]\n#[path = "cave_projectile71_tests.rs"]\nmod projectile71_tests;\n'
assert after.count(decl)==1
fixed='''                    if (self.pos - shot.pos).length_sq() < 35.
                        && flask::visible(&self.field, shot.pos, self.pos)
                    {'''
assert after.count(fixed)==1
assert after.replace(decl,'').replace(fixed,'                    if (self.pos - shot.pos).length_sq() < 35. {')==(A/'baseline70/cave.rs').read_text()
assert (R/'Cargo.lock').read_text()==(A/'baseline70/Cargo.lock').read_text().replace('version = "0.70.0"','version = "0.71.0"')
text=(A/'release-tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)));assert tests==1219 and 'FAILED'not in text,tests
for n in ['reproduced-sparse-fire.log','reproduced-hostile-no-body-overlap.log']:assert 'FAILED'in(A/n).read_text()
assert (A/'release-fmt.log').read_text()==''
for name in ['clippy','clippy-audit42','build-desktop','build-android']:
 s=(A/f'release-{name}.log').read_text();assert 'error:'not in s and ('Finished'in s or 'BUILD SUCCESSFUL'in s),name
assert 'BUILD SUCCESSFUL'in(A/'release-build-android.log').read_text()
g=load(A/'release-generation-audit.json');assert g==load(R/'artifacts/v70/release-generation-audit.json')and len(g['maps'])==66
routes=(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text();assert len(re.findall('OUTCOME Escaped',routes))==8
natural=load(A/'release-natural-exploration.json');previous=load(R/'artifacts/v70/release-natural-exploration.json');assert len(natural['all_attempts'])==7
success={x['seed']for x in natural['all_attempts']if x['passed']};previous_success={x['seed']for x in previous['all_attempts']if x['passed']};assert previous_success<=success
seams=load(A/'release-seam-roundtrips.json');assert len(seams['attempts'])==26 and seams['successful_round_trips']>=12
for name in ['reach-routes','depth-routes','flask-audit','combat-material-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
assert load(A/'release-wand-audit.json')['states']==165669
cpu=load(A/'release-light-cpu.json');assert len(cpu['scenes'])==7 and cpu['pairs']==15 and cpu['frames_per_sample']==16
assert all(s['owned_before']==s['owned_after']==1801741 for s in cpu['scenes'])
# Absolute budgets were recorded before final results: cold/dense/hidden+0.20ms,
# added sparse-light work+0.60ms. Not a claim of zero-cost or phone frame time.
assert all(s['after71_p50']<=s['before70_p50']+(.20 if s['mode']in[0,1,3]else .60) for s in cpu['scenes'])
quality=load(D/'light-sequence.json');assert len(quality['frames'])==16
for f in quality['frames']:
 assert (f['changed_rgb_pixels']>0)==(f['scene']in[0,2,3])
 assert f['after_sources']<=16 and f['before_sources']<=16
manifest=load(D/'manifest.json');review=load(A/'release-manual-review.json');assert manifest['version']=='0.71.0'and manifest['status']=='PASS'
assert len(manifest['frames'])==len(review['frames'])==22 and review['all_final_frames_reviewed']
assert manifest['direct_raster_frames']==16 and manifest['natural_client_frames']==6
assert manifest['binary_sha256']==review['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
assert manifest['raster_test_binary_sha256']==review['raster_test_binary_sha256']==sha(Path(manifest['raster_test_binary_file']))
assert {f['file']:f['sha256']for f in manifest['frames']}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in manifest['frames']}
for f in manifest['frames']:
 assert sha(R/f['file'])==f['sha256'];expected=manifest['binary_sha256']if f.get('capture_kind','').startswith('actual-Linux-client')else manifest['raster_test_binary_sha256'];assert f['capture_binary_sha256']==expected
client=load(D/'client-surface-checks.json');assert len(client['frames'])==6 and client['natural_start']and client['hero_and_terrain_unedited']
c=client['checks'][0];assert c['cast_by_mouse']and c['shots_observed']>0 and c['mana_spent']and c['returned_by_keyboard']and c['return_displacement_x']<-12
apk=load(A/'apk-integrity.json');assert apk['version']=='0.71.0'and apk['version_code']==72 and apk['tests']==tests and sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k],k
result=dict(version='0.71.0',version_code=72,status='PASS',release_ready=True,tests=tests,new_tests=16,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(set(pins)-set(old)),material70_vision_and_terrain_draw_unchanged=True,entity_current_and_temporal_visibility_unchanged=True,simulation_only_production_change='hostile contact <sqrt35 now requires same existing supercover as player hits',generator_ai_pilot_and_material_chemistry_unchanged=True,dense_preferred_lighting_exact70=True,sparse_fire_all64_bucket_positions_checked=True,same_tick_extinguish_and_geometry_reuse_checked=True,hostile_wall_hit_reproduced_without_body_overlap=True,generation_exact_worlds=66,main_routes_escaped=8,natural_roundtrips=len(success),natural_attempts=7,all_natural_attempt_results_identical_to70=natural['all_attempts']==previous['all_attempts'],prepared_roundtrips=seams['successful_round_trips'],prepared_attempts=26,reviewed_png=22,direct_raster_frames=16,natural_client_frames=6,real_mouse_cast_and_keyboard_return_observed=True,owned_shadow_buffer_bytes=1801741,added_shadow_buffer_bytes=0,light_source_cap=16,frame_binary_sha256=manifest['binary_sha256'],raster_test_binary_sha256=manifest['raster_test_binary_sha256'],apk_file=apk['file'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Exact sparse-fire fallback costs CPU; added p50absolute budgets0.20/0.60ms, no universal acceleration claim.','CPU scope Vision+Lighting, excludes terrain/object/shade/UI/GPU/fullframe/phone and hostile query cost.','No extra large masks/Vec; same12hot+4shotcap, one representative per worldbucket,not Noita shader reconstruction.','Strict player-current LOS differs from Noita Light reconnaissance and unpicked wand glow.','16prepared raster comparisons use frozen70Lighting buffers,not70executable;6Linuxinput frames are not hostile-combat visual proof or full route.','No new biomes/chemistry/fullDeckHandDiscard/oxygen system; audit openly records gaps and deferred balance changes.','Development/debug APK; no phone/emulator install/update,multitouch,lifecycle,PSS,thermal or FPS evidence.'])
(A/'release-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('RELEASE71_AUDIT_PASS',json.dumps(result,ensure_ascii=False))
