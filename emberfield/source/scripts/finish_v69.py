#!/usr/bin/env python3
"""One verified source/APK bundle plus direct APK; no signing secrets."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,os
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v69'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
r=json.loads((A/'release-audit.json').read_text());assert r['status']=='PASS'and r['release_ready']
i=json.loads((A/'apk-integrity.json').read_text());apk=P/i['file'];assert sha(apk)==i['apk_sha256']
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
review=json.loads((A/'release-manual-review.json').read_text());assert len(review['frames'])==18
for row in review['frames']:assert sha(R/row['file'])==row['sha256']
# Replace superseded68 downloads only after the new source/APK archive is verified.
history=P/'.cache/ember-v48-history/rotation69';history.mkdir(parents=True,exist_ok=True)
oldfiles=[(P/'EMBERFIELD-0.68.0.apk','f303bc47b124dcf6efbcfc734bbf9e6e418e263a8a302f8e7aadf2557fdc1295'),(P/'emberfield68.zip','0497c1003c52cb4c707f46191cb0d5c6c76351f29084283907affd38ee908189')]
(A/'historical-download-rotation.json').write_text(json.dumps(dict(reason='Snapshot budget: superseded68downloads move to excluded historical cache only AFTER verified69archive. Original hashes retained; cache not guaranteed across sessions.',files=[dict(file=str(p.relative_to(P)),sha256=h)for p,h in oldfiles]),indent=2)+'\n')
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files += [p for p in(R/tree).rglob('*')if p.is_file()and '__pycache__'not in p.parts]
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files += [p for p in A.rglob('*')if p.is_file()and p.name not in ['delivery.json','packaging.log']]
files += [p for p in(R/'reports/v0.69-release').rglob('*')if p.is_file()]
for n in ['compiled-inputs.json','release-generation-audit.json','release-natural-exploration.json','release-seam-roundtrips.json','apk-integrity.json','delivery.json','release-routes.log']:files.append(R/'artifacts/v68'/n)

files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
bundle=P/'emberfield69.zip'
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD 0.69.0 / code70 / gen13\n\n'+apk.name+' — Android8+ / ARM64 / Vulkan1.1 development/debug APK.\nsource/ — matching source, assets, scripts and acceptance evidence.\nsource/START_HERE.html — offline illustrated release overview.\nsource/docs/SHADOWS-COMPLETION-0.69.md — implementation, research and limitations.\n\n1194tests,301pins,18reviewed PNG:12prepared production comparisons,6actual Linux with mousecast and measured keyboard+thrust return. Sim/AI/generator unchanged from68. Terrain transitions intentionally revised, entity and light masks preserved. Paired kernels mostly3-12percent cheaper,one+1.6percent,not phoneFPS. No physical Android, FPS, multitouch/lifecycle/update/thermal proof. Signing secrets, SDK/NDK and caches NOT included.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or '/build/'in n for n in names)
 assert json.loads(z.read('source/artifacts/v69/release-audit.json'))['release_ready']
# Only after the new bundle is verified, rotate superseded files with exact hashes.
for p,h in oldfiles:
 if p.exists():
  assert sha(p)==h;q=history/p.name
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'};size=count=0
for root,dirs,ns in os.walk(P):
 dirs[:]=[d for d in dirs if d not in ex]
 for n in ns:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot limit')
report=dict(version='0.69.0',version_code=70,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,tests=r['tests'],reviewed_frames=18,natural_roundtrips=r['natural_roundtrips'],natural_attempts=7,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.69.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in [apk,bundle]));print('DELIVERY69_PASS',json.dumps(report))
