#!/usr/bin/env python3
"""Independent consistency of scoped0.45evidence; not physicalAndroid/120FPS acceptance."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import hashlib,json,re,sys,base64
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v45';D=R/'reports/v0.45-wild';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
i=load(A/'apk-integrity.json');assert i['version']=='0.45.0' and i['version_code']==46 and i['tests']==852
assert not i['physical_android_tested'] and not i['minimum_120fps_verified'] and not i['swappy_integrated']
for k in ['debug_hooks_absent','side_view_only','refresh_request_implemented','twin_sticks_implemented','signature_valid','zipalign_16k','packaged_native_matches_reproduced_compile_and_strip']:assert i[k],k
assert sha(P/i['file'])==i['apk_sha256'] and sha(P/'EMBERFIELD-0.44.0.apk')==load(R/'artifacts/v44/apk-integrity.json')['apk_sha256']
pins=load(A/'compiled-inputs.json');assert len(pins)==i['compiled_input_pins_verified']==185
for n,h in pins.items():assert sha(R/n)==h,n
s=(A/'tests-all.log').read_text();assert 'FAILED'not in s
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==852
assert sum(map(int,re.findall(r'failed; (\d+) ignored',s)))==3
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'error:'not in(A/n).read_text()and'Finished'in(A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text() and 'PASS 9 refresh-mode'in(A/'java-refresh-policy.log').read_text()
g=load(A/'generation-audit.json');assert g['unique_material_maps']==66 and g['all_actor_samples_clear'] and len(g['maps'])==66
assert len({r['material_fnv64']for r in g['maps']})==66
routes=load(A/'route-summary.json');assert len(routes['worlds'])==8 and routes['controls_only'] and not routes['teleport_heal_terrain_edits'] and routes['required_seals_and_exit_unmodified']
assert all(r['outcome']=='Escaped'and r['seals']==3 and r['hp']>0 for r in routes['worlds'])
assert len(re.findall(r'OUTCOME Escaped.*seals\[true, true, true\]',(A/'routes.log').read_text()))==8
for n in ['material','blast','ecology','flow','tempo','wand']:
 d=load(A/(n+'-audit.json'));assert d['status']=='PASS' and d['version']=='0.45.0'
 assert not d.get('physical_android_tested',False) and not d.get('minimum_120fps_verified',False)
flow=load(A/'flow-audit.json');assert len(flow['scenes'])==6 and all(s['exact_cell_and_turn_equality_every_tick']and s['ticks']==216 for s in flow['scenes'])
wand=load(A/'wand-audit.json');assert wand['unique_decks']==343 and wand['cursor_states_checked']==1029 and wand['castable_states']==837 and wand['modifier_only_states']==192
assert all(wand[k]for k in ['all_insufficient_capacity_noop','all_insufficient_mana_noop','all_valid_preview_receipts_equal'])
eco=load(A/'ecology-audit.json');assert all(s['no_body_intersection']and s['reached_local_goal']for s in eco['local_detours'])
comparison=load(A/'terrain-comparison.json');assert len(comparison['worlds'])==6
assert all(r['longest_flat_run45']<=33 and r['flat64_cells45']==0 and r['sand_rich_patches45']>0 and r['sand_rich_patches44']==0 for r in comparison['worlds'])
bp=load(A/'baseline44-pins.json');assert len(bp['pins'])==150 and sha(A/'baseline44-source.zip')==bp['archive_sha256']
assert sha(R/'crates/sim/examples/terrain_shape45.rs')==bp['fixture_sha256']==comparison['fixture_sha256']
with ZipFile(A/'baseline44-source.zip')as z:
 for n,h in bp['pins'].items():assert hashlib.sha256(z.read(n)if n in z.namelist()else(R/n).read_bytes()).hexdigest()==h,n
assert load(A/'terrain-baseline44-reproduced.json')==load(A/'terrain-baseline44.json')
assert 'PASS150baselinepins'in(A/'baseline44-reconstructed.log').read_text()
frames=[];binaries=[]
for n in ['nature-checks.json','runtime-checks.json','wand-checks.json','touch-replay.json','touch-replay-safe.json']:
 d=load(D/n);assert d['version']=='0.45.0' and not d['physical_android_tested'];frames+=d['frames']
 if 'binary_sha256'in d:binaries.append(d['binary_sha256'])
 if 'layout_checks'in d:assert all(node['inside']for row in d['layout_checks']for node in row['nodes'])
for n in ['touch-replay.json','touch-replay-safe.json']:
 d=load(D/n);assert d['samples']==34
 for k in ['simultaneous_move_flight_aim_fire_verified','aim_changed_up_to_down','third_finger_wand_switch_while_holding_both','end_and_cancel_release_verified']:assert d[k],k
wui=load(D/'wand-checks.json');assert len(wui['frames'])==11 and wui['actual_mixed_projectile_objects_verified']and wui['compact_editor_bounds_verified']and wui['wrap_preview_and_cast_verified']
assert len(load(D/'nature-checks.json')['frames'])==9
review=load(A/'manual-runtime-review.json');assert review['all_final_frames_reviewed']and review['frames']==frames and len(frames)==50
assert len({r['file']for r in frames})==50
for r in frames:
 p=R/r['file'];assert sha(p)==r['sha256'];assert list(Image.open(p).size)==r['size']
loop=load(A/'loop-probe.json');binaries += [loop['binary_sha256'],review['binary_sha256']];assert len(set(binaries))==1 and sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))==binaries[0]
assert loop['duration_seconds']==25 and loop['samples']>=100 and not loop['minimum_120fps_verified']and not loop['physical_android_tested']
page=(R/'START_HERE.html').read_text();assert 'CODE46'in page and '852'in page and '120FPS'in page
embedded=re.findall(r'data:image/png;base64,([A-Za-z0-9+/=]+)',page);assert len(embedded)==6
expected=['wild-start','sand-lens','stone-neck','split-cavern','wet-arch','cinders-cleft']
for data,n in zip(embedded,expected):assert base64.b64decode(data)==(D/(n+'.png')).read_bytes()
report=dict(status='PASS scoped0.45world changes;120FPS acceptance NOT passed',version='0.45.0',version_code=46,tests=852,ignored=3,added_regressions=24,source_pins=185,reviewed_linux_frames=50,generated_world_frames=9,prepared_wand_ui_frames=11,synthetic_touch_replays=2,samples_per_replay=34,controls_only_routes=8,all_routes_reached_actual_three_seals_and_exit=True,route_pilot_uses_local_astar_and_actual_surface_anchors=True,unique_raster_maps_audited=66,static_shape_comparison_seeds=6,longest_flat_exposed_surface_cells44=[r['longest_flat_run44']for r in comparison['worlds']],longest_flat_exposed_surface_cells45=[r['longest_flat_run45']for r in comparison['worlds']],baseline44_pins=150,baseline44_reconstruction_verified=True,wand_decks_checked=343,wand_cursor_states_checked=1029,java_selection_cases=9,linux_loop=loop,physical_android_tested=False,minimum_120fps_verified=False,swappy_integrated=False,limits=['Graph54nodes/3depthzones/base6x9organization remains; no fullunstructuredgeology/Noitaparity claim','Known8routes/static66maps are not allseed/humanplayabilityproof; optionalpilotanchors adapt','Preparedinspectorviews and labwands explicitlylabelled; lateridle sand-lensframe shows death,not sandmotionproof','World896x1152/render384x216/SIM30Hz; materialsoutside449x257frozen','Unknownphone; no physicalinstall/update/touch/lifecycle/FrameTimeline/PSS/heat; not120FPS acceptance'])
pre='--prepackage'in sys.argv
if not pre:
 delivery=load(A/'delivery.json');assert delivery['version_code']==46 and delivery['tests']==852 and delivery['compiled_pins']==185 and delivery['reviewed_frames']==50 and delivery['persisted_mib']<127
 assert sha(P/delivery['source_zip'])==delivery['source_zip_sha256'] and delivery['apk_sha256']==i['apk_sha256']
 with ZipFile(P/delivery['source_zip'])as z:
  assert z.testzip()is None and not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem','.so'))for n in z.namelist())
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
   h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n;assert sha(R/n)==h,n
  assert json.loads(z.read('artifacts/v45/final-audit.json'))==report
 for line in(P/'EMBERFIELD-0.45.0-SHA256.txt').read_text().splitlines():
  h,n=line.split('  ',1);assert sha(P/n)==h,n
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS'+(' prepackage'if pre else ' finalAPK/sourceZIP consistency')+':852tests/185pins/50Linuxframes/66maps/8actualescapes/6same-fixturecomparisons;120FPS NOT passed')
