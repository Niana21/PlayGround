#!/usr/bin/env python3
"""Credential-free source, verified checksums and bounded snapshot footprint."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED,ZIP_STORED
import hashlib,json,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());apk=P/i['file'];assert sha(apk)==i['apk_sha256']
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['all_final_frames_reviewed']
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
for row in review['frames']:assert sha(R/row['file'])==row['sha256']
ni=R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so'
if ni.exists():assert sha(ni)==i['compiled_native_sha256'];ni.unlink()
fallback=P/'Emberfield-0.57-APK.zip'
with ZipFile(fallback,'w',ZIP_DEFLATED,compresslevel=6)as z:z.write(apk,apk.name)
with ZipFile(fallback)as z:
 assert z.testzip()is None and z.namelist()==[apk.name]
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
source=P/'EMBERFIELD-0.57.0-source.zip';files=[]
for tree in ['crates','assets','licenses','docs','scripts','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files.extend(p for p in (R/tree).rglob('*')if p.is_file()and '__pycache__'not in p.parts)
for n in ['Cargo.toml','Cargo.lock','README_RU.md','LICENSE','START_HERE.html','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:
 p=R/n
 if p.exists():files.append(p)
files.extend(p for p in A.rglob('*')if p.is_file()and p.suffix in ['.json','.log']and p.name not in ['delivery.json','packaging.log','final-audit.json','final-audit.log'])
files.extend(R/'artifacts/v54'/n for n in ['apk-integrity.json','generation-audit.json','compiled-inputs.json'])
files.extend(R/'reports/v0.54-surface'/n for n in ['living-start.png','fungal-lake.png','ancient-crown.png'])
files.extend(p for p in (R/'reports/v0.57-visuals').rglob('*')if p.is_file())
files.extend(p for p in (R/'artifacts/v56').glob('*.json'))
files.extend(p for p in (R/'reports/v0.56-biomes').rglob('*')if p.is_file())
files=sorted(set(files));assert not any(p.suffix in ['.so','.p12','.pfx','.jks','.keystore','.key','.pem']or p.name=='local.properties'or 'jniLibs'in p.parts for p in files)
with ZipFile(source,'w',ZIP_DEFLATED,compresslevel=9)as z:
 for p in files:z.write(p,str(p.relative_to(R)))
 z.writestr('SOURCE_SHA256SUMS',''.join(sha(p)+'  '+str(p.relative_to(R))+'\n'for p in files))
with ZipFile(source)as z:
 assert z.testzip()is None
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
report=dict(version='0.57.0',version_code=58,apk_file=apk.name,apk_bytes=apk.stat().st_size,apk_sha256=sha(apk),apk_zip=fallback.name,apk_zip_sha256=sha(fallback),source_zip=source.name,source_zip_sha256=sha(source),tests=i['tests'],compiled_pins=i['compiled_input_pins_verified'],reviewed_frames=len(review['frames']),reviewed_animation_captures=36,animation_files=3,persisted_mib=round(size/1048576,2),persisted_files=count,physical_android_tested=False,minimum_120fps_verified=False,limits=i['limits'])
(A/'delivery.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(P/'EMBERFIELD-0.57.0-SHA256.txt').write_text(''.join(sha(p)+'  '+p.name+'\n'for p in [apk,fallback,source]))
print('PASS packaging',json.dumps(report,ensure_ascii=False,indent=2))
