#!/usr/bin/env python3
"""Independent final consistency audit, limited to the evidence actually collected."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import hashlib,json,re,base64,io,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v44';P=R.parent;D=R/'reports/v0.44-wands'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
i=load(A/'apk-integrity.json');d=load(A/'delivery.json');m=load(A/'manual-runtime-review.json');v=load(D/'runtime-checks.json');extra=load(D/'extra-checks.json');perf=load(A/'performance-summary.json')
assert i['version_code']==d['version_code']==45 and i['tests']==d['tests']==828
assert not i['physical_android_tested'] and not i['minimum_120fps_verified'] and not d['minimum_120fps_verified']
assert i['debug_hooks_absent'] and i['side_view_only'] and i['refresh_request_implemented'] and i['twin_sticks_implemented'] and not i['swappy_integrated']
assert i['signature_valid'] and i['zipalign_16k'] and i['packaged_native_matches_reproduced_compile_and_strip']
pins=load(A/'compiled-inputs.json');assert len(pins)==179
for n,h in pins.items():assert sha(R/n)==h,n
frames=v['frames']+extra['frames']
for name in ['touch-replay.json','touch-replay-safe.json']:
 replay=load(D/name);assert not replay['physical_android_tested']
 for key in ['simultaneous_move_flight_aim_fire_verified','aim_changed_up_to_down','third_finger_wand_switch_while_holding_both','end_and_cancel_release_verified']:assert replay[key],key
 assert replay['samples']==34
 frames+=replay['frames']
combat=load(D/'combat-checks.json');assert combat['warning_then_real_projectile_damage_verified'] and combat['hit_then_defeat_verified'] and combat['prepared_artificial_arena'] and not combat['physical_android_tested']
assert 'hp=91 ' in combat['checks'][1]['before'] and 'foehp=9 ' in combat['checks'][2]['before'] and 'foes=0 ' in combat['checks'][3]['before']
assert all(c['paused_to_flush_render_pipeline'] for c in combat['checks'])
frames+=combat['frames']
lab=load(D/'material-checks.json');assert lab['regional_water_counts_reported_not_closed_system'] and not lab['water_equivalent_conserved_in_lab'] and lab['regional_sand_counts_reported_not_closed_system'] and lab['prepared_artificial_lab'] and not lab['physical_android_tested'];frames+=lab['frames']
material=load(A/'material-audit.json');assert material['status']=='PASS' and len(material['scenes'])==5 and all(row['ticks']==360 for row in material['scenes']) and material['scratch_bytes']==258048
thermal=load(D/'thermal-live-checks.json');assert thermal['prepared_artificial_lab'] and not thermal['physical_android_tested'];frames+=thermal['frames']
blast=load(D/'blast-checks.json');assert blast['real_timed_fuse'] and blast['bedrock_survived'] and blast['rock_face_destroyed'] and blast['prepared_artificial_lab'] and not blast['physical_android_tested'];frames+=blast['frames']
wave=load(A/'blast-audit.json');assert wave['status']=='PASS' and wave['version']=='0.44.0' and len(wave['wave_scenes'])==24 and all(r['samples']==300 for r in wave['wave_scenes']) and len(wave['actual_blast_scenes'])==5 and wave['map_payload_bytes']==6962 and not wave['minimum_120fps_verified']
assert all(s['state']['shield']=='Bedrock' and s['state']['hp']=='100' for s in blast['states'])
assert blast['states'][0]['state']['shots']=='2' and blast['states'][1]['state']['shots']=='1' and blast['states'][2]['state']['shots']=='0' and blast['states'][2]['state']['rock']=='Air'
ecology=load(A/'ecology-audit.json');assert ecology['status']=='PASS' and ecology['version']=='0.44.0' and not ecology['minimum_120fps_verified']
assert len(ecology['local_detours'])==4 and all(s['ticks']==600 and s['reached_local_goal'] and s['no_body_intersection'] for s in ecology['local_detours'])
assert len(ecology['generated_worlds'])==6 and len(ecology['ordinary_world_runs'])==6
assert ecology['maximum_search_expansions']<=192 and ecology['queue_nodes']==625 and ecology['blocked_plan_cpu']['samples']==1000
for w in ecology['generated_worlds']:
 shares=[n/a for n,a in zip(w['soil'],w['rock_plus_soil'])];assert shares[0]>shares[1]>shares[2]
frozen=load(D/'frozen-checks.json');assert frozen['frozen_screens_equal'] and frozen['resumed_screen_changed'] and frozen['logged_skipped_rasters_at_least']>=120
assert frozen['binary_sha256']==v['binary_sha256'];frames+=frozen['frames']
assert Image.open(R/frozen['frames'][0]['file']).tobytes()==Image.open(R/frozen['frames'][1]['file']).tobytes()
flow=load(A/'flow-audit.json');assert flow['status']=='PASS' and flow['version']=='0.44.0' and not flow['minimum_120fps_verified'] and flow['persistent_heat_cache_bytes']==0
assert len(flow['scenes'])==6 and all(s['exact_cell_and_turn_equality_every_tick'] and s['ticks']==216 and s['reference41']['samples']==200 and s['optimized42']['samples']==200 for s in flow['scenes'])
assert sha(P/'EMBERFIELD-0.43.0.apk')==load(R/'artifacts/v43/apk-integrity.json')['apk_sha256']
fs=load(A/'flow-summary.json');assert len(fs['material_round_files'])==3 and len(fs['material_summary'])==6 and len(fs['sprite_rounds'])==3 and not fs['minimum_120fps_verified']
for file in fs['material_round_files']:
 run=load(A/file);assert len(run['scenes'])==6 and all(s['exact_cell_and_turn_equality_every_tick'] for s in run['scenes'])
assert all(r['samples_each']==300 for r in fs['sprite_rounds'])
assert perf['linux_loop']['binary_sha256']==v['binary_sha256']
clock=load(D/'clock-checks.json');assert clock['normal_and_delayed_clock_rate_verified'] and clock['prepared_empty_strip'] and not clock['physical_android_tested']
assert clock['binary_sha256']==v['binary_sha256'];assert len(clock['scenes'])==2 and all(27.5<=s['observed_simulation_hz']<=31.5 and s['discarded_ms']<=50 for s in clock['scenes'])
assert clock['scenes'][1]['forced_frame_delay_ms']==160 and clock['scenes'][1]['observed_loop_hz']<10;frames+=clock['frames']
old=load(A/'tempo-baseline42.json');new=load(A/'tempo-audit.json');assert old['version']=='0.42.0' and new['version']=='0.44.0'
assert new['hero_run_distance_two_seconds']>old['hero_run_distance_two_seconds']*1.5
assert new['foes'][0]['idle_ticks']==0 and old['foes'][0]['idle_ticks']>0 and new['foes'][0]['distance_one_sim_second']>23.9
assert new['largest_initial_enemy_cooldown_seed43']<1.15 and old['largest_initial_enemy_cooldown_seed43']>10
assert all(n['ticks']<o['ticks'] for n,o in zip(new['burns'],old['burns']))
assert abs(new['hero_flight_fuel_spent']-old['hero_flight_fuel_spent'])<0.01
bp=load(A/'baseline42-pins.json');overrides=load(A/'baseline42-overrides.json');assert bp['sim_cargo_assets_pins_verified']==145
for n,h in bp['pins'].items():assert hashlib.sha256(overrides[n].encode()).hexdigest()==h if n in overrides else sha(R/n)==h,n
assert sha(R/'crates/sim/examples/tempo_audit43.rs')==bp['audit_source_sha256']
assert 'PASStempo quantitative fixtures0.42.0'.replace('fixtures0.','fixtures 0.') in (A/'baseline42-reconstructed.log').read_text()
wand=load(A/'wand-audit.json');assert wand['version']=='0.44.0' and wand['status']=='PASS' and wand['unique_decks']==343 and wand['cursor_states_checked']==1029 and wand['castable_states']==837 and wand['modifier_only_states']==192
assert wand['max_reads_per_cast']==3 and wand['max_projectiles_observed']==2 and wand['max_mana_cost']==52
assert all(wand[k]for k in ['all_valid_preview_receipts_equal','all_insufficient_mana_noop','all_insufficient_capacity_noop'])
assert len(wand['recipes'])==6 and all(abs(p['wait_after']-max(p['cast_delay'],p['recharge']))<0.00001 for p in wand['recipes'])
wui=load(D/'wand-checks.json');assert wui['binary_sha256']==v['binary_sha256'] and not wui['physical_android_tested']
assert all(wui[k]for k in ['actual_mixed_projectile_objects_verified','real_ui_rune_edits_verified','compact_editor_bounds_verified','wrap_preview_and_cast_verified','prepared_decks_and_empty_strip'])
assert len(wui['frames'])==11 and len(wui['checks'])==2
for case in wui['checks']:
 assert case['initial_plan']['wrapped']==(case['mode']=='wrap') and 0 in case['actual_mixed_shot_sample']['kinds'] and 1 in case['actual_mixed_shot_sample']['kinds']
for row in wui['layout_checks']:assert all(n['inside']and n['h']>=43.9 for n in row['nodes'])
frames+=wui['frames']
assert len(frames)==72 and frames==m['frames'] and m['all_final_frames_reviewed']
assert m['binary_sha256']==v['binary_sha256']
for row in frames:
 p=R/row['file'];assert sha(p)==row['sha256'],p
 assert list(Image.open(p).size)==row['size']
for layout in v['layout_checks']+extra['layout_checks']:
 assert all(n['inside'] and n['h']>=43.9 for n in layout['nodes']),layout
 assert len(layout['nodes'])>0
for layout in extra['layout_checks']:assert layout['all_buttons_inside_safe_rectangle']
assert any(any(n['action'].startswith('Edit(') for n in l['nodes']) and l['frame'].endswith('-runes.png') for l in extra['layout_checks'])
assert len(v['actions'])==4 and all(a['verified'] for a in v['actions'])
assert v['actions'][0]['seeds']==['41','2654435810','2654435810']
assert v['actions'][1]['gold_after']==110 and v['actions'][2]['gold_after']==82
for n in m['exact_4px_world_crops']:
 cr=Image.open(D/n).convert('RGB').crop(tuple(m['crop_box']));assert cr.resize((250,128),Image.Resampling.NEAREST).resize(cr.size,Image.Resampling.NEAREST).tobytes()==cr.tobytes()
log=(A/'tests-all.log').read_text();assert 'FAILED' not in log
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))==828
assert sum(map(int,re.findall(r'failed; (\d+) ignored',log)))==3
assert (A/'fmt.log').read_text()==''
assert 'Finished `dev`' in (A/'clippy.log').read_text() and 'error:' not in (A/'clippy.log').read_text()
assert len(re.findall('OUTCOME Escaped',(A/'routes.log').read_text()))==8
assert 'PASS 9 refresh-mode selection cases' in (A/'refresh-policy-tests.log').read_text()
gen=load(A/'generation-audit.json');assert gen['unique_material_maps']==66 and gen['all_actor_samples_clear']
assert len(perf['rounds'])==3 and len(perf['summary'])==5 and not perf['minimum_120fps_verified']
assert 'NOT historical43vs44' in perf['scope']
for rows in perf['rounds']:assert len(rows)==5 and rows[1]['lights']==24 and all(r['samples_each']==300 for r in rows)
for scene in range(5):assert len({rows[scene]['digest'] for rows in perf['rounds']})==1
assert all(r['optimized44_p50_ms']>0 and r['reference44_p50_ms']>0 for r in perf['summary'])
assert 'FRAME_METRICS' in (A/'runtime-ordinary.log').read_text() and perf['linux_loop']['loop_hz']<120
apk=P/d['apk_file'];assert sha(apk)==i['apk_sha256']==d['apk_sha256']
with ZipFile(apk) as z:assert z.testzip() is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
with ZipFile(P/d['source_zip']) as z:
 assert z.testzip() is None
 for n in z.namelist():assert not n.endswith(('.p12','.pfx','.jks','.keystore','.so','.key','.pem')) and 'jniLibs/' not in n and not n.endswith('local.properties')
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n;assert z.read(n)==(R/n).read_bytes(),n
 for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
 for n in ['docs/NOITA-WAND-INTERPRETER.md','crates/game/src/cavern_wand_ui.rs','crates/sim/src/cave_wand_tests.rs','scripts/capture_wands_v44.py','crates/sim/examples/wand_audit44.rs','artifacts/v44/wand-audit.json','reports/v0.44-wands/wand-checks.json','scripts/capture_blast_v44.py','docs/NOITA-TEMPO-AND-CLOCK.md','crates/game/src/cavern_clock.rs','crates/sim/src/cave_tempo.rs','scripts/capture_clock_v44.py','scripts/reconstruct_baseline42_v44.py','artifacts/v44/baseline42-overrides.json','artifacts/v44/tempo-audit.json','reports/v0.44-wands/clock-checks.json','docs/NOITA-FRAME-WORK.md','crates/game/src/cavern_work.rs','crates/sim/src/cave_flow_tests.rs','crates/sim/src/cave_material_reference42.rs','artifacts/v44/flow-audit.json','reports/v0.44-wands/frozen-checks.json','docs/NOITA-BIOMES-ECOLOGY.md','crates/sim/src/cave_ecology.rs','crates/sim/src/cave_geology.rs','artifacts/v44/ecology-audit.json','docs/NOITA-BLAST-PHYSICS.md','docs/RELEASE-0.44-WANDS.md','reports/v0.44-wands/blast-checks.json','scripts/final_audit_v44.py','docs/NOITA-THERMAL-SYSTEM.md','docs/RELEASE-0.39-THERMAL.md','scripts/capture_thermal_v44.py','reports/v0.44-wands/thermal-live-checks.json','scripts/measure_android_v44.sh','scripts/capture_extra_v44.py','docs/NOITA-MATERIAL-PHYSICS.md','scripts/capture_materials_v44.py','reports/v0.44-wands/material-checks.json','scripts/capture_combat_v44.py','reports/v0.44-wands/combat-checks.json','reports/v0.44-wands/runtime-checks.json','reports/v0.44-wands/touch-replay-safe.json']:assert z.read(n)==(R/n).read_bytes(),n
assert sha(P/d['source_zip'])==d['source_zip_sha256']
for line in (P/'EMBERFIELD-0.44.0-SHA256.txt').read_text().splitlines():
 h,n=line.split('  ',1);assert sha(P/n)==h,n
page=(R/'START_HERE.html').read_text();images=re.findall(r'src="(data:image/[^\"]+)"',page);assert len(images)==6
for uri in images:Image.open(io.BytesIO(base64.b64decode(uri.split(',',1)[1],validate=True))).verify()
assert not re.search(r'<(?:script|img|link)[^>]+(?:src|href)=[\"\']https?://',page)
assert '120FPS: ЦЕЛЬ ПОКА НЕ ПОДТВЕРЖДЕНА' in page
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(P):
 dirs[:]=[n for n in dirs if n not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576 and count<10000,(size/1048576,count)
report=dict(status='PASS within documented scope;120FPS acceptance NOT passed',version='0.44.0',version_code=45,tests=828,ignored=3,source_pins=179,reviewed_linux_frames=72,wand_decks_checked=343,wand_cursor_states_checked=1029,prepared_wand_ui_frames=11,exact_4px_world_crops=4,synthetic_touch_replays=2,samples_per_replay=34,third_finger_wand_switch_verified_in_linux=True,natural_input_simulation_routes=8,unique_raster_maps_audited=66,java_selection_cases=9,paired_cpu_scenes=5,paired_cpu_rounds=3,benchmark_scope=perf['scope'],physical_android_tested=False,minimum_120fps_verified=False,apk_sha256=sha(apk),snapshot_mib=round(size/1048576,2),snapshot_files=count,limits=i['limits'])
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final0.44/code45:828tests/179pins/72Linuxframes/2replays/8routes/66maps/9Java/5pairedCPUscenes/APK+sourceZIP;',report['snapshot_mib'],'MiB;120FPS NOT verified')
