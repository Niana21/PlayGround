#!/usr/bin/env python3
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import hashlib,json,re,base64,io,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v34';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());d=json.loads((A/'delivery.json').read_text());m=json.loads((A/'manual-runtime-review.json').read_text());v=json.loads((R/'reports/v0.34-worlds/runtime-checks.json').read_text())
assert i['version_code']==d['version_code']==35 and i['tests']==d['tests']==558
assert i['physical_android_tested'] is False and i['debug_hooks_absent'] and i['side_view_only']
assert i['signature_valid'] and i['zipalign_16k'] and i['packaged_native_matches_reproduced_compile_and_strip']
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
assert len(m['frames'])==24 and m['frames']==v['frames'] and len(m['exact_4px_world_crops'])==9
assert m['all_final_frames_reviewed'] and m['binary_sha256']==v['binary_sha256']
for row in m['frames']:assert sha(R/row['file'])==row['sha256'],row['file']
for n in m['exact_4px_world_crops']:
 cr=Image.open(R/n).convert('RGB').crop((0,112,1280,672));assert cr.resize((320,140),Image.Resampling.NEAREST).resize(cr.size,Image.Resampling.NEAREST).tobytes()==cr.tobytes()
assert len(re.findall(r'OUTCOME Escaped',(A/'routes.log').read_text()))==8
assert 'FAILED' not in (A/'tests-all.log').read_text()
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',(A/'tests-all.log').read_text())))==558
assert (A/'fmt.log').read_text()==''
assert 'Finished `dev`' in (A/'clippy.log').read_text() and 'error:' not in (A/'clippy.log').read_text()
apk=P/d['apk_file'];assert sha(apk)==i['apk_sha256']==d['apk_sha256']
with ZipFile(apk) as z:assert z.testzip() is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
with ZipFile(P/d['zip_file']) as z:assert z.testzip() is None and hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
assert sha(P/d['zip_file'])==d['zip_sha256']
with ZipFile(P/d['source_zip']) as z:
 assert z.testzip() is None
 for n in z.namelist():assert not n.endswith(('.p12','.pfx','.jks','.keystore','.so')) and 'jniLibs/' not in n and not n.endswith('local.properties')
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n;assert z.read(n)==(R/n).read_bytes(),n
 for n in ['crates/sim/src/cave.rs','crates/game/src/cavern.rs','android/app/src/main/java/org/emberfield/prototype/remains/LauncherActivity.java','scripts/final_audit_v34.py']:assert z.read(n)==(R/n).read_bytes(),n
assert sha(P/d['source_zip'])==d['source_zip_sha256']
gen=json.loads((A/'generation-audit.json').read_text());assert gen['unique_material_maps']==66 and gen['all_actor_samples_clear']
assert m['actions'][0]['verified'] and m['actions'][0]['seeds'][0]!=m['actions'][0]['seeds'][1]==m['actions'][0]['seeds'][2]
page=(R/'START_HERE.html').read_text();images=re.findall(r'src="(data:image/[^\"]+)"',page);assert len(images)==7
for uri in images:Image.open(io.BytesIO(base64.b64decode(uri.split(',',1)[1],validate=True))).verify()
assert not re.search(r'<(?:script|img|link)[^>]+(?:src|href)=[\"\']https?://',page)
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(P):
 dirs[:]=[n for n in dirs if n not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576 and count<10000,(size/1048576,count)
report=dict(status='PASS within documented scope',version='0.34.0',version_code=35,tests=558,source_pins=135,reviewed_linux_frames=24,exact_4px_world_crops=9,natural_input_simulation_routes=8,unique_raster_maps_audited=66,physical_android_tested=False,apk_sha256=sha(apk),snapshot_mib=round(size/1048576,2),snapshot_files=count,limits=i['limits'])
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final0.34/code35:558tests/135pins/24Linuxframes/9exact-world-crops/8controls-only-escapes/66rasters/APK+ZIP+sourceZIP;',report['snapshot_mib'],'MiB')
