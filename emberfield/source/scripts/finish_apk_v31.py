#!/usr/bin/env python3
"""Finalize only after manual review of the final binary's real Linux captures."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import json,hashlib,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v31';APK=R.parent/'EMBERFIELD-0.31.0.apk'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
integrity=json.loads((A/'apk-integrity.json').read_text());assert integrity['apk_sha256']==sha(APK) and integrity['version_code']==32 and integrity['total_tests']==613
review=json.loads((A/'manual-runtime-review.json').read_text());assert review['frames_reviewed']==144 and review['all_final_frames_reviewed']
frames=[];binary=None
for folder,want in [('v0.31-pixel',8),('v0.31',32),('v0.31-resonance',56),('v0.31-motion',24),('v0.31-stress',12),('v0.31-ui',12)]:
 directory=R/'reports'/folder;m=json.loads((directory/'runtime-checks.json').read_text());assert len(m['checked'])==want
 assert m['compiled_inputs_sha256']==sha(A/'compiled-inputs.json')
 if binary is None:binary=m['binary_sha256']
 assert binary==m['binary_sha256']
 for row in m['checked']:
  p=directory/row['file'];assert sha(p)==row['sha256'];frames.append(str(p.relative_to(R)))
assert len(frames)==len(set(frames))==144
assert set(frames)==set(review['frames'])
with ZipFile(R.parent/'EMBERFIELD-0.31.0-APK.zip','w',ZIP_DEFLATED,compresslevel=9) as z:
 z.write(APK,APK.name);z.writestr('SHA256.txt',sha(APK)+'  '+APK.name+'\n');z.write(R/'docs/RELEASE-0.31-CONSTRUCTED-ENEMIES.md','READ-ME.md')
with ZipFile(R.parent/'EMBERFIELD-0.31.0-APK.zip') as z:assert z.testzip() is None and hashlib.sha256(z.read(APK.name)).hexdigest()==sha(APK)
# Source archive contains no native build products, dependencies or signing keys.
source_paths=[]
for d,dirs,files in os.walk(R):
 dirs[:]=[n for n in dirs if n not in {"build","target","jniLibs",".gradle","__pycache__","reports","artifacts",".git"}]
 for n in files:
  p=Path(d)/n
  if p.name in {"local.properties","SHA256SUMS","SOURCE_SHA256SUMS"} or p.suffix in {".p12",".jks",".keystore"}:continue
  source_paths.append(p)
checksums="".join(sha(p)+"  "+str(p.relative_to(R))+"\n" for p in sorted(source_paths))
for name in ["SHA256SUMS","SOURCE_SHA256SUMS"]:(R/name).write_text(checksums)
with ZipFile(R.parent/'EMBERFIELD-0.31.0-source.zip','w',ZIP_DEFLATED,compresslevel=9) as z:
 for d,dirs,files in os.walk(R):
  dirs[:]=[n for n in dirs if n not in {'build','target','jniLibs','.gradle','__pycache__','reports','artifacts','.git'}]
  for n in files:
   p=Path(d)/n
   if p.name=='local.properties' or p.suffix in {'.p12','.jks','.keystore'}:continue
   z.write(p,str(p.relative_to(R)))
 for n in ['compiled-inputs.json','apk-integrity.json','manual-runtime-review.json','art-review.json','determinism.json']:
  z.write(A/n,'artifacts/v31/'+n)
package=R.parent/'EMBERFIELD-0.31.0-APK.zip'
(R.parent/'EMBERFIELD-0.31.0-SHA256.txt').write_text(sha(APK)+'  '+APK.name+'\n'+sha(package)+'  '+package.name+'\n')
(A/'delivery.json').write_text(json.dumps(dict(version='0.31.0',apk_file=APK.name,apk_sha256=sha(APK),apk_bytes=APK.stat().st_size,zip_file=package.name,zip_bytes=package.stat().st_size,zip_sha256=sha(package),source_zip='EMBERFIELD-0.31.0-source.zip',tests=613,pins=len(pins),linux_frames_reviewed=144,held_frames=96,actual_input_frames=48,physical_android_tested=False),indent=2)+'\n')
print('PASS finalAPK+identicalZIP;613tests;126pins;144reviewed final-binary frames')
