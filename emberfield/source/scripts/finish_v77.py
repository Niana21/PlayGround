#!/usr/bin/env python3
"""Source-only bundle: do not duplicate51MB APK inside a second archive."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,os,shutil
R=Path(__file__).resolve().parents[1];P=R.parent;A=R/'artifacts/v77'
load=lambda p:json.loads(p.read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
r=load(A/'release-audit.json');i=load(A/'apk-integrity.json');pins=load(A/'compiled-inputs.json');apk=P/i['file'];bundle=P/'emberfield77-source.zip'
assert r['release_ready']and r['tests']==1416 and r['substantive_changes']==30
assert sha(apk)==i['apk_sha256']
for n,h in pins.items():assert sha(R/n)==h,n
files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle','artifacts','reports/v0.77-release','reports/v0.77-landscape']:
 files.extend(p for p in(R/tree).rglob('*')if p.is_file()and'__pycache__'not in p.parts and p.name!='packaging.log'and p!=(A/'delivery.json'))
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:files.append(R/n)
files=sorted(set(files));forbidden={'.so','.p12','.pfx','.jks','.keystore','.key','.pem'}
assert all(p.suffix not in forbidden and p.name!='local.properties'and'jniLibs'not in p.parts for p in files)
assert set(pins)<={str(p.relative_to(R))for p in files}
with ZipFile(bundle,'w',ZIP_DEFLATED,compresslevel=6)as z:
 for p in files:z.write(p,'source/'+str(p.relative_to(R)))
 z.writestr('source/SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
 z.writestr('README_RU.txt','EMBERFIELD0.77.0/code78/gen14 — графика и визуальные контракты\n\nЭто ИСХОДНИКИ и проверки; APK скачивается отдельно как '+apk.name+'.\n30 содержательных правок,1416 тестов,330 SHA-входов сборки,41 настоящий кадр Linux.\nsource/START_HERE.html — автономный обзор; source/docs/RELEASE-0.77-RU.md — подробности.\nВизуальный atlas подготовлен прямым вызовом настоящих render-функций, не игровой скриншот.\nНет доказательства physicalAndroid/FPS/exactNoita/downloadreceipt.\nНет ключа подписи, SDK/NDK, промежуточных.so или заимствованных referenceassets.\nАрхивные скрипты/ссылки на старые отчёты могут требовать исторические архивы.\n')
 z.writestr('APK_SHA256SUMS.txt',sha(apk)+'  '+apk.name+'\n')
with ZipFile(bundle)as z:
 assert z.testzip()is None;names=z.namelist();assert len(names)==len(set(names))
 for line in z.read('source/SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 for n,h in pins.items():assert hashlib.sha256(z.read('source/'+n)).hexdigest()==h,n
 assert not any(n.endswith(tuple(forbidden))or'local.properties'in n or'/build/'in n for n in names)
 assert r==json.loads(z.read('source/artifacts/v77/release-audit.json'))
# Retire only assistant-generated previous delivery duplicates after full verification.
old=load(R/'artifacts/v76/delivery.json');H=P/'.cache/emberfield77/verified-history';H.mkdir(parents=True,exist_ok=True)
for n,h in [(old['apk_file'],old['apk_sha256']),(old['bundle_file'],old['bundle_sha256'])]:
 p=P/n
 if p.exists():
  assert sha(p)==h;q=H/n
  if q.exists():assert sha(q)==h;p.unlink()
  else:shutil.move(p,q)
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
report=dict(version='0.77.0',version_code=78,status='PASS',apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),bundle_file=bundle.name,bundle_bytes=bundle.stat().st_size,bundle_sha256=sha(bundle),bundle_contains_apk=False,source_entries=len(files),source_pins=len(pins),source_entries_match_compiled_inputs=True,zip_crc_ok=True,source_manifest_verified=True,substantive_changes=30,tests=1416,actual_linux_frames=41,worlds=66,main_routes_escaped=8,persisted_mib=round(size/1048576,3),persisted_files=count,physical_android_tested=False,phone_fps_verified=False,exact_noita_parity=False,download_problem_resolved=False)
(A/'delivery.json').write_text(json.dumps(report,indent=2)+'\n');(P/'EMBERFIELD-0.77.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in[apk,bundle]));print('DELIVERY77_PASS',json.dumps(report))
