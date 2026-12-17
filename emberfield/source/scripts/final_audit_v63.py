#!/usr/bin/env python3
"""Fail-closed integrity/evidence check, before and after packaging."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v63';D=R/'reports/v0.63-motion';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda n:json.loads((A/n).read_text())
i=load('apk-integrity.json');assert i['version']=='0.63.0'and i['version_code']==64 and i['tests']==1106
for k in ['signature_valid','same_certificate_as_previous','apk_crc_ok','zipalign_16k','packaged_native_matches_reproduced_compile_and_strip','debug_hooks_absent','cave_assets_embedded']:assert i[k],k
assert not i['physical_android_tested']and not i['minimum_120fps_verified']
pins=load('compiled-inputs.json');assert len(pins)==268
for n,h in pins.items():assert sha(R/n)==h,n
s=(A/'tests-all.log').read_text();assert 'FAILED'not in s and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==1106
for n in ['modal_layer_is_above_persistent_ui_after_entity_recycling','unchanged_text_does_not_trigger_ecs_change_detection','two_hundred_dirty_modal_and_selection_updates_preserve_identity','pointer_roundtrip_matches_independent_raster_projection','interpolation_does_not_reverse_close_pointer_direction']:assert re.search('test .*'+n+r' \.\.\. ok',s),n
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished'in(A/n).read_text()and'error:'not in(A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text()
pr=load('source-preservation.json');assert pr['status']=='PASS'and pr['drawcache_terrain_full_raster_visual_interpolation_sim_clock_and_camera_follow_exact']and pr['physics_materials_collisions_enemies_wands_generation_unchanged']and pr['natural_input_routes_exact']==8
assert len(load('generation-audit.json')['maps'])==66
for n in ['flask-audit.json','material-audit.json','blast-audit.json','flow-audit.json','reach-audit.json','combat-material-audit.json']:assert load(n)['status']=='PASS',n
assert load('wand-audit.json')['states']==165669 and load('wand-audit.json')['independent_allocating_recursive_oracle_equal']
rr=load('reach-routes.json');assert rr['status']=='PASS'and len(rr['runs'])==6 and rr['controls_only']and not rr['teleport_heal_or_field_edits']
dr=load('depth-routes.json');assert dr['status']=='PASS'and len(dr['floors'])==4 and dr['controls_only']and all(q['vessel_exactly_carried']for q in dr['floors'])
base=load('ui-stress-baseline62.json');ui=load('ui-stress-current63.json');assert base['binary_sha256']=='665f05cccccb6a5ebdbb439fd416e2cf94d2e875285d794fac1ef4efeaf4912e'
assert base['short_hud_layout_events']==89 and ui['short_hud_layout_events']==0
assert ui['operations']==base['operations']and ui['active_samples']>100 and ui['blank_text_samples']==0 and ui['hud_entity_replacements']==0 and ui['dock_entity_replacements']==0 and ui['flask_bounds_pass']
rows=[json.loads(t)for t in re.findall(r'HUD63_AUDIT (.+)',(A/'runtime-ui-stress-current63.log').read_text())];assert len(rows)==ui['per_frame_postlayout_samples']
active=[r for r in rows if not r['menu']];assert len(active)==ui['active_samples']
assert all(r['hud_count']==r['nonempty']==r['dock_count']==1 and r['flask_inside']for r in active)
assert len({r['hud_entity']for r in rows})==len({r['dock_entity']for r in rows})==1
review=load('manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==47 and review['binary_sha256']==ui['binary_sha256']
B=Path('/var/tmp/ember-v33-target/debug/emberfield')
if B.exists():assert sha(B)==review['binary_sha256']
frames=[]
for p in sorted(D.glob('*checks.json')):
 j=json.loads(p.read_text());assert j['version']=='0.63.0'and j['binary_sha256']==review['binary_sha256']and not j['physical_android_tested']and not j['minimum_120fps_verified']
 for f in j['frames']:assert sha(R/f['file'])==f['sha256'];frames.append(f)
assert len(frames)==47 and {f['file']:f['sha256']for f in frames}=={f['file']:f['sha256']for f in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={f['file']for f in frames}
wc=json.loads((D/'wand-checks.json').read_text());assert len(wc['checks'])==6 and wc['actual_production_projectiles_verified']
cc=json.loads((D/'combat-material-checks.json').read_text());assert len(cc['checks'])==5 and cc['normal_enemy_stats_and_timers']
assert next(c for c in cc['checks']if c['mode']=='wash')['real_flask_extinguished']
apk=P/i['file'];assert sha(apk)==i['apk_sha256']
with ZipFile(apk)as z:assert z.testzip()is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
page=(R/'START_HERE.html').read_text();assert page.count('data:image/png;base64,')==8 and 'https://'not in page
assert '0.63.0'in(R/'README_RU.md').read_text()and '1106'in(R/'README_RU.md').read_text()
packaged='--prepackage'not in sys.argv
if packaged:
 d=load('delivery.json')
 for k,h in [('apk_file','apk_sha256'),('apk_zip','apk_zip_sha256'),('source_zip','source_zip_sha256')]:assert sha(P/d[k])==d[h]
 with ZipFile(P/d['apk_zip'])as z:assert z.testzip()is None and z.namelist()==[i['file']]and hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 with ZipFile(P/d['source_zip'])as z:
  assert z.testzip()is None;ns=z.namelist();assert len(ns)==len(set(ns))
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n in ['README_RU.md','START_HERE.html','docs/NOITA-MOTION-0.63.md']:assert z.read(n)==(R/n).read_bytes()
  assert not any(n.endswith(('.so','.p12','.pfx','.jks','.keystore','.key','.pem'))or '/build/'in n or 'local.properties'in n for n in ns)
report=dict(version='0.63.0',version_code=64,status='PASS',packaged=packaged,tests=1106,new_tests=11,compiled_inputs=len(pins),independent_pointer_roundtrip_cases=90750,hud_dirty_ecs_transitions=200,active_ui_postlayout_samples=ui['active_samples'],blank_text_samples=0,hud_and_dock_entity_replacements=0,old_collapsed_layout_events=89,new_collapsed_layout_events=0,modal_layer_regression_tested=True,maps_unchanged=66,main_routes_exact=8,selected_bypass_routes=6,floor_transitions=4,reviewed_client_png=47,reviewed_client_binary=review['binary_sha256'],independent_wand_oracle_states=165669,sim_and_full_raster_and_camera_preserved=True,apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['Wiki-informed original game,not exact Noita binary/game parity','Every-Update text/identity/layout audit,not GPU presentation proof or FPS benchmark','Persistent UI costs memory even while hidden;modals and live text still allocate','Physics30Hz/interpolation latency/aimfromphysicalorigin retained','Prepared fluid/wand/combat fixtures separated from natural surface','No physicaldevice/emulator/install/update/touch/lifecycle/PSS/thermal proof','Selected routes/seed checks only;not all worlds/screens/portrait/font scales','3slots/7runes;no triggers/shuffle/fullcatalog/disk saves'])
(A/'final-audit.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS63',json.dumps(report))
