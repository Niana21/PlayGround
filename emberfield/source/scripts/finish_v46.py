#!/usr/bin/env python3
"""Deliver APK + credential-free source. No redundant APK-ZIP (snapshot budget)."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,os,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v46';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());apk=P/i['file'];assert sha(apk)==i['apk_sha256']
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['all_final_frames_reviewed']
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
for row in review['frames']:assert sha(R/row['file'])==row['sha256']
backup=P/'.cache/ember-v46-history';backup.mkdir(parents=True,exist_ok=True)
for n in ['EMBERFIELD-0.44.0.apk','EMBERFIELD-0.45.0-source.zip']:
 p=P/n
 if p.exists():os.rename(p,backup/n)
previous=P/'EMBERFIELD-0.45.0.apk';assert sha(previous)==json.loads((R/'artifacts/v45/apk-integrity.json').read_text())['apk_sha256']
old=R/'reports/v0.44-wands'
if old.exists():shutil.move(str(old),str(backup/'v0.44-wands'))
# Retain compact historical metadata; large obsolete logs are not current proof.
for version in ['v43','v44']:
 folder=R/'artifacts'/version;dest=backup/('artifacts-'+version);dest.mkdir(exist_ok=True)
 for p in folder.glob('*'):
  if p.is_file()and p.name not in ['apk-integrity.json','final-audit.json','delivery.json']:shutil.move(str(p),str(dest/p.name))
source=P/'EMBERFIELD-0.46.0-source.zip';files=[]
for tree in ['crates','assets','docs','scripts']:
 files.extend(p for p in (R/tree).rglob('*') if p.is_file() and '__pycache__' not in p.parts)
for tree in ['android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files.extend(p for p in (R/tree).rglob('*') if p.is_file())
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:
 p=R/n
 if p.exists():files.append(p)
files.extend([R/'artifacts/v45/apk-integrity.json'])
files.extend(p for p in A.rglob('*') if p.is_file() and p.suffix in ['.json','.log','.zip'] and not any(t in p.name for t in ['draft','diagnostic','early-audit']) and p.name not in ['delivery.json','packaging.log','final-audit.log','prepackage.log'])
files.extend(p for p in (R/'reports/v0.46-depths').rglob('*') if p.is_file())
files=sorted(set(files));assert not any(p.suffix in ['.so','.p12','.pfx','.jks','.keystore','.key','.pem'] or p.name=='local.properties' or 'jniLibs' in p.parts for p in files)
sums=''.join(sha(p)+'  '+str(p.relative_to(R))+'\n' for p in files)
with ZipFile(source,'w',ZIP_DEFLATED,compresslevel=9) as z:
 for p in files:z.write(p,str(p.relative_to(R)))
 z.writestr('SOURCE_SHA256SUMS',sums)
with ZipFile(source) as z:
 assert z.testzip() is None
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(P):
 dirs[:]=[d for d in dirs if d not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576,(size/1048576,'snapshot budget')
report=dict(version='0.46.0',version_code=47,apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),source_zip=source.name,source_zip_sha256=sha(source),tests=i['tests'],compiled_pins=i['compiled_input_pins_verified'],reviewed_frames=len(review['frames']),persisted_mib=round(size/1048576,2),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False,limits=i['limits'],apk_zip_omitted='Redundant archive not produced; APK and source supplied directly')
(A/'delivery.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(P/'EMBERFIELD-0.46.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n' for p in [apk,source]))
print('PASS packaging',json.dumps(report,ensure_ascii=False,indent=2))
