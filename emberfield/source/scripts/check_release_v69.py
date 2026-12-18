#!/usr/bin/env python3
"""Accept69 only from final pinned builds/captures, preserving explicit scope/limits."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v69';D=R/'reports/v0.69-release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
pins=load(A/'compiled-inputs.json');old=load(A/'baseline68.json')['compiled_inputs']
assert len(pins)==301
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in old.items()if pins[n]!=h}
expected={'Cargo.lock','Cargo.toml','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/en.json','assets/i18n/ru.json'}|{'crates/game/src/'+n+'.rs'for n in ['cavern','cavern_view67','cavern_lighting67','cavern_occlusion68','cavern_shadow68_tests']}
assert changed==expected,changed^expected
assert set(pins)-set(old)=={'crates/game/src/cavern_shadow69_tests.rs'}|{'crates/game/src/shadow69_reference/'+n+'.rs'for n in ['mod','view67','lighting67','occlusion68']}
assert not set(old)-set(pins)
for n,h in old.items():
 if n.startswith('crates/sim/')or(n.startswith('assets/')and not n.startswith('assets/i18n/')):assert pins[n]==h,n
for name in ['cavern','cavern_view67','cavern_lighting67','cavern_occlusion68']:
 assert sha(A/'baseline68'/(name+'.rs'))==old['crates/game/src/'+name+'.rs']
for name in ['view67','lighting67','occlusion68']:
 original=(A/'baseline68'/('cavern_'+name+'.rs')).read_text().split('\n#[cfg(test)]\nmod tests')[0].split('\n#[cfg(test)]\nmod visual_audit')[0]
 frozen=(R/'crates/game/src/shadow69_reference'/(name+'.rs')).read_text().replace('pub(crate)','pub(super)')
 assert original.strip()==frozen.strip(),name
part=lambda s,a,b:s[s.index(a):s.index(b,s.index(a))]
before=(A/'baseline68/cavern.rs').read_text();after=(R/'crates/game/src/cavern.rs').read_text()
assert part(before,'fn draw_terrain_lit(', '#[cfg(test)]\nfn material_finish')==part(after,'fn draw_terrain_lit(', '#[cfg(test)]\nfn material_finish')
assert part(before,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')==part(after,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')
text=(A/'release-tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)))
assert tests==1194 and 'FAILED'not in text,tests
assert (A/'release-fmt.log').read_text()==''
for name in ['clippy','clippy-audit42','build-desktop','build-android']:
 s=(A/f'release-{name}.log').read_text();assert 'error:'not in s and ('Finished'in s or 'BUILD SUCCESSFUL'in s),name
assert 'BUILD SUCCESSFUL'in(A/'release-build-android.log').read_text()
g=load(A/'release-generation-audit.json');assert g==load(R/'artifacts/v68/release-generation-audit.json')and len(g['maps'])==66
routes=(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text();assert len(re.findall('OUTCOME Escaped',routes))==8
natural=load(A/'release-natural-exploration.json');previous=load(R/'artifacts/v68/release-natural-exploration.json')
assert natural['all_attempts']==previous['all_attempts']and len(natural['all_attempts'])==7
assert {x['seed']for x in natural['all_attempts']if x['passed']}=={0,1,2,42}
seams=load(A/'release-seam-roundtrips.json');assert len(seams['attempts'])==26 and seams['successful_round_trips']>=12
for name in ['reach-routes','depth-routes','flask-audit','combat-material-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
assert load(A/'release-wand-audit.json')['states']==165669
cpu=load(A/'release-shadow-cpu.json');assert cpu['status']=='PASS'and len(cpu['scenes'])==8
assert all(s['owned_bytes']==1801741 and s['sources']<=16 for s in cpu['scenes'])
# Predetermined kernel budget for added terrain quality. No assertion about phone/full-frame FPS.
assert all(s['current69_p50']<=s['baseline68_p50']*1.15 for s in cpu['scenes']),'Kernel p50 budget exceeded15percent: investigate rather than hide regression'
quality=load(D/'quality-sequence.json');assert len(quality['frames'])==12 and quality['entity_mask_exact68']and quality['lighting_buffers_exact68']
assert all(f['changed_rgb_pixels']>0 for f in quality['frames'])
manifest=load(D/'manifest.json');review=load(A/'release-manual-review.json');assert manifest['version']=='0.69.0'and manifest['status']=='PASS'
assert len(manifest['frames'])==len(review['frames'])==18 and review['all_final_frames_reviewed']
assert manifest['direct_raster_frames']==12 and manifest['natural_client_frames']==6
assert manifest['binary_sha256']==review['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
assert manifest['raster_test_binary_sha256']==review['raster_test_binary_sha256']==sha(Path(manifest['raster_test_binary_file']))
assert {f['file']:f['sha256']for f in manifest['frames']}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in manifest['frames']}
for f in manifest['frames']:
 assert sha(R/f['file'])==f['sha256'];expected=manifest['binary_sha256']if f['capture_kind'].startswith('actual-Linux-client')else manifest['raster_test_binary_sha256'];assert f['capture_binary_sha256']==expected
client=load(D/'client-surface-checks.json');assert len(client['frames'])==6 and client['natural_start']and client['hero_and_terrain_unedited']
assert client['checks'][0]['cast_by_mouse']and client['checks'][0]['shots_observed']>0 and client['checks'][0]['mana_spent']and client['checks'][0]['returned_by_keyboard'] and client['checks'][0]['return_displacement_x']<-12
apk=load(A/'apk-integrity.json');assert apk['version']=='0.69.0'and apk['version_code']==70 and apk['tests']==tests and sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k],k
result=dict(version='0.69.0',version_code=70,status='PASS',release_ready=True,tests=tests,new_tests=9,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(set(pins)-set(old)),simulation_ai_generator_and_gameplay_identical_to68=True,entity_current_and_temporal_masks_exact68=True,lighting_buffers_exact68=True,terrain_transition_intentionally_changed=True,unlit_terrain_reference_pixel_exact=True,draw_cache_preserved=True,generation_exact_worlds=66,main_routes_escaped=8,natural_roundtrips=4,natural_attempts=7,all_natural_attempt_results_identical_to68=True,prepared_roundtrips=seams['successful_round_trips'],prepared_attempts=26,reviewed_png=18,direct_raster_frames=12,natural_client_frames=6,real_mouse_cast_and_keyboard_return_observed=True,owned_shadow_buffer_bytes=1801741,light_source_cap=16,frame_binary_sha256=manifest['binary_sha256'],raster_test_binary_sha256=manifest['raster_test_binary_sha256'],apk_file=apk['file'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Terrain4..10pxinward transition and176remembered ambience are original art decisions, not Noita engine parity or physical area-light shadows.','Dynamic visibility and actual warm/cool buffers intentionally unchanged from68. No GI, volumetric smoke, refraction or disk fog-save.','Added165888bytes of render cache versus68; exact snapshot still read each painted frame.','Paired CPU kernels include target/cache preparation but not terrain/object draw,GPU,presentation,fullframe or phoneFPS.','12prepared rasters include frozen68kernel comparison, not a frozen68executable.6actual Linux images cover entry/cast/return, not a complete combat route.','AI body/sample LOS unchanged; render head/pixel LOS can differ at marginal corners.','Development/debug APK; no phone/emulator install/update,touch,lifecycle,PSS,thermal or FPS proof.'])
(A/'release-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('RELEASE69_AUDIT_PASS',json.dumps(result,ensure_ascii=False))
