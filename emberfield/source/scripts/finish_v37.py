#!/usr/bin/env python3
"""Package only independently validated APK and credential-free source."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,os,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v37';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());apk=P/i['file'];assert sha(apk)==i['apk_sha256']
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['all_final_frames_reviewed']
# Gradle input was independently checked above; do not persist a redundant52MB native file.
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():
 assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
for row in review['frames']:assert sha(R/row['file'])==row['sha256']
# Keep historical fallback outside the final snapshot only AFTER new APK passes.
backup=Path('/var/tmp/ember-v37-baseline');backup.mkdir(exist_ok=True)
for n in ['EMBERFIELD-0.36.0.apk','EMBERFIELD-0.36.0-APK.zip','EMBERFIELD-0.36.0-source.zip']:
 p=P/n
 if p.exists():shutil.move(str(p),str(backup/n))
zp=P/'EMBERFIELD-0.37.0-APK.zip'
with ZipFile(zp,'w',ZIP_DEFLATED,compresslevel=9) as z:z.write(apk,apk.name);z.writestr('SHA256.txt',sha(apk)+'  '+apk.name+'\n');z.writestr('INSTALL_RU.txt','Android8+/ARM64/Vulkan1.1. Версия0.37.0/code38. Только вид сбоку. Два джойстика: левый движение/полёт, правый прицел/автоогонь.384×216. Меню справа. Новый мир при новом спуске.120FPS пока НЕ подтверждены.\nНе удаляйте прежнюю установку ради обновления, если нужен профиль.\nТелефон/эмулятор здесь не использовались; APK собран и статически проверен.\n')
with ZipFile(zp) as z:assert z.testzip() is None and hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
source=P/'EMBERFIELD-0.37.0-source.zip'
files=[]
for tree in ['crates','assets','docs','scripts']:
 files.extend(p for p in (R/tree).rglob('*') if p.is_file() and '__pycache__' not in p.parts)
for tree in ['android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files.extend(p for p in (R/tree).rglob('*') if p.is_file())
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:
 p=R/n
 if p.exists():files.append(p)
# Include compact reproducible current release evidence, not old report binaries.
files.append(R/'artifacts/v36/apk-integrity.json')
files.extend(p for p in A.rglob('*') if p.is_file() and p.suffix in ['.json','.log'] and p.name not in ['delivery.json','final-audit.json','packaging.log','final-audit.log'])
files.extend(p for p in (R/'reports/v0.37-feedback').rglob('*') if p.is_file())
files=sorted(set(files));assert not any(p.suffix in ['.so','.p12','.jks','.keystore'] or p.name=='local.properties' or 'jniLibs' in p.parts for p in files)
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
report=dict(version='0.37.0',version_code=38,apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),zip_file=zp.name,zip_sha256=sha(zp),source_zip=source.name,source_zip_sha256=sha(source),tests=i['tests'],compiled_pins=i['compiled_input_pins_verified'],reviewed_frames=len(review['frames']),persisted_mib=round(size/1048576,2),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False,limits=i['limits'])
(A/'delivery.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS packaging',json.dumps(report,ensure_ascii=False,indent=2))

# External checksum manifest covers all3 deliverables; ZIP's internal checksum is APK-only.
(P/'EMBERFIELD-0.37.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n' for p in [apk,zp,source]))
