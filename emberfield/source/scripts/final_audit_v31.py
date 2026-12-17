#!/usr/bin/env python3
"""Independent final release/package scope audit. No device claims."""
from pathlib import Path
from zipfile import ZipFile
import os,json,hashlib,re,base64,io
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v31'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
for name in ['compiled-inputs.json','delivery-inputs.json']:
 for n,h in json.loads((A/name).read_text()).items():assert sha(R/n)==h,(name,n)
i=json.loads((A/'apk-integrity.json').read_text());d=json.loads((A/'delivery.json').read_text());m=json.loads((A/'manual-runtime-review.json').read_text());v=json.loads((A/'frame-verification.json').read_text())
assert m['all_final_frames_reviewed'] and m['frames_reviewed']==144
assert len(m['checked'])==len({r['file'] for r in m['checked']})==144
assert m['checked']==v['checked']
for row in m['checked']:assert sha(R/row['file'])==row['sha256'],row['file']
assert len(v['native_grid_crops'])==79 and all(x['native_2_by_2_world_crop_exact'] for x in v['native_grid_crops'])
assert len(v['native_grid_excluded'])==1 and m['genuine_game_choice_frames']==1
assert m['runtime_sheets_reviewed']==20 and m['extra_hero_motion_crops_reviewed']==3
assert m['held_fixture_frames']==96 and m['prepared_actual_game_input_frames']==36 and m['normal_menu_frames']==12
for n,h in json.loads((A/'determinism.json').read_text())['files'].items():assert sha(R/n)==h,n
for kind,want in [('game',118),('sim',495)]:
 t=(A/f'tests-{kind}.log').read_text();assert 'FAILED' not in t and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))==want
 assert 'Finished `dev`' in (A/f'clippy-{kind}.log').read_text()
assert not (A/'fmt.log').read_text() and (A/'assets.log').read_text().startswith('PASS:')
assert 'Ran 7 tests' in (A/'tests-art.log').read_text() and (A/'tests-art.log').read_text().rstrip().endswith('OK')
assert i['total_tests']==613 and i['version_code']==32 and i['compiled_input_pins_verified']==126
assert i['physical_android_tested'] is False and i['all_smoke_hooks_absent'] is True
art=json.loads((A/'art-review.json').read_text());assert art['manual_art_sheets_reviewed']==8 and art['rgba_growth_bytes']==0
assert art['new_enemy_types']==19 and art['new_enemy_walk_frames']==114 and art['new_enemy_action_frames']==48 and art['unchanged_other_sprite_regions']==682
apk=R.parent/d['apk_file'];zp=R.parent/d['zip_file'];assert sha(apk)==i['apk_sha256']==d['apk_sha256'] and sha(zp)==d['zip_sha256']
with ZipFile(apk) as z:
 assert z.testzip() is None
 native=z.read('lib/arm64-v8a/libemberfield.so');assert hashlib.sha256(native).hexdigest()==i['native_sha256'] and b'EMBERFIELD_SMOKE_' not in native
 for n in ['assets/sprites/ui-frame.png','assets/maps/environment.png','assets/maps/environment.json','assets/sprites/atlas.png','assets/sprites/actions.png']:
  assert (R/n).read_bytes() in native,n
with ZipFile(zp) as z:assert z.testzip() is None and hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
with ZipFile(R.parent/d['source_zip']) as z:
 assert z.testzip() is None
 assert not any(n.endswith(('.p12','.jks','.keystore','.so')) or n.endswith('local.properties') or '/jniLibs/' in n for n in z.namelist())
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
 for n in ['scripts/art_world_v31.py','scripts/art_enemies_v31.py','scripts/test_art_v31.py','scripts/baseline_regions_v31.json','scripts/final_audit_v31.py']:
  assert z.read(n)==(R/n).read_bytes(),n
page=(R/'START_HERE.html').read_text();assert 'data:image/gif;base64,' in page and len(page)>500000
assert not re.search(r'<(?:script|img|link)[^>]+(?:src|href)=[\"\']https?://',page)
# Verify every embedded bitmap, including comparison images inside inline JSON.
embedded=re.findall(r'src="(data:image/[^\"]+)"',page)
scenes=json.loads(re.search(r'const scenes=(.*?);const buttons=',page).group(1))
for scene in scenes:embedded.extend([scene['before'],scene['after']])
assert len(embedded)==20
for url in embedded:Image.open(io.BytesIO(base64.b64decode(url.split(',',1)[1],validate=True))).verify()
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(R.parent):
 dirs[:]=[n for n in dirs if n not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'Snapshot budget exceeded')
assert count<10000
report=dict(version='0.31.0',status='PASS within documented scope',tests=613,art_contracts=7,pins=126,frames_reviewed=144,held_frames=96,actual_game_input_frames=36,normal_menu_frames=12,art_sheets_reviewed=8,runtime_sheets_reviewed=20,hero_motion_crops_reviewed=3,exact_native_world_grid_crops=79,apk_sha256=sha(apk),zip_sha256=sha(zp),source_zip_sha256=sha(R.parent/d['source_zip']),persisted_mib=round(size/1048576,2),persisted_files=count,rgba_page_growth_bytes=0,physical_android_tested=False,limitations=m['limitations'])
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS final0.31:613tests/126pins/144reviewed frames/APK+identicalZIP+verified sourceZIP;persisted',report['persisted_mib'],'MiB')
