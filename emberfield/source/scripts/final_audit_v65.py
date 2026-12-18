#!/usr/bin/env python3
"""Fail-closed v65 checks; evidence limitations are part of deliverable."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v65';D=R/'reports/v0.65-world';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda n:json.loads((A/n).read_text())
i=load('apk-integrity.json');assert i['version']=='0.65.0'and i['version_code']==66 and i['tests']==1127
for k in ['signature_valid','same_certificate_as_previous','apk_crc_ok','zipalign_16k','packaged_native_matches_reproduced_compile_and_strip','debug_hooks_absent','cave_assets_embedded']:assert i[k],k
assert not i['physical_android_tested']and not i['minimum_120fps_verified']
pins=load('compiled-inputs.json');assert len(pins)==279
for n,h in pins.items():assert sha(R/n)==h,n
s=(A/'tests-all.log').read_text();assert 'FAILED'not in s and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==1127
for n in ['prefix_matches_bruteforce_for_all_small_rectangles','local_path_is_a_body_path_not_a_point_ray','no_route_means_not_an_optional_shortcut','apply_changes_only_rock_and_is_idempotent','candidate_rejects_liquids_resources_and_unclosed_middle','refuges_exit_landmarks_and_tree_are_protected','paired_generated_fields_keep_collision_and_stock_exact','generation_pass_does_not_change_turn_heat_or_fuel','independent_naive_body_bfs_agrees_with_prefix_search','ordinary_small_blast_opens_soil_but_not_control_rock','reused_search_scratch_clears_early_exit_queue_and_changed_dimensions','generated_staging_certificates_agree_with_independent_cell_scan','rejects_liquid_anywhere_in_the_landing_body','modal_layer_is_above_persistent_ui_after_entity_recycling','interpolation_does_not_reverse_close_pointer_direction']:
 assert re.search('test .*'+n+r' \.\.\. ok',s),n
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished'in(A/n).read_text()and'error:'not in(A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text()
pr=load('source-preservation.json');assert pr['status']=='PASS'and pr['base_world_raster_graph_goals_rewards_enemies_exact']and pr['full_render_drawcache_controls_camera_hud_and_physics_exact']and pr['base_generation_fields_exact']==pr['initial_collision_masks_exact']==66 and pr['main_routes_escaped']==8 and pr['main_route_terminal_rows_exactly_equal']
assert len(load('generation-audit.json')['maps'])==66 and load('generation-audit.json')['generator_version']==13
sa=load('seam-access-audit.json');assert sa['status']=='PASS'and sa['full_worlds']==66 and sa['total_seams']==84 and sa['changed_rock_cells']==15410 and sa['prefix_transient_bytes']==8195460 and sa['no_runtime_staging_or_seam_registry']and sa['all_current_seams_meet_landing_contract']
assert sa['baseline64_seams']==309 and sa['baseline64_meeting_new_landing_contract']==22
assert sa['maximum_plan_extra_requested_heap_bytes']<9*1024*1024
assert all(q['initial_collision_exact']and q['unmodified_cell_state_exact']and q['both_dry_rock_landings_and_empty_approach_rectangles']and q['supports_survive_generation_and_virtual_seam_excavation']and q['excavated_swept_body_clear']for q in sa['worlds'])
assert all(0<=len(q['seams'])<=6 for q in sa['worlds'])
sr=load('seam-roundtrips.json');assert sr['status']=='PASS'and sr['successful_round_trips']==12 and len(sr['attempts'])==26 and sr['controls_only_after_preparation']and sr['prepared_rock_landing_arrival']and sr['enemies_and_flora_suppressed']
assert all(q['home_landed_and_recharged_tick']and q['away_landed_and_recharged_tick']and q['end_hp']>0 and q['end_fuel']>96 for q in sr['attempts']if q['passed'])
nr=load('natural-exploration.json');assert nr['status']=='PASS'and nr['successful_natural_roundtrips']==4 and len(nr['all_attempts'])==7 and nr['natural_surface_spawn_and_live_enemies_flora']and nr['controls_only_no_teleport_heal_terrain_or_stat_edits']
assert {q['seed']for q in nr['all_attempts']if q['passed']}=={0,1,2,42}
assert len(re.findall(r'OUTCOME Escaped',(A/'routes.log').read_text()))==8
for n in ['flask-audit.json','material-audit.json','blast-audit.json','flow-audit.json','reach-audit.json','combat-material-audit.json']:assert load(n)['status']=='PASS',n
assert load('wand-audit.json')['states']==165669 and load('wand-audit.json')['independent_allocating_recursive_oracle_equal']
rr=load('reach-routes.json');assert rr['status']=='PASS'and len(rr['runs'])==6 and rr['controls_only']and not rr['teleport_heal_or_field_edits']
dr=load('depth-routes.json');assert dr['status']=='PASS'and len(dr['floors'])==4 and dr['controls_only']and all(q['vessel_exactly_carried']for q in dr['floors'])
review=load('manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==55
B=Path('/var/tmp/ember-v33-target/debug/emberfield')
if B.exists():assert sha(B)==review['binary_sha256']
frames=[]
for p in sorted(D.glob('*checks.json')):
 j=json.loads(p.read_text());assert j['version']=='0.65.0'and j['binary_sha256']==review['binary_sha256']and not j['physical_android_tested']and not j['minimum_120fps_verified']
 for f in j['frames']:assert sha(R/f['file'])==f['sha256'];frames.append(f)
assert len(frames)==55 and {f['file']:f['sha256']for f in frames}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in frames}
sc=json.loads((D/'access-checks.json').read_text());assert len(sc['frames'])==8 and len(sc['checks'])==2
assert all(q['opened']and q['away_landed_and_refilled']and q['home_returned_and_refilled']and q['real_keyboard_and_mouse']for q in sc['checks'])
wc=json.loads((D/'wand-checks.json').read_text());assert len(wc['checks'])==6 and wc['actual_production_projectiles_verified']
cc=json.loads((D/'combat-material-checks.json').read_text());assert len(cc['checks'])==5 and cc['normal_enemy_stats_and_timers']and next(c for c in cc['checks']if c['mode']=='wash')['real_flask_extinguished']
apk=P/i['file'];assert sha(apk)==i['apk_sha256']
with ZipFile(apk)as z:assert z.testzip()is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
page=(R/'START_HERE.html').read_text();assert page.count('data:image/png;base64,')==8 and 'https://'not in page
assert '0.65.0'in(R/'README_RU.md').read_text()and '1127'in(R/'README_RU.md').read_text()
packaged='--prepackage'not in sys.argv
if packaged:
 d=load('delivery.json')
 for k,h in [('apk_file','apk_sha256'),('apk_zip','apk_zip_sha256'),('source_zip','source_zip_sha256')]:assert sha(P/d[k])==d[h]
 with ZipFile(P/d['apk_zip'])as z:assert z.testzip()is None and z.namelist()==[i['file']]and hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 with ZipFile(P/d['source_zip'])as z:
  assert z.testzip()is None;ns=z.namelist();assert len(ns)==len(set(ns))
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n in ['README_RU.md','START_HERE.html','docs/NOITA-WORLD-0.65.md']:assert z.read(n)==(R/n).read_bytes()
  assert not any(n.endswith(('.so','.p12','.pfx','.jks','.keystore','.key','.pem'))or '/build/'in n or 'local.properties'in n for n in ns)
report=dict(version='0.65.0',version_code=66,status='PASS',packaged=packaged,tests=1127,new_tests=11,compiled_inputs=len(pins),generation_base_fields_exact=66,initial_collision_masks_exact=66,seams=84,changed_rock_cells=15410,baseline64_seams=309,baseline64_meeting_new_landing_contract=22,all_current_seams_have_two_native_landings=True,main_routes_terminal_rows_exact=8,selected_old_bypass_routes=6,floor_transitions=4,prepared_sim_roundtrips=12,prepared_sim_attempts=26,natural_sim_roundtrips=4,natural_sim_attempts=7,real_client_prepared_mouse_keyboard_roundtrips=2,reviewed_client_png=55,reviewed_client_binary=review['binary_sha256'],independent_wand_oracle_states=165669,render_camera_controls_hud_and_physics_preserved=True,seam_generation_cpu_ms=sa['plan_cpu_ms'],prefix_transient_bytes=8195460,maximum_plan_extra_requested_heap_bytes=sa['maximum_plan_extra_requested_heap_bytes'],apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Originalgame/wikisources,notexactNoitaparity','Feweroptionalseams84vs309,butallmeettwonativelandingcontractvs22old;gen13notmaterialmapidenticaltogen12','Landingrectangles/localBFSnotallflight/AI/humandiscoverability/2^32seedsproof;failedattemptsretained','NaturalControlsrunswithliveactorsseparatefrompreparedclientand26isolatedattempts','GenerationCPU/heaprequestedhighwaternotRSS/PSS/FPSorAndroid;stack/allocatoroverheadexcluded','All55reviewedincontactsheet,keyframesfullresolution;notpixelperfectfontaudit','Nophysicaldevice/emulator/install/update/touch/lifecycle/PSS/thermalproof','3slots/7runes;notriggers/shuffle/fullcatalog/disksaves'])
(A/'final-audit.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS65',json.dumps(report))
