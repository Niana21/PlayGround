#!/usr/bin/env python3
"""Verified matching source/APK bundle; retire generated duplicates only after CRC+SHA."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,os,shutil
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v75';H=P/'.cache/emberfield75/verified-history';H.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda p:json.loads(p.read_text())
r=load(A/'release-audit.json');i=load(A/'apk-integrity.json');pins=load(A/'compiled-inputs.json');apk=P/i['file'];bundle=P/'emberfield75.zip'
assert r['release_ready']and r['tests']==1345 and len(r['substantive_improvements'])==20 and sha(apk)==i['apk_sha256']
for n,h in pins.items():assert sha(R/n)==h,n
for f in load(A/'release-manual-review.json')['frames']:assert sha(R/f['file'])==f['sha256']
# Persistent, reversible archive of superseded generated logs, not user source.
archive=R/'artifacts/historical-logs54-71.zip';index=R/'artifacts/historical-log-index.json'
if not index.exists():
 logs=sorted(p for v in range(54,72)for p in(R/f'artifacts/v{v}').glob('*.log')if p.stat().st_size>32768)
 hashes={str(p.relative_to(R)):sha(p)for p in logs}
 with ZipFile(archive,'w',ZIP_DEFLATED,compresslevel=9)as z:
  for p in logs:z.write(p,str(p.relative_to(R)))
 with ZipFile(archive)as z:
  assert z.testzip()is None
  for n,h in hashes.items():assert hashlib.sha256(z.read(n)).hexdigest()==h
 index.write_text(json.dumps(dict(reason='Reversible compression of superseded generated logs to fit persistent workspace; no source/assets/current75evidence removed',archive=str(archive.relative_to(R)),archive_sha256=sha(archive),files=hashes,restore='Unzip historical-logs54-71.zip at source root; original paths and SHA256 are recorded here.'),indent=2)+'\n')
rotation=load(index);assert sha(archive)==rotation['archive_sha256']
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle','artifacts/v75','artifacts/v74','artifacts/v73','artifacts/v72','artifacts/research-noita','reports/v0.75-release','reports/v0.75-landscape']:
 files.extend(p for p in(R/tree).rglob('*')if p.is_file()and'__pycache__'not in p.parts and p.name not in['delivery.json','packaging.log'])
# Preserve historical JSON schemas/observations used by audit/capture scripts.
files.extend(p for v in range(40,72)for p in(R/f'artifacts/v{v}').glob('*.json'))
files.extend([archive,index])
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD0.75.0/code76/gen14 — Порода и ландшафт\n\n'+apk.name+' — Android8+/ARM64/Vulkan1.1 development/debug.\nsource/ — matching source/assets/tests/docs/evidence.\nsource/START_HERE.html — offline overview; actual Linux frames, not Android.\nsource/docs/RELEASE-0.75-RU.md —20codechanges,1345tests,324pins,41frames,66maps,8main routes.\n\nPrepared:16/38in original1500tickbudget;30/38with explicit1500ticknearest-cell extension. All12historical prepared successes preserved in originalbudget. Natural4/7originalbudget,7/7with extension; ratios not like-for-like improvement claim.\nNo physical Android/FPS/touch/lifecycle/thermal/install proof or exactNoita engine parity. No signing key/SDK/NDK/native intermediate/reference texture imports. Download failure not confirmed resolved.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or'/build/'in n for n in names)
 assert r==json.loads(z.read('source/artifacts/v75/release-audit.json'))
# Only after all new contents are verified: move superseded downloads to cache.
old=load(R/'artifacts/v74/delivery.json')
for n,h in[(old['apk_file'],old['apk_sha256']),(old['bundle_file'],old['bundle_sha256'])]:
 p=P/n
 if p.exists():
  assert sha(p)==h;q=H/n
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
for n,h in rotation['files'].items():
 p=R/n
 if p.exists():assert sha(p)==h;p.unlink()
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,ds,ns in os.walk(P):
 ds[:]=[d for d in ds if d not in ex]
 for n in ns:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot budget')
report=dict(version='0.75.0',version_code=76,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,substantive_improvements=20,tests=1345,actual_linux_frames=41,worlds=66,main_routes_escaped=8,natural_roundtrips=7,natural_attempts=7,prepared_roundtrips=30,prepared_attempts=38,route_pilot_extension_explicit=True,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False,exact_noita_parity=False,download_problem_resolved=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.75.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in[apk,bundle]));print('DELIVERY75_PASS',json.dumps(report))
