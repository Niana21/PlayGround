#!/usr/bin/env python3
"""Fail-closed v64 checks; evidence limitations are part of deliverable."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v64';D=R/'reports/v0.64-world';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda n:json.loads((A/n).read_text())
i=load('apk-integrity.json');assert i['version']=='0.64.0'and i['version_code']==65 and i['tests']==1116
for k in ['signature_valid','same_certificate_as_previous','apk_crc_ok','zipalign_16k','packaged_native_matches_reproduced_compile_and_strip','debug_hooks_absent','cave_assets_embedded']:assert i[k],k
assert not i['physical_android_tested']and not i['minimum_120fps_verified']
pins=load('compiled-inputs.json');assert len(pins)==273
for n,h in pins.items():assert sha(R/n)==h,n
s=(A/'tests-all.log').read_text();assert 'FAILED'not in s and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==1116
for n in ['prefix_matches_bruteforce_for_all_small_rectangles','local_path_is_a_body_path_not_a_point_ray','no_route_means_not_an_optional_shortcut','apply_changes_only_rock_and_is_idempotent','candidate_rejects_liquids_resources_and_unclosed_middle','refuges_exit_landmarks_and_tree_are_protected','paired_generated_fields_keep_collision_and_stock_exact','generation_pass_does_not_change_turn_heat_or_fuel','independent_naive_body_bfs_agrees_with_prefix_search','ordinary_small_blast_opens_soil_but_not_control_rock','modal_layer_is_above_persistent_ui_after_entity_recycling','interpolation_does_not_reverse_close_pointer_direction']:
 assert re.search('test .*'+n+r' \.\.\. ok',s),n
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished'in(A/n).read_text()and'error:'not in(A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text()
pr=load('source-preservation.json');assert pr['status']=='PASS'and pr['base_raster_code_exact']and pr['all_world_plan_topology_cache_enemy_and_goal_code_exact']and pr['full_render_drawcache_controls_camera_hud_and_physics_exact']and pr['base_generation_maps_exact']==pr['initial_collision_masks_exact']==66 and pr['main_routes_escaped']==8 and pr['main_route_terminal_rows_exactly_equal']
assert len(load('generation-audit.json')['maps'])==66 and load('generation-audit.json')['generator_version']==12
sa=load('seam-audit.json');assert sa['status']=='PASS'and sa['full_worlds']==66 and sa['total_seams']==309 and sa['changed_rock_cells']==57706 and sa['prefix_transient_bytes']==8195460 and sa['no_persistent_runtime_seam_registry']
assert all(q['initial_collision_exact']and q['unmodified_cell_state_exact']and q['after_excavation_swept_body_clear']for q in sa['worlds'])
assert all(0<=len(q['seams'])<=6 for q in sa['worlds'])
sr=load('seam-routes.json');assert sr['status']=='PASS'and len(sr['successful_selected_cases'])==4 and sr['controls_only_after_preparation']and sr['prepared_start_and_enemy_flora_suppression']and sr['terrain_hero_stats_wands_unedited_after_start']
assert all(q['crossed_in_corridor']and q['hp']>0 for q in sr['successful_selected_cases'])
assert len(re.findall(r'OUTCOME Escaped',(A/'routes.log').read_text()))==8
for n in ['flask-audit.json','material-audit.json','blast-audit.json','flow-audit.json','reach-audit.json','combat-material-audit.json']:assert load(n)['status']=='PASS',n
assert load('wand-audit.json')['states']==165669 and load('wand-audit.json')['independent_allocating_recursive_oracle_equal']
rr=load('reach-routes.json');assert rr['status']=='PASS'and len(rr['runs'])==6 and rr['controls_only']and not rr['teleport_heal_or_field_edits']
dr=load('depth-routes.json');assert dr['status']=='PASS'and len(dr['floors'])==4 and dr['controls_only']and all(q['vessel_exactly_carried']for q in dr['floors'])
review=load('manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==56
B=Path('/var/tmp/ember-v33-target/debug/emberfield')
if B.exists():assert sha(B)==review['binary_sha256']
frames=[]
for p in sorted(D.glob('*checks.json')):
 j=json.loads(p.read_text());assert j['version']=='0.64.0'and j['binary_sha256']==review['binary_sha256']and not j['physical_android_tested']and not j['minimum_120fps_verified']
 for f in j['frames']:assert sha(R/f['file'])==f['sha256'];frames.append(f)
assert len(frames)==56 and {f['file']:f['sha256']for f in frames}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in frames}
sc=json.loads((D/'seam-checks.json').read_text());assert len(sc['frames'])==9 and len(sc['checks'])==7 and all(q['closed_before']and q['soil_present']for q in sc['checks'][:6]);assert sc['checks'][-1]['real_mouse_spark_digging']and sc['checks'][-1]['real_keyboard_crossed']and sc['checks'][-1]['corridor_opened']
wc=json.loads((D/'wand-checks.json').read_text());assert len(wc['checks'])==6 and wc['actual_production_projectiles_verified']
cc=json.loads((D/'combat-material-checks.json').read_text());assert len(cc['checks'])==5 and cc['normal_enemy_stats_and_timers']and next(c for c in cc['checks']if c['mode']=='wash')['real_flask_extinguished']
apk=P/i['file'];assert sha(apk)==i['apk_sha256']
with ZipFile(apk)as z:assert z.testzip()is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
page=(R/'START_HERE.html').read_text();assert page.count('data:image/png;base64,')==8 and 'https://'not in page
assert '0.64.0'in(R/'README_RU.md').read_text()and '1116'in(R/'README_RU.md').read_text()
packaged='--prepackage'not in sys.argv
if packaged:
 d=load('delivery.json')
 for k,h in [('apk_file','apk_sha256'),('apk_zip','apk_zip_sha256'),('source_zip','source_zip_sha256')]:assert sha(P/d[k])==d[h]
 with ZipFile(P/d['apk_zip'])as z:assert z.testzip()is None and z.namelist()==[i['file']]and hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 with ZipFile(P/d['source_zip'])as z:
  assert z.testzip()is None;ns=z.namelist();assert len(ns)==len(set(ns))
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n in ['README_RU.md','START_HERE.html','docs/NOITA-WORLD-0.64.md']:assert z.read(n)==(R/n).read_bytes()
  assert not any(n.endswith(('.so','.p12','.pfx','.jks','.keystore','.key','.pem'))or '/build/'in n or 'local.properties'in n for n in ns)
report=dict(version='0.64.0',version_code=65,status='PASS',packaged=packaged,tests=1116,new_tests=10,compiled_inputs=len(pins),generation_base_fields_exact=66,initial_collision_masks_exact=66,seams=309,changed_rock_cells=57706,main_routes_terminal_rows_exact=8,selected_old_bypass_routes=6,floor_transitions=4,selected_prepared_sim_seam_crossings=4,prepared_real_client_mouse_and_keyboard_crossing=True,reviewed_client_png=56,reviewed_client_binary=review['binary_sha256'],independent_wand_oracle_states=165669,render_camera_controls_hud_and_physics_preserved=True,seam_generation_cpu_ms=sa['seam_pass_cpu_ms'],prefix_transient_bytes=8195460,apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Originalgame/wikisources,notexactNoitaparity','OnlyRocktoSoil;gen12notmaterial-mapidenticaltogen11;florarespondstoactualmaterialswithinoldcaps','ExactlocalintegerbodyBFSnotglobaloptimal/jetfuel/AI/allseedproof;failedapproachesretained','GenerationaddsCPUandtransientmemory;CPUtimingsnottotalstartuporFPSorphone','Preparedseamarrivalwithenemies/florasuppressed;notnaturalsurfacearrival','All56reviewedincontactsheet,keyseamframesfullresolution;notpixelperfecteveryframefontaudit','Nophysicaldevice/emulator/install/update/touch/lifecycle/PSS/thermalproof','3slots/7runes;notriggers/shuffle/fullcatalog/disksaves'])
(A/'final-audit.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS64',json.dumps(report))
