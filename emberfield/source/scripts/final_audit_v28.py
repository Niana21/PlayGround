#!/usr/bin/env python3
from pathlib import Path
from zipfile import ZipFile
import os,json,hashlib,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v28'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
for name in ['compiled-inputs.json','delivery-inputs.json']:
 for n,h in json.loads((A/name).read_text()).items():assert sha(R/n)==h,(name,n)
i=json.loads((A/'apk-integrity.json').read_text());d=json.loads((A/'delivery.json').read_text());m=json.loads((A/'manual-runtime-review.json').read_text())
assert m['all_final_frames_reviewed'] and m['frames_reviewed']==132
assert len(m['checked'])==len({r['file'] for r in m['checked']})==132
for row in m['checked']:assert sha(R/row['file'])==row['sha256'],row['file']
for row in json.loads((A/'art-determinism.json').read_text())['checked']:assert sha(R/row['file'])==row['sha256']
for kind,want in [('game',116),('sim',495)]:
 t=(A/f'tests-{kind}.log').read_text();assert 'FAILED' not in t and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))==want
 assert 'Finished `dev`' in (A/f'clippy-{kind}.log').read_text()
assert not (A/'fmt.log').read_text() and (A/'assets.log').read_text().startswith('PASS:')
apk=R.parent/d['apk_file'];zp=R.parent/d['zip_file'];assert sha(apk)==i['apk_sha256']==d['apk_sha256'] and sha(zp)==d['zip_sha256']
with ZipFile(apk) as z:assert z.testzip() is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
with ZipFile(zp) as z:assert z.testzip() is None and hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
with ZipFile(R.parent/d['source_zip']) as z:
 assert z.testzip() is None
 assert not any(n.endswith(('.p12','.jks','.keystore','.so')) or n.endswith('local.properties') or '/jniLibs/' in n for n in z.namelist())
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(R.parent):
 dirs[:]=[n for n in dirs if n not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'Snapshot budget exceeded')
assert count<10000
report=dict(version='0.28.0',status='PASS within documented scope',tests=611,pins=125,frames_reviewed=132,held_frames=96,actual_input_frames=36,art_sheets_reviewed=14,runtime_sheets_reviewed=18,apk_sha256=sha(apk),zip_sha256=sha(zp),persisted_mib=round(size/1048576,2),persisted_files=count,rgba_page_growth_bytes=2621440,runtime_cache_soft_budget_bytes=12582912,physical_android_tested=False,limitations=['Development/debug;Android8+/ARM64/Vulkan1.1','No phone/emulator install/update/touch/lifecycle/FPS/PSS/thermal proof','132Linux frames include96held fixtures and36actual-input samples with prepared starts','Final-size conversion of54hero/330enemy/32prop poses, not new anatomical drawings for all','2world-unit canvas grid; fractional final window scaling retains unequal physical block widths','Raster cache soft budget may temporarily exceed12MiB/128entries to protect live frames'])
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('PASS final0.28:611tests/125pins/132reviewed frames/APK+identicalZIP+verified sourceZIP;persisted',report['persisted_mib'],'MiB')
