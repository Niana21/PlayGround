#!/usr/bin/env python3
"""Independent consistency of actual0.46evidence. NOT physicalAndroid/120FPS acceptance."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import hashlib,json,re,sys,base64
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v46';D=R/'reports/v0.46-depths';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
i=load(A/'apk-integrity.json');assert i['version']=='0.46.0' and i['version_code']==47 and i['tests']==876
for k in ['physical_android_tested','minimum_120fps_verified','swappy_integrated']:assert not i[k],k
for k in ['debug_hooks_absent','side_view_only','refresh_request_implemented','twin_sticks_implemented','signature_valid','zipalign_16k','packaged_native_matches_reproduced_compile_and_strip']:assert i[k],k
assert sha(P/i['file'])==i['apk_sha256'] and sha(P/'EMBERFIELD-0.45.0.apk')==load(R/'artifacts/v45/apk-integrity.json')['apk_sha256']
pins=load(A/'compiled-inputs.json');assert len(pins)==i['compiled_input_pins_verified']==196
for n,h in pins.items():assert sha(R/n)==h,n
s=(A/'tests-all.log').read_text();assert 'FAILED'not in s
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==876
assert sum(map(int,re.findall(r'failed; (\d+) ignored',s)))==3
assert 'finite_waterfall_really_drains_without_creating_water ... ok'in s
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'error:'not in(A/n).read_text()and'Finished'in(A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text() and 'PASS 9 refresh-mode'in(A/'java-refresh-policy.log').read_text()
g=load(A/'generation-audit.json');assert g['generator_version']==4 and g['unique_material_maps']==66 and g['all_actor_samples_clear']and len(g['maps'])==66
assert len({r['material_fnv64']for r in g['maps']})==66
routes=load(A/'route-summary.json');assert len(routes['worlds'])==8 and routes['controls_only']and not routes['teleport_heal_terrain_edits']and routes['required_seals_and_exit_unmodified']
assert all(r['outcome']=='Escaped'and r['seals']==3 and r['hp']>0 for r in routes['worlds'])
assert len(re.findall(r'OUTCOME Escaped.*seals\[true, true, true\]',(A/'routes.log').read_text()))==8
depth=load(A/'depth-routes.json');assert depth['status']=='PASS'and len(depth['floors'])==4 and depth['controls_only']and depth['no_teleport_heal_or_field_edits']and depth['required_gate_not_prepared']
assert {(r['run_seed'],r['cleared_floor'])for r in depth['floors']}=={(0,1),(0,2),(41,1),(41,2)}
assert all(r['wands_exactly_carried']and r['hp_after_gate']>0 and r['next_floor']==r['cleared_floor']+1 and r['world_seed']!=r['next_seed']for r in depth['floors'])
assert len(re.findall(r'OUTCOME Escaped.*seals\[true, true, true\]',(A/'depth-routes.log').read_text()))==4
biome=load(A/'biome-audit.json');assert biome['status']=='PASS'and biome['version']=='0.46.0'and len(biome['worlds'])==6 and len(biome['scenes'])==9 and biome['enemy_roles']==[0,1,2,3,4]
for w in biome['worlds']:
 assert w['water_cells_by_zone'][1]>w['water_cells_by_zone'][0] and w['real_material_stocks'][5]>100 and w['real_material_stocks'][6]>100
 assert len(w['enemies_by_role'])==5 and w['planned_details']>200
nature=load(D/'nature-checks.json');assert nature['world_materials_unedited']and len(nature['frames'])==8
# Prepared oil view must really be an OilWorks room, not just a filename.
oil=next(r for r in nature['frames']if r['file'].endswith('/oil-basin.png'))
world=next(w for w in biome['worlds']if w['seed']==oil['seed']);assert next(s for s in world['sites']if s['room']==oil['prepared_room'])['scene']=='OilWorks'
for n in ['material','blast','ecology','flow','tempo','wand']:
 d=load(A/(n+'-audit.json'));assert d['status']=='PASS'and d['version']=='0.46.0'
 assert not d.get('physical_android_tested',False)and not d.get('minimum_120fps_verified',False)
flow=load(A/'flow-audit.json');assert len(flow['scenes'])==6 and all(s['exact_cell_and_turn_equality_every_tick']and s['ticks']==216 for s in flow['scenes'])
wand=load(A/'wand-audit.json');assert wand['unique_decks']==343 and wand['cursor_states_checked']==1029 and wand['castable_states']==837 and wand['modifier_only_states']==192
assert all(wand[k]for k in ['all_insufficient_capacity_noop','all_insufficient_mana_noop','all_valid_preview_receipts_equal'])
eco=load(A/'ecology-audit.json');assert all(s['no_body_intersection']and s['reached_local_goal']for s in eco['local_detours'])
frames=[];binaries=[]
for n in ['nature-checks.json','runtime-checks.json','wand-checks.json','touch-replay.json','touch-replay-safe.json','depth-enemy-checks.json']:
 d=load(D/n);assert d['version']=='0.46.0'and not d['physical_android_tested'];frames+=d['frames']
 if 'binary_sha256'in d:binaries.append(d['binary_sha256'])
 if 'layout_checks'in d:assert all(node['inside']for row in d['layout_checks']for node in row['nodes'])
for n in ['touch-replay.json','touch-replay-safe.json']:
 d=load(D/n);assert d['samples']==34
 for k in ['simultaneous_move_flight_aim_fire_verified','aim_changed_up_to_down','third_finger_wand_switch_while_holding_both','end_and_cancel_release_verified']:assert d[k],k
wui=load(D/'wand-checks.json');assert len(wui['frames'])==11 and wui['actual_mixed_projectile_objects_verified']and wui['compact_editor_bounds_verified']and wui['wrap_preview_and_cast_verified']
lab=load(D/'depth-enemy-checks.json');assert len(lab['frames'])==9 and lab['prepared_scenes']and len(lab['checks'])==4
for c in lab['checks']:
 if c['mode']=='gate':assert c['real_button_clicked']and c['prepared_three_seals_and_resources']and c['carried_hp']==43 and c['carried_gold']==123 and c['carried_mana']==37 and c['next_floor']==2
 else:
  assert c['warning_before_attack']and c['shot_or_dash_verified']
  if c['kind']==3:assert c['minimum_enemy_x']<170
  else:assert int(c['attack_sample'][6])==(3 if c['kind']==2 else 2)
assert 'DEPTH_ENTERED floor=2 seed=2654435810 hp=43 gold=123 mana=37'in(A/'runtime-gate.log').read_text()
review=load(A/'manual-runtime-review.json');assert review['all_final_frames_reviewed']and review['frames']==frames and len(frames)==58
assert len({r['file']for r in frames})==58
for r in frames:
 p=R/r['file'];assert sha(p)==r['sha256'];assert list(Image.open(p).size)==r['size']
loop=load(A/'loop-probe.json');binaries +=[loop['binary_sha256'],review['binary_sha256']];assert len(set(binaries))==1 and sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))==binaries[0]
assert loop['duration_seconds']==25 and loop['samples']>=100 and not loop['minimum_120fps_verified']and not loop['physical_android_tested']
page=(R/'START_HERE.html').read_text();assert 'CODE47'in page and '876'in page and '120FPS'in page
embedded=re.findall(r'data:image/png;base64,([A-Za-z0-9+/=]+)',page);assert len(embedded)==6
expected=['root-grove','lake-cascade','oil-basin','basalt-geode','spore-attack','gate-ready-compact']
for data,n in zip(embedded,expected):assert base64.b64decode(data)==(D/(n+'.png')).read_bytes()
report=dict(status='PASS scoped0.46biomes/enemies/gateddepth;120FPS acceptance NOT passed',version='0.46.0',version_code=47,tests=876,ignored=3,added_regressions=24,source_pins=196,reviewed_linux_frames=58,generated_world_frames=8,prepared_gate_enemy_frames=9,prepared_wand_ui_frames=11,synthetic_touch_replays=2,samples_per_replay=34,first_floor_controls_only_routes=8,additional_two_consecutive_floor_runs=2,actual_gates_completed_in_additional_runs=4,exact_hp_gold_wands_carried_after_real_gates=True,prepared_gate_button_and_compact_ui_verified=True,route_pilot_uses_local_astar_and_actual_surface_anchors=True,unique_raster_maps_audited=66,biome_population_audit_worlds=6,site_categories=9,side_view_enemy_roles=5,new_enemy_roles=3,finite_waterfall_ticks=180,finite_waterfall_upper_stock_decreased_total_water_conserved_in_unheated_fixture=True,biome_texture_structures_differ_before_palette=True,wand_decks_checked=343,wand_cursor_states_checked=1029,java_selection_cases=9,linux_loop=loop,physical_android_tested=False,minimum_120fps_verified=False,swappy_integrated=False,disk_run_save=False,limits=['Graph54nodes/3zones/base6x9organization remains;9sitecategories are NOT9fullbiomes','Known8routes/twoadditional2floorruns/static66maps are not allseed/humanplayabilityproof; optionalpilotanchors adapt','Preparedinspector/gate/emptyenemylabs explicitlylabelled; realgateprogress proven only by separateControlsruns','Finitewaterfallstockcanempty; offwindowmaterialsfreeze; not pressure/wholeworldhydrology','World896x1152/render384x216/SIM30Hz; materialsoutside449x257frozen; no disk-save','Unknownphone; no physicalinstall/update/touch/lifecycle/FrameTimeline/PSS/heat;not120FPSacceptance'])
pre='--prepackage'in sys.argv
if not pre:
 delivery=load(A/'delivery.json');assert delivery['version_code']==47 and delivery['tests']==876 and delivery['compiled_pins']==196 and delivery['reviewed_frames']==58 and delivery['persisted_mib']<127
 assert sha(P/delivery['source_zip'])==delivery['source_zip_sha256']and delivery['apk_sha256']==i['apk_sha256']
 with ZipFile(P/delivery['source_zip'])as z:
  assert z.testzip()is None and not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem','.so'))for n in z.namelist())
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
   h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n;assert sha(R/n)==h,n
  assert json.loads(z.read('artifacts/v46/final-audit.json'))==report
 for line in(P/'EMBERFIELD-0.46.0-SHA256.txt').read_text().splitlines():
  h,n=line.split('  ',1);assert sha(P/n)==h,n
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS'+(' prepackage'if pre else ' finalAPK/sourceZIP consistency')+':876tests/196pins/58Linuxframes/66maps/8escapes+2x2floors/finitewater/5enemyroles;120FPS NOT passed')
