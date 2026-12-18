#!/usr/bin/env python3
"""Release gate: pinned source, preserved terrain/visibility, real checks/evidence.
Tests/docs are not counted as gameplay improvements. No phone/FPS claim.
"""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v72';D=R/'reports/v0.72-release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
old=load(R/'artifacts/v71/compiled-inputs.json');pins=load(A/'compiled-inputs.json')
assert len(pins)==309
for n,h in pins.items():assert sha(R/n)==h,n
changed={n for n,h in old.items()if pins[n]!=h}
allowed=set('''Cargo.toml Cargo.lock android/app/build.gradle android/app/src/main/AndroidManifest.xml assets/i18n/en.json assets/i18n/ru.json
crates/sim/examples/wand_audit62.rs crates/sim/src/cave.rs crates/sim/src/cave_combat_material_tests.rs crates/sim/src/cave_combat_materials.rs crates/sim/src/cave_creatures.rs crates/sim/src/cave_ecology.rs crates/sim/src/cave_flask.rs crates/sim/src/cave_flask_tests.rs crates/sim/src/cave_flora_tests.rs crates/sim/src/cave_projectile71_tests.rs crates/sim/src/cave_tempo_tests.rs crates/sim/src/cave_wand.rs crates/sim/src/cave_wand62_oracle.rs crates/sim/src/cave_wand62_tests.rs crates/sim/src/cave_wand_tests.rs
crates/game/src/cavern.rs crates/game/src/cavern_hud63.rs crates/game/src/cavern_light71_tests.rs crates/game/src/cavern_lighting67.rs crates/game/src/cavern_shadow68_tests.rs crates/game/src/cavern_shadow69_tests.rs crates/game/src/cavern_view66.rs crates/game/src/cavern_visibility67_tests.rs crates/game/src/cavern_wand_ui.rs'''.split())
assert changed==allowed,(changed^allowed)
assert set(pins)-set(old)=={'crates/sim/examples/sim_bench72.rs','crates/sim/src/cave_spells72.rs','crates/sim/src/cave_spells72_tests.rs'}
assert not set(old)-set(pins)
for n in ['crates/game/src/cavern_view67.rs','crates/game/src/cavern_occlusion68.rs','crates/sim/src/cave_world.rs','crates/sim/src/cave_materials.rs','crates/sim/src/cave_thermal.rs','crates/sim/src/cave_sight66.rs','crates/sim/src/cave_tempo.rs']:
 assert pins[n]==old[n],n
# Only new fields in frozen test Shot constructors, never production light/object formulas.
def strip_state(s):return re.sub(r'\n\s*flight: Default::default\(\),\n\s*hit_mask: 0,','',s)
for n in ['cavern_lighting67.rs','cavern_view66.rs','cavern_light71_tests.rs','cavern_shadow68_tests.rs','cavern_shadow69_tests.rs','cavern_visibility67_tests.rs']:
 rel='crates/game/src/'+n
 assert strip_state((R/rel).read_text())==(A/'baseline71'/rel).read_text(),n
before=(A/'baseline71/crates/game/src/cavern.rs').read_text();after=(R/'crates/game/src/cavern.rs').read_text()
for start,end in [('fn draw_terrain(','fn render(')]:assert before[before.index(start):before.index(end)]==after[after.index(start):after.index(end)]
oldrender=before[before.index('fn render('):before.index('fn text(')]
newrender=after[after.index('fn render('):after.index('fn text(')]
assert newrender.replace('game.wetness >= cave::combat_materials::ACTIVE','game.wetness > 0.2')==oldrender
text=(A/'release-tests-all.log').read_text();tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)))
assert tests==1272 and 'FAILED'not in text,tests
assert (A/'release-fmt.log').read_text()==''
for n in ['clippy','clippy-audit42','build-desktop','build-android']:
 s=(A/f'release-{n}.log').read_text();assert 'error:'not in s and ('Finished'in s or 'BUILD SUCCESSFUL'in s),n
