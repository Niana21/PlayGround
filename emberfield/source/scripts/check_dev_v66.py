#!/usr/bin/env python3
"""Development evidence audit. A known route regression MUST block release."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v66';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda n:json.loads((A/n).read_text())
oldpins=json.loads((R/'artifacts/v65/compiled-inputs.json').read_text());pins=load('compiled-inputs.json')
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in oldpins.items()if sha(R/n)!=h}
constructor_only={'crates/game/src/'+n+'.rs'for n in ['cavern_biomes','cavern_look57','cavern_organic53','cavern_perf_tests','cavern_province55','cavern_reference60','cavern_regions56']}
expected=constructor_only|{'crates/game/src/cavern.rs','crates/game/src/cavern_art52.rs','crates/sim/src/cave.rs','crates/sim/src/cave_ecology.rs','crates/sim/src/cave_creatures.rs','crates/sim/src/cave_ecology_tests.rs'}
assert changed==expected,changed^expected
added=set(pins)-set(oldpins);assert added=={'crates/game/src/cavern_cover_lab66.rs','crates/game/src/cavern_view66.rs','crates/game/src/cavern_view_reference65.rs','crates/sim/src/cave_sight66.rs','crates/sim/examples/ecology_audit66.rs','crates/sim/examples/reference66/ecology65.rs'},added
assert not set(oldpins)-set(pins)
archive=P/'EMBERFIELD-0.65.0-source.zip'
with ZipFile(archive)as z:
 assert z.testzip()is None
 for n in constructor_only:
  # Only construction syntax changed; whitespace is formatter-owned.
  current=re.sub(r'Paint::new\(([^()]+)\)',r'Paint { data: \1 }',(R/n).read_text())
  assert re.sub(r'\s+','',current)==re.sub(r'\s+','',z.read(n).decode()),n
 assert (R/'crates/sim/examples/reference66/ecology65.rs').read_bytes()==z.read('crates/sim/src/cave_ecology.rs')
 old=z.read('crates/game/src/cavern.rs').decode();new=(R/'crates/game/src/cavern.rs').read_text()
 def part(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
 assert part(old,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')==part(new,'#[derive(Resource)]\nstruct DrawCache','// Granular deposits')
 assert part(old,'fn draw_terrain(', '#[cfg(test)]\nfn material_finish').replace('Paint { data: bytes }','Paint::new(bytes)')==part(new,'fn draw_terrain(', '#[cfg(test)]\nfn material_finish')
assets=[n for n in oldpins if n.startswith('assets/')];assert all(oldpins[n]==pins[n]for n in assets)
# Complete generation result equality: no new walls/platforms/rewards/enemies.
gen=load('generation-audit.json');oldgen=json.loads((R/'artifacts/v65/generation-audit.json').read_text());assert gen==oldgen and len(gen['maps'])==66 and gen['generator_version']==13
s=(A/'tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)));assert tests==1147 and 'FAILED'not in s
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log','build-desktop.log','build-android-native.log']:
 text=(A/n).read_text();assert 'Finished'in text and 'error:'not in text,n
native=load('android-native.json');assert native['status']=='PASS'and native['desktop_hooks_absent']and native['published65_apk_unchanged']
for n in ['ecology-cpu.json','view-cpu.json']:assert load(n)['status']=='PASS'
review=load('manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==24
frames=[]
for p in sorted((R/'reports/v0.66-dev').glob('*checks.json')):
 j=json.loads(p.read_text());assert j['binary_sha256']==review['binary_sha256']and not j['physical_android_tested']and not j['minimum_120fps_verified'];frames+=j['frames']
for f in frames:assert sha(R/f['file'])==f['sha256'],f['file']
assert {f['file']:f['sha256']for f in frames}=={f['file']:f['sha256']for f in review['frames']}
assert len(frames)==24 and {str(p.relative_to(R))for p in(R/'reports/v0.66-dev').glob('*.png')}=={f['file']for f in frames}
b=Path('/var/tmp/ember-v33-target/debug/emberfield');assert sha(b)==review['binary_sha256']
for row in review['rejected_capture_archives']:
 assert sha(R/row['file'])==row['sha256']
 with ZipFile(R/row['file'])as z:assert z.testzip()is None and json.loads(z.read('rejection.json'))['status']=='REJECTED'
cover=json.loads((R/'reports/v0.66-dev/cover-checks.json').read_text());assert cover['status']=='PASS'and cover['terrain_opened_by_actual_spark']and cover['full_telegraph_before_actual_hostile_projectile']and cover['no_free_cache']
combat=json.loads((R/'reports/v0.66-dev/combat-material-checks.json').read_text());assert len(combat['frames'])==16 and len(combat['checks'])==5 and next(c for c in combat['checks']if c['mode']=='wash')['real_flask_extinguished']
routes=re.findall(r'SEED .* OUTCOME .*',(A/'routes.log').read_text());assert len(routes)==8 and all('OUTCOME Escaped'in s for s in routes)
oldroutes=re.findall(r'SEED .* OUTCOME .*',(R/'artifacts/v65/routes.log').read_text())
nat=load('natural-exploration.json');oldnat=json.loads((R/'artifacts/v65/natural-exploration.json').read_text());assert len(nat['all_attempts'])==len(oldnat['all_attempts'])==7
passed=lambda j:{a['seed']for a in j['all_attempts']if a['passed']}
lost=sorted(passed(oldnat)-passed(nat));gained=sorted(passed(nat)-passed(oldnat))
# The example's own permissive PASS threshold is NOT the release criterion.
blocked=bool(lost)or len(passed(nat))<len(passed(oldnat))
assert blocked and lost==[2,42],(blocked,lost)
apk=P/'EMBERFIELD-0.65.0.apk';assert sha(apk)=='e2ffbcc5212e05b08553ed808ae133a0cbf9ac455fbc26e810712fa4ac4dd1c6'
r=dict(development_checkpoint='66',status='DEV_CHECKS_RECORDED_RELEASE_BLOCKED',release_ready=False,published_apk='0.65.0 unchanged',published_apk_sha256=sha(apk),tests=tests,new_tests=20,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),new_inputs=sorted(added),unchanged_resource_files=len(assets),generation_worlds_exactly_equal_to65=66,terrain_kernel_and_cache_preserved=True,main_routes_escaped=8,main_route_terminal_rows_exact=(routes==oldroutes),natural_roundtrips_before=len(passed(oldnat)),natural_roundtrips_after=len(passed(nat)),natural_attempts=7,lost_successful_pilot_seeds=lost,gained_successful_pilot_seeds=gained,regression_cause_established=False,final_reviewed_frames=24,frame_binary_sha256=review['binary_sha256'],android_native_compile_only=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['No published/signed/re-audited66 APK. Version metadata intentionally still65 in development source.','Anchor-gated meaningful objects, not pixel FOV/fog/occluded global light.','Successful detours may replan more often; no global AI budget.','CPU open-space and64-visible-actor cases show added cost; no general FPS improvement claim.','Natural pilot regression2/7vs4/7blocksrelease; cause not established.','Rejected capture drivers retained, no gameplay buffs used in retry.'])
(A/'development-audit.json').write_text(json.dumps(r,ensure_ascii=False,indent=2)+'\n');print(json.dumps(r,ensure_ascii=False,indent=2))
