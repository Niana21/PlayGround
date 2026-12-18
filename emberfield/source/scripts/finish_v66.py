#!/usr/bin/env python3
"""One verified source/APK bundle plus direct APK; no signing secrets."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,os
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v66'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
r=json.loads((A/'release-audit.json').read_text());assert r['status']=='PASS'and r['release_ready']
i=json.loads((A/'apk-integrity.json').read_text());apk=P/i['file'];assert sha(apk)==i['apk_sha256']
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
review=json.loads((A/'manual-runtime-review.json').read_text());assert len(review['frames'])==19
for row in review['frames']:assert sha(R/row['file'])==row['sha256']
# Retain a hash inventory of older generated screenshot evidence being rotated.
history=P/'.cache/ember-v48-history/rotation66';history.mkdir(parents=True,exist_ok=True)
oldshots=R/'reports/v0.57-visuals'
if oldshots.exists():
 inventory=[dict(file=str(p.relative_to(R)),sha256=sha(p))for p in sorted(oldshots.rglob('*'))if p.is_file()]
 (A/'historical-screenshot-rotation.json').write_text(json.dumps(dict(reason='Older generated57 screenshots, not inputs/evidence for66; rotated to excluded cache to retain latest deliverables inside snapshot budget.',files=inventory),indent=2)+'\n')
 q=history/oldshots.name
 if not q.exists():shutil.move(oldshots,q)
 else:
  assert all((q/Path(row['file']).relative_to('reports/v0.57-visuals')).exists()and sha(q/Path(row['file']).relative_to('reports/v0.57-visuals'))==row['sha256']for row in inventory);shutil.rmtree(oldshots)
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files += [p for p in(R/tree).rglob('*')if p.is_file()and '__pycache__'not in p.parts]
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files += [p for p in A.rglob('*')if p.is_file()and p.name not in ['delivery.json','packaging.log']]
files += [p for p in(R/'reports/v0.66-cover').rglob('*')if p.is_file()]
for n in ['compiled-inputs.json','generation-audit.json','natural-exploration.json','seam-roundtrips.json','apk-integrity.json','delivery.json','routes.log']:files.append(R/'artifacts/v65'/n)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
bundle=P/'EMBERFIELD-0.66.0-code-and-apk.zip'
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 z.write(apk,apk.name)
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD 0.66.0 / code67 / gen13\n\n'+apk.name+' — Android8+ / ARM64 / Vulkan1.1 development/debug APK.\nsource/ — соответствующие исходники66, ресурсы, скрипты, проверки и документация.\nsource/START_HERE.html — автономный обзор.\nsource/docs/NOITA-COVER-0.66.md — принятый объём и отклонённые эксперименты.\n\nСтрогий supercover и экспериментальная задержка BFS не выпущены. Прежние4/7успешных натуральных попыток восстановлены без изменения пилота, карты, запаса/урона или лимита.\nКлюч подписи, SDK/NDK и Cargo/Gradle-кеши не включены; для сборки нужна отдельная среда. Физический телефон/эмулятор, установка/обновление, multitouch/lifecycle/PSS/нагрев/FPS не проверены.\n')
 z.writestr('SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or '/build/'in n for n in names)
 assert json.loads(z.read('source/artifacts/v66/release-audit.json'))['release_ready']
# Only after the new bundle is verified, rotate the superseded65 downloads.
old=json.loads((R/'artifacts/v65/apk-integrity.json').read_text())
for p,h in [(P/old['file'],old['apk_sha256'])]:
 if p.exists():
  assert sha(p)==h;q=history/p.name
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
oldbundle=P/'EMBERFIELD-0.65.0-code-and-apk.zip'
if oldbundle.exists():
 oi=json.loads((P/'EMBERFIELD-0.65.0-combined-package.json').read_text());assert sha(oldbundle)==oi['sha256'];q=history/oldbundle.name
 if q.exists():assert sha(q)==oi['sha256'];oldbundle.unlink()
 else:shutil.move(oldbundle,q)
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
ex={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'};size=count=0
for root,dirs,ns in os.walk(P):
 dirs[:]=[d for d in dirs if d not in ex]
 for n in ns:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot limit')
report=dict(version='0.66.0',version_code=67,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,tests=r['tests'],reviewed_frames=19,natural_roundtrips=r['natural_roundtrips'],natural_attempts=7,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.66.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in [apk,bundle]));print('DELIVERY66_PASS',json.dumps(report))