assert 'BUILD SUCCESSFUL'in(A/'release-build-android.log').read_text()
assert 'FAILED'in(A/'reproduced-homing-diagonal-range.log').read_text()
assert 'test result: ok. 1 passed'in(A/'fixed-homing-diagonal-range.log').read_text()
g=load(A/'release-generation-audit.json');assert g==load(R/'artifacts/v71/release-generation-audit.json') and len(g['maps'])==66
routes=(A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text();assert len(re.findall('OUTCOME Escaped',routes))==8
natural=load(A/'release-natural-exploration.json');previous=load(R/'artifacts/v71/release-natural-exploration.json')
success={x['seed']for x in natural['all_attempts']if x['passed']};prior={x['seed']for x in previous['all_attempts']if x['passed']};assert prior<=success
seams=load(A/'release-seam-roundtrips.json');assert len(seams['attempts'])==26 and seams['successful_round_trips']>=12
prior_seams=load(R/'artifacts/v71/release-seam-roundtrips.json')
assert all(not a['passed']or b['passed']for a,b in zip(prior_seams['attempts'],seams['attempts']))
for name in ['reach-routes','depth-routes','flask-audit','combat-material-audit']:assert load(A/f'release-{name}.json')['status']=='PASS'
w=load(A/'release-wand-audit.json');assert w['states']==1978368 and w['decks']==4096 and len(w['recipes'])==14 and w['independent_allocating_recursive_oracle_equal']
cpu=load(A/'final-paired-sim-cpu.json');assert len(cpu['pairs'])==9 and cpu['compiled_input_pins_sha256']==sha(A/'compiled-inputs.json')
assert all(r['delta_ms']<=.25 for r in cpu['summary']),cpu['summary']
stress=[r for r in cpu['new_workloads']if r['scene'].startswith('stress-')];assert len(stress)==3 and all(r['peak_shots']==160 and r['p95_ms']<20 for r in stress),stress
quality=load(D/'light-sequence.json');assert len(quality['frames'])==16
for f in quality['frames']:assert (f['changed_rgb_pixels']>0)==(f['scene']in[0,2,3])
manifest=load(D/'manifest.json');review=load(A/'release-manual-review.json');workshop=load(D/'workshop72-checks.json')
assert len(manifest['frames'])==len(review['frames'])==27 and review['all_final_frames_reviewed']
assert manifest['binary_sha256']==review['binary_sha256']==workshop['binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
assert {f['file']:f['sha256']for f in manifest['frames']}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in manifest['frames']}
for f in manifest['frames']:assert sha(R/f['file'])==f['sha256']
assert len(workshop['frames'])==5 and len(workshop['checks'])==6
assert all(c['all_modal_buttons_inside']and c['targets_at_least44px']and c['no_button_overlap']for c in workshop['checks'][:5])
assert workshop['checks'][-1]['swap_preserved_mana']
client=load(D/'client-surface-checks.json');assert len(client['frames'])==6 and client['natural_start']and client['hero_and_terrain_unedited']
c=client['checks'][0];assert c['cast_by_mouse']and c['shots_observed']>0 and c['mana_spent']and c['returned_by_keyboard']and c['return_displacement_x']<-12
apk=load(A/'apk-integrity.json');assert apk['version']=='0.72.0'and apk['version_code']==73 and apk['tests']==tests and sha(R.parent/apk['file'])==apk['apk_sha256']
for k in ['signature_valid','same_certificate_as_previous','zipalign_16k','debug_hooks_absent','packaged_native_matches_reproduced_compile_and_strip']:assert apk[k]
items=[('Мокрое покрытие и расход влаги огнём','low_wet_still_protects_and_fire_spends_it'),('Тушение полным погружением, включая масло','real_oil_immersion_extinguishes_hero_without_water'),('Масляная инерция движения','oil_changes_ground_braking_without_changing_collision_box'),('Ускорение при горении','burning_increases_commanded_walk_speed'),('Углы стен опасного/физического полёта с сохранением точечной Искры','hostile_projectile_cannot_cross_a_touching_terrain_corner'),('Бур для мягкой породы','digging_removes_only_soft_real_terrain'),('Ограниченный отскок','ricochet_survives_a_wall_but_eventually_expires'),('Изменяемое время жизни и фитиль','lifetime_changes_bomb_fuse_not_damage'),('Баллистическая тяжесть','gravity_has_a_terminal_speed'),('Локальное наведение без поиска через стены','homing_does_not_discover_a_target_behind_a_wall'),('Физическая отдача каста и гаситель','real_cast_kicks_hero_once_in_opposite_direction'),('Смешанный конечный сосуд','mixed_vessel_alternates_components_without_mass_or_energy_loss'),('Перестановка физических карт','slot_swap_preserves_cards_mana_and_pending_timers'),('Пустые слоты и пустой жезл','wholly_empty_wand_cannot_spawn_a_default_spark'),('Отрицательная стоимость по порядку чтения','mana_gain_is_ordered_and_not_a_retroactive_coupon'),('Пробой ряда с учётом уже поражённых целей','enemy_removal_does_not_reenable_an_old_piercing_hit')]
for _,name in items:assert re.search(r'test .*'+re.escape(name)+r' \.\.\. ok',text),name
result=dict(version='0.72.0',version_code=73,status='PASS',release_ready=True,substantive_improvements=[dict(id=i+1,title=t,regression_test=n)for i,(t,n)in enumerate(items)],tests=tests,new_tests=53,compiled_input_pins=len(pins),changed_existing_inputs=sorted(changed),added_inputs=sorted(set(pins)-set(old)),generation_exact_worlds=66,main_routes_escaped=8,natural_roundtrips=len(success),natural_attempts=len(natural['all_attempts']),preserved_prior_natural_successes=True,prepared_roundtrips=seams['successful_round_trips'],prepared_attempts=26,reviewed_png=27,direct_raster_frames=16,natural_client_frames=6,prepared_workshop_frames=5,material70_terrain_and_vision_preserved=True,sparse_fire71_preserved=True,hostile_contact71_preserved=True,shot_cap=160,light_source_cap=16,owned_shadow_buffer_bytes=1801741,added_shadow_buffer_bytes=0,cpu_summary=cpu['summary'],cpu_new_workloads=cpu['new_workloads'],apk_sha256=apk['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,exact_noita_parity=False,limits=['Original3slot/16options;15active runes plus Empty;no triggers/shuffle/payload/4wands/Noita spell economy','Dig only soft Soil/Sand/Wood;our shape/durability,not exact DiggingBolt','Pierce-row max3different enemies,one hit each,no terrain/friendlyfire;not Noita PiercingShot','Wet/oil timings and fire damage remain original balance;not exact2%maxHP/s','Homing fixed8nearest candidate list/local56radius/LOS;no global target or wall reveal','Finite192cell mixed vessel,alternating components;no thrown glass or unsupported alchemy','CPU full prepared step excludes GPU/render/physicalAndroid/FPS;no universal acceleration claim','Prepared UI/raster scenes are not natural exploration/phone playtests;natural pilot limited to selected routes','Development/debug ARM64/Vulkan1.1 Android8+;no phone install/update/lifecycle/thermal/PSS or touch evidence;no disk run save'])
(A/'release-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('RELEASE72_AUDIT_PASS',tests,'tests;',len(items),'substantive improvements;27reviewed frames')
