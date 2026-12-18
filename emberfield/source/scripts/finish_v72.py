#!/usr/bin/env python3
"""Verify current source+APK ZIP BEFORE byte/hash-verified old generated rotation.
Signing key, generated .so, SDK/NDK/build/cache never enter the deliverable.
"""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,os
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v72';H=P/'.cache/ember-v48-history/rotation72';H.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
load=lambda p:json.loads(p.read_text())
r=load(A/'release-audit.json');i=load(A/'apk-integrity.json');pins=load(A/'compiled-inputs.json');apk=P/i['file']
assert r['release_ready']and r['version']=='0.72.0'and sha(apk)==i['apk_sha256']
assert len(r['substantive_improvements'])==16 and r['tests']==1272
for n,h in pins.items():assert sha(R/n)==h,n
review=load(A/'release-manual-review.json');assert len(review['frames'])==27
for f in review['frames']:assert sha(R/f['file'])==f['sha256']
oldfiles=[(P/'EMBERFIELD-0.71.0.apk','7c6ad373b35e31fae0f7a4aa4c1f3d3164f17857245240c6af41f6c34fca8a12'),(P/'emberfield71.zip','384443e46d1a9f2da595dbaa27cd6cd700d74578fa34fd3dee2a40c03dfaab8b')]
# Obsolete loose generated reports are not build inputs or user source. Preserve
# independent CRC/byte/hash archives first; cache is explicitly not persistent.
folders=[R/'reports/v0.71-release',R/'reports/v0.58-world',R/'reports/v0.62-wands']
rotation=[]
for folder in folders:
 if not folder.exists():continue
 entries=sorted(p for p in folder.rglob('*')if p.is_file());hashes={str(p.relative_to(R)):sha(p)for p in entries};archive=H/(folder.name+'-evidence.zip')
 with ZipFile(archive,'w',ZIP_DEFLATED)as z:
  for p in entries:z.write(p,str(p.relative_to(R)))
 with ZipFile(archive)as z:
  assert z.testzip()is None
  for p in entries:assert z.read(str(p.relative_to(R)))==p.read_bytes()
 rotation.append(dict(folder=str(folder.relative_to(R)),archive_name=archive.name,archive_sha256=sha(archive),files=hashes))
(A/'historical-generated-rotation.json').write_text(json.dumps(dict(reason='Snapshot below127MiB. Rotate superseded71downloads and obsolete generated71/58/62evidence ONLY after new72ZIP passes all source/APK/hash/CRC checks. No source, key, current72evidence or compiled input removed.',old_downloads=[dict(file=p.name,sha256=h)for p,h in oldfiles],evidence=rotation,cache_persistence_guaranteed=False),ensure_ascii=False,indent=2)+'\n')
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files += [p for p in(R/tree).rglob('*')if p.is_file()and'__pycache__'not in p.parts]
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files += [p for p in A.rglob('*')if p.is_file()and p.name not in ['delivery.json','packaging.log']]
files += [p for p in(R/'reports/v0.72-release').rglob('*')if p.is_file()]
for v in [70,71]:
 for n in ['compiled-inputs.json','release-generation-audit.json','release-natural-exploration.json','release-seam-roundtrips.json','apk-integrity.json','delivery.json','release-audit.json','release-routes.log']:
  p=R/f'artifacts/v{v}'/n
  if p.exists():files.append(p)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
bundle=P/'emberfield72.zip'
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD0.72.0 / code73 / gen13\n\n'+apk.name+' — Android8+ / ARM64 / Vulkan1.1 development/debug.\nsource/ — matching source/assets/tests/research/audit.\nsource/START_HERE.html — offline actual client screenshots and checks.\nsource/docs/DEEP-AUDIT-0.72.md — Noita study,16real improvements, rejected regressions, final checks and explicit differences.\n\n1272tests,309compiled pins,27reviewedPNG.4096decks/1978368oracle states.66worlds unchanged,8main routes,4/7natural,12/26preparedreturns,all prior successful attempts preserved. No physicalAndroid/FPS/touch/lifecycle/install/thermal proof or fullNoita parity. No signing keys/SDK/NDK/caches.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or'/build/'in n for n in names)
 assert json.loads(z.read('source/artifacts/v72/release-audit.json'))==r
# Only now retire the old generated outputs, independently byte/hash verified.
for p,h in oldfiles:
 if p.exists():
  assert sha(p)==h;q=H/p.name
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
for plan in rotation:
 folder=R/plan['folder'];archive=H/plan['archive_name'];assert sha(archive)==plan['archive_sha256']
 for n,h in plan['files'].items():assert sha(R/n)==h,n
 target=H/(folder.name+'-loose');assert not target.exists();shutil.move(folder,target)
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'};size=count=0
for root,dirs,ns in os.walk(P):
 dirs[:]=[d for d in dirs if d not in ex]
 for n in ns:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot budget')
report=dict(version='0.72.0',version_code=73,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,substantive_improvements=16,tests=r['tests'],reviewed_frames=27,natural_roundtrips=r['natural_roundtrips'],natural_attempts=7,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False,exact_noita_parity=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.72.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in[apk,bundle]));print('DELIVERY72_PASS',json.dumps(report))
