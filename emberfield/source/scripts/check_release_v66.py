#!/usr/bin/env python3
"""Release66: fail closed on a lost published65 natural-pilot success."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v66'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda a,n:json.loads((R/a/n).read_text())
pins=load('artifacts/v66','compiled-inputs.json');old=load('artifacts/v65','compiled-inputs.json')
for n,h in pins.items():assert sha(R/n)==h,n
constructors={'crates/game/src/'+n+'.rs'for n in ['cavern_biomes','cavern_look57','cavern_organic53','cavern_perf_tests','cavern_province55','cavern_reference60','cavern_regions56']}
changed={n for n,h in old.items()if sha(R/n)!=h}
expected=constructors|{'crates/game/src/cavern.rs','crates/game/src/cavern_art52.rs','crates/sim/src/cave.rs','crates/sim/src/cave_ecology.rs','crates/sim/src/cave_creatures.rs','crates/sim/src/cave_ecology_tests.rs','Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json'}
assert changed==expected,changed^expected
added=set(pins)-set(old);assert added=={'crates/game/src/cavern_cover_lab66.rs','crates/game/src/cavern_view66.rs','crates/game/src/cavern_view_reference65.rs','crates/sim/src/cave_sight66.rs','crates/sim/examples/ecology_audit66.rs','crates/sim/examples/reference66/ecology65.rs'},added
assert not set(old)-set(pins)
base=A/'baseline65'
for n in changed:
 p=base/n
 if p.exists():assert sha(p)==old[n],n
for n in constructors:
 current=re.sub(r'Paint::new\(([^()]+)\)',r'Paint { data: \1 }',(R/n).read_text())
 assert re.sub(r'\s+','',current)==re.sub(r'\s+','',(base/n).read_text()),n
b=(base/'crates/game/src/cavern.rs').read_text();n=(R/'crates/game/src/cavern.rs').read_text()
def part(s,a,z):return s[s.index(a):s.index(z,s.index(a))]
assert part(b,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')==part(n,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')
assert part(b,'fn draw_terrain(', '#[cfg(test)]\nfn material_finish').replace('Paint { data: bytes }','Paint::new(bytes)')==part(n,'fn draw_terrain(', '#[cfg(test)]\nfn material_finish')
resources=[n for n in old if n.startswith('assets/')and n not in changed];assert all(old[n]==pins[n]for n in resources)
g=load('artifacts/v66','generation-audit.json');assert g==load('artifacts/v65','generation-audit.json')and len(g['maps'])==66 and g['generator_version']==13
text=(A/'tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)));assert tests==1146 and 'FAILED'not in text
assert (A/'fmt.log').read_text()==''
for name in ['clippy.log','clippy-audit42.log','build-desktop.log','build-android.log']:
 t=(A/name).read_text();assert 'error:'not in t and ('Finished'in t or 'BUILD SUCCESSFUL'in t),name
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text()
route=re.findall(r'SEED .* OUTCOME .*',(A/'routes.log').read_text());assert len(route)==8 and all('OUTCOME Escaped'in s for s in route)
nat=load('artifacts/v66','natural-exploration.json');before=load('artifacts/v65','natural-exploration.json')
passed=lambda j:{a['seed']for a in j['all_attempts']if a['passed']}
assert len(nat['all_attempts'])==len(before['all_attempts'])==7
assert passed(nat)>=passed(before)and len(passed(nat))>=4,(passed(nat),passed(before))
# The pilot itself, case list, resource rules and attempt limit must not be weakened.
for f in ['crates/sim/examples/seam_explore65.rs','crates/sim/examples/seam_route65.rs','crates/sim/src/cave_tempo.rs','crates/sim/src/cave_world.rs']:
 assert pins[f]==old[f],f
sr=load('artifacts/v66','seam-roundtrips.json');assert len(sr['attempts'])==26 and sr['successful_round_trips']>=12
for name in ['flask-audit.json','combat-material-audit.json','reach-routes.json','depth-routes.json']:
 assert load('artifacts/v66',name)['status']=='PASS',name
assert load('artifacts/v66','wand-audit.json')['states']==165669
cpu=load('artifacts/v66','ecology-cpu.json');assert cpu['status']=='PASS'
# Source policy verification: the new release deliberately retains65 replanning.
s=(R/'crates/sim/src/cave_ecology.rs').read_text();assert 'foe.rethink <= 0.0001 || reached'in s
assert '&& f.line_clear(a, b)' in (R/'crates/sim/src/cave_sight66.rs').read_text()
review=load('artifacts/v66','manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==19
frames=[]
for p in sorted((R/'reports/v0.66-cover').glob('*checks.json')):
 j=json.loads(p.read_text());assert j['version']=='0.66.0'and j['binary_sha256']==review['binary_sha256']
 assert not j['physical_android_tested']and not j['minimum_120fps_verified'];frames+=j['frames']
assert len(frames)==19
for f in frames:assert sha(R/f['file'])==f['sha256'],f['file']
assert {f['file']:f['sha256']for f in frames}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in(R/'reports/v0.66-cover').glob('*.png')}=={f['file']for f in frames}
cover=load('reports/v0.66-cover','cover-checks.json');assert cover['status']=='PASS'and cover['no_free_cache']and cover['full_telegraph_before_actual_hostile_projectile']
combat=load('reports/v0.66-cover','combat-material-checks.json');assert len(combat['checks'])==4 and {c['mode']for c in combat['checks']}=={'dry','oil','wet','guard'}
apk=load('artifacts/v66','apk-integrity.json');assert apk['version']=='0.66.0'and apk['version_code']==67 and apk['tests']==tests
assert sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k],k
r=dict(version='0.66.0',version_code=67,status='PASS',release_ready=True,tests=tests,new_tests=19,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(added),unchanged_resource_files=len(resources),generation_exact_worlds=66,terrain_kernel_and_cache_preserved=True,natural_successful_seeds=sorted(passed(nat)),natural_roundtrips=len(passed(nat)),natural_attempts=7,original_natural_pilot_and_limits_unchanged=True,prepared_roundtrips=sr['successful_round_trips'],prepared_attempts=26,main_routes_escaped=8,reviewed_png=19,frame_binary_sha256=review['binary_sha256'],apk_file=apk['file'],apk_sha256=apk['apk_sha256'],strict_supercover_and_failed_plan_backoff_deferred=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['Anchor-gated dynamic layer, not per-pixel FOV/fog or occluded global lighting.','65-compatible sampled rays retain subpixel/grazing limitations; strict supercover not released.','No new AI-search CPU reduction claimed; failed-plan throttle reverted.','Open-view64-actor layer can cost more; CPU kernel is not FPS/phone proof.','Same4/7selectednaturalpilot successes, not universal route or combat balance proof.','Client wash driver not accepted for66; simulator flask tests/audit pass, production flask code unchanged.','No phone/emulator install/update/touch/lifecycle/PSS/thermal proof; development/debug signing.'])
(A/'release-audit.json').write_text(json.dumps(r,ensure_ascii=False,indent=2)+'\n');print('RELEASE66_AUDIT_PASS',json.dumps(r,ensure_ascii=False))
