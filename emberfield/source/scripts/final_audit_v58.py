#!/usr/bin/env python3
"""Verify final58 compilation, real frames, routes, APK and packaging."""
from pathlib import Path
from zipfile import ZipFile
from html.parser import HTMLParser
from PIL import Image
import hashlib,json,re,sys,base64,io
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v58';P=R.parent;D=R/'reports/v0.58-world'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());assert i['version']=='0.58.0'and i['version_code']==59 and i['tests']==1013
assert sha(P/i['file'])==i['apk_sha256']
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
log=(A/'tests-all.log').read_text();assert 'FAILED'not in log and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))==1013
assert (A/'fmt.log').read_text()==''
for n in ['clippy.log','clippy-audit42.log']:assert 'Finished `dev`'in(A/n).read_text()and'error:'not in(A/n).read_text()
g=json.loads((A/'generation-audit.json').read_text());assert g['generator_version']==11 and g['unique_material_maps']==66 and g['all_actor_samples_clear']
routes=(A/'routes.log').read_text();assert len(re.findall(r'OUTCOME Escaped',routes))==8 and 'OUTCOME Playing'not in routes and 'OUTCOME Dead'not in routes
assert 'PILOT_POLICY swept_lookahead=false'in routes and 'PILOT_POLICY swept_lookahead=true'in routes
for line in routes.splitlines():
 if 'OUTCOME Escaped'in line:assert 'seals[true, true, true]'in line
d=json.loads((A/'depth-routes.json').read_text());assert d['controls_only']and len(d['floors'])==4 and all(f['wands_exactly_carried']and f['next_floor']==f['cleared_floor']+1 for f in d['floors'])
r=json.loads((A/'reach-audit.json').read_text());assert r['status']=='PASS'and r['surviving_material_signatures']==r['natural_bypasses']and len(r['worlds'])==7
rr=json.loads((A/'reach-routes.json').read_text());assert rr['status']=='PASS'and rr['controls_only']and rr['natural_surface_start']and not rr['teleport_heal_or_field_edits']and len(rr['runs'])==6
assert all(x['outcome']=='Escaped'and all(x['seals'])for x in rr['runs'])
for n in ['landmark','province','surface','biome','material','blast','ecology','flow','flora','physics','habitat','sediment','world']:
 j=json.loads((A/f'{n}-audit.json').read_text());assert j['status']=='PASS',n
world=json.loads((A/'world-audit.json').read_text());assert world['material_maps_changed']==66 and world['unchanged_spawn_seals_exit_graph_cache_enemy_stock_worlds']==66 and world['dimensions']==[1184,1728]and world['logical_rooms']==96
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['all_final_frames_reviewed']and review['all_animation_captures_reviewed']
assert review['desktop_binary_sha256']==sha(Path('/var/tmp/ember-v33-target/debug/emberfield'))
sets=[]
for name,n in [('nature-checks',14),('flora-checks',7),('depth-enemy-checks',3),('physics-checks',8),('sediment-checks',3),('surface-checks',5),('province-checks',8),('landmark-checks',15),('reach-checks',12)]:
 j=json.loads((D/f'{name}.json').read_text());assert len(j['frames'])==n;sets+=j['frames'];assert j['binary_sha256']==review['desktop_binary_sha256']
assert sets==review['frames']and len(sets)==75 and len({r['file']for r in sets})==75
for row in sets:assert sha(R/row['file'])==row['sha256']
motion=json.loads((D/'motion-checks.json').read_text());assert motion['binary_sha256']==review['desktop_binary_sha256']and len(motion['animations'])==3
for row in motion['animations']:assert sha(R/row['file'])==row['sha256']and row['frames']==12
assert review['animation_captures']==36
class Images(HTMLParser):
 def __init__(self):super().__init__();self.src=[]
 def handle_starttag(self,t,a):
  if t=='img'and dict(a).get('src'):self.src.append(dict(a)['src'])
page=(R/'START_HERE.html').read_text();parser=Images();parser.feed(page);assert len(parser.src)==23 and 'https://'not in page
for s in parser.src:
 assert s.startswith('data:image/');im=Image.open(io.BytesIO(base64.b64decode(s.split(',',1)[1])));im.load()
assert page.count('data:image/png;base64,')==20 and page.count('data:image/gif;base64,')==3
(A/'overview-integrity.json').write_text(json.dumps(dict(status='PASS',embedded_png=20,embedded_gif=3,external_resources=0,all_images_decoded=True,sha256=sha(R/'START_HERE.html')),indent=2)+'\n')
packaged='--prepackage'not in sys.argv
if packaged:
 delivery=json.loads((A/'delivery.json').read_text());assert delivery['apk_sha256']==i['apk_sha256']and delivery['reviewed_frames']==75
 for key in ['apk_zip','source_zip']:assert sha(P/delivery[key])==delivery[key+'_sha256']
 with ZipFile(P/delivery['apk_zip'])as z:
  assert z.testzip()is None and z.namelist()==[i['file']];assert hashlib.sha256(z.read(i['file'])).hexdigest()==i['apk_sha256']
 with ZipFile(P/delivery['source_zip'])as z:
  assert z.testzip()is None
  assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem','.so'))or n.endswith('local.properties')for n in z.namelist())
  for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
   h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
  for n in ['README_RU.md','START_HERE.html']:assert z.read(n)==(R/n).read_bytes()
  for row in sets:assert hashlib.sha256(z.read(row['file'])).hexdigest()==row['sha256']
report=dict(version='0.58.0',status='PASS',packaged=packaged,tests=1013,new_tests_since57=6,compiled_pins=len(pins),reviewed_actual_linux_frames=75,reviewed_motion_captures=36,actual_client_gifs=3,unique_static_maps=66,controls_only_escape_routes=8,additional_controls_only_bypass_escape_runs=6,additional_natural_floors_cleared=4,physical_optional_bypasses_checked=r['natural_bypasses'],final_material_signatures=r['surviving_material_signatures'],apk_sha256=i['apk_sha256'],physical_android_tested=False,minimum_120fps_verified=False,limits=review['limits'])
(A/('prepackage-audit.json'if not packaged else'final-audit.json')).write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS final58 packaged='+str(packaged),report)
