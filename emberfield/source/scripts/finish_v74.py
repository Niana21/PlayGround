#!/usr/bin/env python3
"""Verified source+APK ZIP, then retire superseded generated outputs for snapshot budget.
No signing key/SDK/NDK/build/native intermediates packaged. Re-runnable.
"""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,os
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v74';H=P/'.cache/emberfield74/verified-history';H.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();load=lambda p:json.loads(p.read_text())
r=load(A/'release-audit.json');i=load(A/'apk-integrity.json');pins=load(A/'compiled-inputs.json');apk=P/i['file'];bundle=P/'emberfield74.zip'
assert r['release_ready']and r['tests']==1332 and len(r['substantive_improvements'])==22 and sha(apk)==i['apk_sha256']
for n,h in pins.items():assert sha(R/n)==h,n
review=load(A/'release-manual-review.json')
for f in review['frames']:assert sha(R/f['file'])==f['sha256']
old=load(R/'artifacts/v73/delivery.json')
oldfiles=[(P/old['apk_file'],old['apk_sha256']),(P/old['bundle_file'],old['bundle_sha256'])]
# Preserve byte/hash/CRC-checked copies before retiring loose generated evidence.
# Cache is excluded from future snapshots; manifests remain, old images need not.
folders=[R/'reports'/v for v in ['v0.59-fluids','v0.60-combat','v0.52-craft','v0.53-organic','v0.54-surface','v0.66-cover','v0.67-release','v0.67-visibility']]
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
rotationfile=A/'historical-generated-rotation.json'
if rotation:
 rotationfile.write_text(json.dumps(dict(reason='Keep persistent workspace below127MiB after verified74ZIP. Superseded73downloads and historical generated59/60/52/53/54/66/67 screenshots may be retired; current72/73/74evidence, source, assets and signing key untouched.',cache_persistence_guaranteed=False,old_downloads=[dict(file=p.name,sha256=h)for p,h in oldfiles],evidence=rotation),ensure_ascii=False,indent=2)+'\n')
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle','artifacts/v74','artifacts/v73','artifacts/v72','artifacts/research-noita','reports/v0.74-release']:
 files.extend(p for p in(R/tree).rglob('*')if p.is_file()and'__pycache__'not in p.parts and p.name not in ['delivery.json','packaging.log'])
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
for v in [70,71]:
 for n in ['compiled-inputs.json','release-generation-audit.json','release-natural-exploration.json','release-seam-roundtrips.json','apk-integrity.json','release-audit.json','release-routes.log']:
  p=R/f'artifacts/v{v}'/n
  if p.exists():files.append(p)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD 0.74.0 / code75 / gen13 — Полевой протокол\n\n'+apk.name+' — Android8+ / ARM64 / Vulkan1.1 development/debug.\nsource/ — matching source/assets/tests/research/audit.\nsource/START_HERE.html — offline overview with actual Linux client frames.\nsource/docs/RELEASE-0.74-RU.md — 22 features,6 reproduced fixes,6 deepened mechanics, rejected regression, tests and limits.\n\n1332tests /322pins /28LinuxPNG /66worlds /8main routes. Natural5/7,prepared12/26; failures retained.4096decks/1978368oracle states. No physicalAndroid/FPS/touch/lifecycle/install/thermal proof or exactNoita parity. No signing keys/SDK/NDK/native intermediates/caches. Previous user download failure not yet confirmed fixed.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or'/build/'in n for n in names)
 assert load(A/'release-audit.json')==json.loads(z.read('source/artifacts/v74/release-audit.json'))
# Only after complete new ZIP verification.
for p,h in oldfiles:
 if p.exists():
  assert sha(p)==h;q=H/p.name
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
def usage():
 size=count=0
 for root,dirs,ns in os.walk(P):
  dirs[:]=[d for d in dirs if d not in ex]
  for n in ns:
   p=Path(root)/n
   if not p.is_symlink():size+=p.stat().st_size;count+=1
 return size,count
retired=[]
for plan in rotation:
 if usage()[0]<126*1048576:break
 folder=R/plan['folder'];archive=H/plan['archive_name'];assert sha(archive)==plan['archive_sha256']
 for n,h in plan['files'].items():assert sha(R/n)==h,n
 shutil.rmtree(folder);retired.append(plan['folder'])
size,count=usage();assert size<127*1048576,(size/1048576,'snapshot budget')
report=dict(version='0.74.0',version_code=75,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,substantive_improvements=22,confirmed_fixes=6,deepened_mechanics=6,tests=1332,actual_linux_frames=28,natural_roundtrips=5,natural_attempts=7,prepared_roundtrips=12,prepared_attempts=26,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,retired_generated_folders=retired,physical_android_tested=False,minimum_120fps_verified=False,exact_noita_parity=False,download_problem_resolved=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.74.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in[apk,bundle]));print('DELIVERY74_PASS',json.dumps(report))
