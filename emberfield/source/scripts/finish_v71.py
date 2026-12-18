#!/usr/bin/env python3
"""Verify71source+APK archive before rotating superseded generated downloads/evidence."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,os
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v71';H=P/'.cache/ember-v48-history/rotation71';H.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
r=load(A/'release-audit.json');i=load(A/'apk-integrity.json');pins=load(A/'compiled-inputs.json');apk=P/i['file']
assert r['release_ready']and r['version']=='0.71.0'and sha(apk)==i['apk_sha256']
for n,h in pins.items():assert sha(R/n)==h,n
review=load(A/'release-manual-review.json');assert len(review['frames'])==22
for f in review['frames']:assert sha(R/f['file'])==f['sha256']
oldfiles=[(P/'EMBERFIELD-0.70.0.apk','ea39d38d11b9bd5e90d04cbc6198505f42b0ec16564949f642e07c994b562b64'),(P/'emberfield70.zip','6e7befc85e8708775ac1a00c08f3ee25d4838f5ff91909c3732b6cc4e1e7077a')]
(A/'historical-download-rotation.json').write_text(json.dumps(dict(reason='Persisted snapshot budget: rotate generated superseded70downloads ONLY after new71archive passes CRC/source/APK hashes. Excluded cache is not guaranteed across sessions.',files=[dict(file=p.name,sha256=h)for p,h in oldfiles]),indent=2)+'\n')
# Retire only old generated screenshots, byte-verified against known old archives.
plans=[(R/'reports/v0.70-release',H/'emberfield70.zip','reports-v0.70-release'),(R/'reports/v0.68-release',P/'.cache/ember-v48-history/rotation69/emberfield68.zip','reports-v0.68-release')]
(A/'historical-evidence-rotation.json').write_text(json.dumps(dict(reason='Keep snapshot below127MiB safety budget; no current71evidence or compiled source removed. Superseded reports70/68 checked against original archived bytes before moving.',directories=[str(p.relative_to(R))for p,_,_ in plans],cache_persistence_guaranteed=False),indent=2)+'\n')
# Earlier dev66screens are scratch/generated evidence, not71inputs. Preserve a
# separately CRC/hash-verified historical ZIP before retiring their loose copy.
dev=R/'reports/v0.66-dev';devzip=H/'retired-dev66-evidence.zip';devmanifest=A/'retired-generated-dev66-evidence.json'
if dev.exists():
 entries=sorted(p for p in dev.rglob('*')if p.is_file());hashes={str(p.relative_to(R)):sha(p)for p in entries}
 with ZipFile(devzip,'w',ZIP_DEFLATED)as z:
  for p in entries:z.write(p,str(p.relative_to(R)))
 with ZipFile(devzip)as z:
  assert z.testzip()is None
  for n,h in hashes.items():assert hashlib.sha256(z.read(n)).hexdigest()==h
 devmanifest.write_text(json.dumps(dict(reason='Loose obsolete generateddev66screens retired for snapshot headroom only AFTER71archive accepted; retained exact hashes and independently verified historicalZIP in excludedcache,not guaranteed across sessions.',historical_zip_sha256=sha(devzip),files=hashes),indent=2)+'\n')
else:assert devmanifest.exists()
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files += [p for p in(R/tree).rglob('*')if p.is_file()and'__pycache__'not in p.parts]
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files += [p for p in A.rglob('*')if p.is_file()and p.name not in ['delivery.json','packaging.log']]
files += [p for p in(R/'reports/v0.71-release').rglob('*')if p.is_file()]
for n in ['compiled-inputs.json','release-generation-audit.json','release-natural-exploration.json','release-seam-roundtrips.json','apk-integrity.json','delivery.json','release-audit.json','release-routes.log']:files.append(R/'artifacts/v70'/n)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
bundle=P/'emberfield71.zip'
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD0.71.0 / code72 / gen13\n\n'+apk.name+' — Android8+ / ARM64 / Vulkan1.1 development/debug.\nsource/ — matching source/assets/tests/audit. source/START_HERE.html — offline actual70/71comparisons.\nsource/docs/DEEP-AUDIT-0.71.md — reproduced sparse-fire and hostile-through-wall fixes, Noita study, measured costs and deferred work.\n\n1219tests,306pins,22reviewedPNG.16prepared rasters with zero-difference controls,6actualLinuxinput captures.70material colours and visibility preserved. No new bigbuffers/cap increase; exact sparse light adds0.054..0.216mskernel p50,not global acceleration.66worlds unchanged,8main routes,4/7natural,12/26preparedreturns. No physicalAndroid/FPS/touch/lifecycle/install/thermal proof or fullNoita parity. No signing keys/SDK/NDK/caches.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or'/build/'in n for n in names)
 assert json.loads(z.read('source/artifacts/v71/release-audit.json'))==r
# Only now retire superseded generated outputs, with byte/hash checks first.
for p,h in oldfiles:
 if p.exists():
  assert sha(p)==h;q=H/p.name
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
for folder,archive,dest in plans:
 if folder.exists():
  with ZipFile(archive)as z:
   assert z.testzip()is None
   for p in folder.rglob('*'):
    if p.is_file():assert z.read('source/'+str(p.relative_to(R)))==p.read_bytes(),str(p)
  target=H/dest;assert not target.exists();shutil.move(folder,target)
if dev.exists():
 assert sha(devzip)==load(devmanifest)['historical_zip_sha256']
 for n,h in load(devmanifest)['files'].items():assert sha(R/n)==h,n
 target=H/'reports-v0.66-dev';assert not target.exists();shutil.move(dev,target)
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'};size=count=0
for root,dirs,ns in os.walk(P):
 dirs[:]=[d for d in dirs if d not in ex]
 for n in ns:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot budget')
report=dict(version='0.71.0',version_code=72,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,tests=r['tests'],reviewed_frames=22,natural_roundtrips=r['natural_roundtrips'],natural_attempts=7,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.71.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in [apk,bundle]));print('DELIVERY71_PASS',json.dumps(report))
