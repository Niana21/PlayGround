#!/usr/bin/env python3
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';P=R.parent;sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());assert i['version']=='0.57.0'and i['version_code']==58 and i['tests']==1007
assert sha(P/i['file'])==i['apk_sha256']
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
assert len(pins)>=210
graphics=json.loads((A/'graphics-audit.json').read_text());assert graphics['new_dimensions']==[1184,1728]and graphics['new_rooms']==96 and graphics['hero_silhouettes_redrawn']and graphics['new_hero_poses']==18 and graphics['simulation_rust_files_identical_to56']>20
cp=json.loads((A/'render-cpu.json').read_text());assert cp['status']=='PASS'and len(cp['scenes'])==5 and cp['pixel_equality_checked']
log=(A/'tests-all.log').read_text();assert 'FAILED'not in log;assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))==1007
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished `dev`'in(A/n).read_text()and'error:'not in(A/n).read_text()
g=json.loads((A/'generation-audit.json').read_text());assert g['generator_version']==10 and g['unique_material_maps']==66 and g['all_actor_samples_clear']
routes=(A/'routes.log').read_text();assert len(re.findall(r'OUTCOME Escaped',routes))==8 and 'OUTCOME Playing'not in routes and 'OUTCOME Dead'not in routes
assert 'PILOT_POLICY swept_lookahead=false'in routes and 'PILOT_POLICY swept_lookahead=true'in routes
for line in routes.splitlines():
 if 'OUTCOME Escaped'in line:assert 'seals[true, true, true]'in line
d=json.loads((A/'depth-routes.json').read_text());assert d['controls_only']and len(d['floors'])==4
assert all(f['wands_exactly_carried']and f['next_floor']==f['cleared_floor']+1 for f in d['floors'])
for n in ['landmark','province','surface','biome','material','blast','ecology','flow','flora','physics','habitat','sediment','graphics']:
 j=json.loads((A/f'{n}-audit.json').read_text());assert j['status']=='PASS',n
f=json.loads((A/'flora-audit.json').read_text());assert len(f['worlds'])==6
for w in f['worlds']:
 assert w['all_roots_real_soil']and sum(n>0 for n in w['counts'])>=4 and w['population']<=1100
 assert w['natural_tree_cut_test']['upper_segment_created']and w['natural_tree_cut_test']['max_center_displacement']>1
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['all_final_frames_reviewed']and len(review['frames'])==63
sets=[]
for name,n in [('nature-checks',14),('flora-checks',7),('depth-enemy-checks',3),('physics-checks',8),('sediment-checks',3),('surface-checks',5),('province-checks',8),('landmark-checks',15)]:
 j=json.loads((R/f'reports/v0.57-visuals/{name}.json').read_text());assert len(j['frames'])==n;sets+=j['frames'];assert j['binary_sha256']==review['desktop_binary_sha256']
assert sets==review['frames']
for row in sets:assert sha(R/row['file'])==row['sha256']
assert len({r['file']for r in sets})==63
lab=json.loads((R/'reports/v0.57-visuals/flora-checks.json').read_text())['frames'];samples={Path(r['file']).stem:r['sample']for r in lab}
# Snapshot is taken after releasing the movement key; the fern may already
# recover while the next bush is still bent. Verify fern passage in the real
# time-series, plus visible deformation in the photographed passage sample.
flora_rows=[json.loads(v)for v in re.findall(r'FLORA_AUDIT (.+)',(A/'runtime-flora.log').read_text())]
assert max(abs(r['plants'][1]['bend'])for r in flora_rows)>.15
assert max(abs(p['bend'])for p in samples['flora-passage-bend']['plants'])>.15
assert abs(samples['flora-spring-recovered']['plants'][1]['bend'])<.1
assert samples['flora-tree-severed']['branches']>0 and samples['flora-tree-settled']['wood']>0
assert any(p['heat']>180 for p in samples['flora-heated']['plants'])
pc=json.loads((R/'reports/v0.57-visuals/physics-checks.json').read_text())
assert all(c.get('no_jump_or_thrust',True) and c.get('actual_shot_detaches_bones',True) for c in pc['checks'])
sc=json.loads((R/'reports/v0.57-visuals/sediment-checks.json').read_text())
assert sc['all_fixture_regions_inside_active_window'] and sc['weak_loaded_membrane_released'] and sc['sand_sinks_in_water']
assert sc['solid_plus_loose_mass_constant']==3949 and sc['water_mass_constant']==1540 and sc['genuine_supported_sand_unchanged']==1943
sed=json.loads((A/'sediment-audit.json').read_text());assert len(sed['worlds'])==8 and len(sed['loaded_membranes'])==16
assert sed['sinking_payload_preserved'] and sed['blast_removed_rock_cells']>0
assert all(w['exposed_sand_undersides_not_cemented']==0 for w in sed['worlds'])

phy=json.loads((A/'physics-audit.json').read_text());assert len(phy['plant_geometries'])==6 and phy['skeletons']['unique_anatomies']==128
hab=json.loads((A/'habitat-audit.json').read_text());assert hab['controls_only_junk_floor_runs']==32 and len(hab['worlds'])==6
assert all(w['bare_rooms']>=8 and w['giant_current_height']>200 for w in hab['worlds'])
html=(R/'START_HERE.html').read_text();assert html.count('data:image/png;base64,')==14 and html.count('data:image/gif;base64,')==3 and 'https://'not in html
motion=json.loads((R/'reports/v0.57-visuals/motion-checks.json').read_text());assert motion['binary_sha256']==review['desktop_binary_sha256']and len(motion['animations'])==3
assert review['all_animation_captures_reviewed']and review['animation_captures']==36
for row in motion['animations']:assert sha(R/row['file'])==row['sha256']and row['frames']==12
assert all(row['sample']['fuel']==100.0 for row in sets if row['file'].endswith('/surface-start.png'))
packaged='--prepackage'not in sys.argv
if packaged:
 delivery=json.loads((A/'delivery.json').read_text());assert delivery['apk_sha256']==i['apk_sha256']and delivery['reviewed_frames']==63
 fallback=P/delivery['apk_zip'];assert sha(fallback)==delivery['apk_zip_sha256']
 with ZipFile(fallback)as z:
  assert z.testzip()is None and z.namelist()==[i['file']]
  assert hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 zpath=P/delivery['source_zip'];assert sha(zpath)==delivery['source_zip_sha256']
 with ZipFile(zpath)as z:
  assert z.testzip()is None
  assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem','.so'))or n.endswith('local.properties')for n in z.namelist())
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
   h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  assert z.read('README_RU.md')==(R/'README_RU.md').read_bytes()
  for row in sets:assert hashlib.sha256(z.read(row['file'])).hexdigest()==row['sha256']
report=dict(version='0.57.0',status='PASS',packaged=packaged,tests=1007,new_tests_since56=11,compiled_pins=len(pins),reviewed_actual_linux_frames=63,reviewed_motion_captures=36,actual_client_gifs=3,unique_static_maps=66,controls_only_escape_routes=8,pilot_policies=2,additional_natural_floors_cleared=4,flora_population_worlds=6,apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=review['limits'])
(A/('prepackage-audit.json'if not packaged else'final-audit.json')).write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final57 packaged='+str(packaged)+' /1007tests/sourcepins/63frames/66maps/8routes/4floors/6populations')
