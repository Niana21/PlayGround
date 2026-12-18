#!/usr/bin/env python3
"""Independent final consistency checks; no device-performance assertions."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v60';D=R/'reports/v0.60-combat';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda n:json.loads((A/n).read_text())
i=load('apk-integrity.json');assert i['version']=='0.60.0'and i['version_code']==61
assert i['tests']==1063 and i['debug_hooks_absent']and i['signature_valid']and i['zipalign_16k']
pins=load('compiled-inputs.json');assert len(pins)==261
for n,h in pins.items():assert sha(R/n)==h,n
log=(A/'tests-all.log').read_text();assert 'FAILED'not in log
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))==1063
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished' in (A/n).read_text()and'error:'not in (A/n).read_text()
assert 'BUILD SUCCESSFUL'in(A/'build-android.log').read_text()
assert len(re.findall(r'OUTCOME Escaped',(A/'routes.log').read_text()))==8
r=load('reach-routes.json');assert r['status']=='PASS'and len(r['runs'])==6 and r['controls_only']and not r['teleport_heal_or_field_edits']
f=load('depth-routes.json');assert f['status']=='PASS'and len(f['floors'])==4 and f['controls_only']
assert all(q['vessel_exactly_carried']for q in f['floors'])
w=load('generation-audit.json');old=json.loads((R/'artifacts/v59/generation-audit.json').read_text());assert w==old and len(w['maps'])==66 and w['generator_version']==11
assert load('world-unchanged.json')['maps_compared']==66
cm=load('combat-material-audit.json');assert cm['status']=='PASS'and len(cm['scenes'])==20 and cm['direct_contact_and_afterburn_do_not_stack']
cc=json.loads((D/'combat-material-checks.json').read_text());assert len(cc['checks'])==5 and cc['normal_enemy_stats_and_timers']
assert next(q for q in cc['checks']if q['mode']=='oil')['gold']==8
assert next(q for q in cc['checks']if q['mode']=='wash')['real_flask_extinguished']
ra=load('reach-audit.json');assert ra['status']=='PASS'and ra['natural_bypasses']==70 and ra['surviving_material_signatures']==70
fl=load('flask-audit.json');assert fl['status']=='PASS'and fl['capacity']==192
for row in fl['scenes'][:2]:assert row['ticks']==720 and row['transferred']==576 and row['exact_mass_each_tick']and row['exact_enthalpy_each_tick']
assert fl['scenes'][2]['saved_wood_cells']==25 and fl['scenes'][2]['collected']==187
assert load('material-audit.json')['status']=='PASS'and load('blast-audit.json')['status']=='PASS'and load('flow-audit.json')['status']=='PASS'
review=load('manual-runtime-review.json');assert review['all_final_frames_reviewed']and len(review['frames'])==29
B=Path('/var/tmp/ember-v33-target/debug/emberfield')
# Binary may be absent after a later workspace restore; evidence still pins it.
if B.exists():assert sha(B)==review['binary_sha256']
frames=[]
for p in sorted(D.glob('*checks.json')):
 j=json.loads(p.read_text());assert j['version']=='0.60.0'and j['binary_sha256']==review['binary_sha256']
 assert not j['physical_android_tested']and not j['minimum_120fps_verified']
 for row in j['frames']:assert sha(R/row['file'])==row['sha256'];frames.append(row)
assert len(frames)==29 and {q['file']:q['sha256']for q in frames}=={q['file']:q['sha256']for q in review['frames']}
assert {str(p.relative_to(R))for p in D.glob('*.png')}=={q['file']for q in frames}
for n in ['capture-water.log','capture-combat.log','capture-surface.log']:assert 'PASS'in(A/n).read_text()and'Traceback'not in(A/n).read_text()
apk=P/i['file'];assert sha(apk)==i['apk_sha256']
with ZipFile(apk)as z:
 assert z.testzip()is None
 assert hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
 assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem'))for n in z.namelist())
page=(R/'START_HERE.html').read_text();assert page.count('data:image/png;base64,')==14 and 'https://'not in page
packaged='--prepackage'not in sys.argv
if packaged:
 de=load('delivery.json')
 for n,k in [('apk_file','apk_sha256'),('apk_zip','apk_zip_sha256'),('source_zip','source_zip_sha256')]:assert sha(P/de[n])==de[k],n
 with ZipFile(P/de['apk_zip'])as z:assert z.testzip()is None and z.namelist()==[i['file']]and hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 with ZipFile(P/de['source_zip'])as z:
  assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  assert z.read('README_RU.md')==(R/'README_RU.md').read_bytes()
  assert z.read('START_HERE.html')==(R/'START_HERE.html').read_bytes()
  assert not any(n.endswith(('.so','.p12','.pfx','.jks','.keystore','.key','.pem'))or '/build/'in n or 'local.properties'in n for n in names)
report=dict(version='0.60.0',version_code=61,status='PASS',packaged=packaged,tests=1063,new_tests=30,compiled_inputs=len(pins),maps_unchanged=66,generator=11,main_routes=8,selected_bypass_routes=6,real_floor_transitions=4,reviewed_client_png=29,reviewed_client_binary=review['binary_sha256'],combat_histories=20,combat_contact_ticks=3600,normal_enemy_stats_preserved=True,contact_and_afterburn_do_not_stack=True,minimum_combat_hud_gap_pixels=15,finite_transfer_ticks=1440,fire_control_ticks=360,apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=['No physical device/emulator/install/update/FPS proof','Prepared normal-stat combat/liquid fixtures separated from natural surface play','Selected routes only, not all approaches','Single-liquid inert inventory, no bottle throwing/mixing/chemistry/pressure/save'])
(A/'final-audit.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS60',json.dumps(report))
