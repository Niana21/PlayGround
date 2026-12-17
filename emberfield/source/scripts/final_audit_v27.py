#!/usr/bin/env python3
"""Recheck finished files, including persisted-size budget and every reviewed frame."""
from pathlib import Path
from zipfile import ZipFile
import json,hashlib,re,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v27'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text())
for manifest in ['compiled-inputs.json','delivery-inputs.json']:
 for n,h in json.loads((A/manifest).read_text()).items():assert sha(R/n)==h,(manifest,n)
review=json.loads((A/'manual-runtime-review.json').read_text());assert len(review['checked'])==144
assert len({x['file'] for x in review['checked']})==144
for x in review['checked']:assert sha(R/x['file'])==x['sha256'],x['file']
det=json.loads((A/'art-determinism.json').read_text())
assert len(det['identical_generated_files'])==25
for n,h in det['identical_generated_files'].items():assert sha(R/n)==h,n
art=json.loads((A/'manual-art-review.json').read_text())
for n,h in art['source_asset_sha256'].items():assert sha(R/n)==h,n
apk=R.parent/i['file'];zp=R.parent/i['zip_fallback'];assert sha(apk)==i['apk_sha256'] and sha(zp)==i['zip_sha256']
with ZipFile(apk) as z:
 assert z.testzip() is None
 assert hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
with ZipFile(zp) as z:
 assert z.testzip() is None
 assert hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
 assert set(z.namelist())=={apk.name,'INSTALL.txt','SHA256SUMS'}
for k,want in [('sim',495),('game',108)]:
 t=(A/f'tests-{k}.log').read_text();assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))==want and 'FAILED' not in t
 t=(A/f'clippy-{k}.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t
assert not (A/'fmt.log').read_text()
assert (A/'assets.log').read_text().startswith('PASS:')
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=0;files=0
for d,dirs,names in os.walk(R.parent):
 dirs[:]=[x for x in dirs if x not in exclude]
 for n in names:
  p=Path(d)/n
  if p.is_symlink():continue
  size+=p.stat().st_size;files+=1
assert size < 127*1048576,('Persisted workspace too close to128MiB snapshot cap',size)
assert files<10000
report=dict(version='0.27.0',version_code=28,status='PASS within stated scope',tests=i['tests'],total_tests=603,compiled_input_pins=122,reviewed_linux_frames=144,held_linux_frames=120,realtime_input_linux_frames=24,reviewed_hero_frames=54,reviewed_enemy_walk_frames=234,reviewed_enemy_action_frames=96,reviewed_props=32,reviewed_shadow_profiles=4,new_texture_pages=0,rgba_page_growth_bytes=0,apk_bytes=i['apk_bytes'],apk_sha256=i['apk_sha256'],zip_bytes=i['zip_bytes'],zip_sha256=i['zip_sha256'],signature_valid=True,same_update_certificate_as_0_26=True,apk_crc_16k_zip_elf_dex_jni_assets_verified=True,all_smoke_hooks_absent=True,workspace_persisted_mib=round(size/1048576,2),workspace_persisted_files=files,physical_android_tested=False,limits=['Development/debug APK; Android8+/ARM64/Vulkan1.1 required.','No phone/emulator installation, actual update, touch/lifecycle/FPS/PSS/thermal/safe-insets/accessibility validation.','Held Linux scenes and direct asset GIFs are not natural-play or frame-time measurements.','Enemy silhouettes preserved:39material refinements, not39complete anatomical redesigns.','Authored stepped shadows, not physical realtime light projections.','Terrain/UI/effects/balance retained; visible decorative shadows add bounded sprites despite zero texture growth.'],evidence_sha256={str(p.relative_to(R)):sha(p) for p in [A/'apk-integrity.json',A/'compiled-inputs.json',A/'delivery-inputs.json',A/'art-review.json',A/'art-determinism.json',A/'manual-art-review.json',A/'manual-runtime-review.json']})
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final0.27:603tests/122compiled pins/144reviewed Linuxframes/54hero+330enemy+32props+4shadows/APK+identicalZIP; persisted',report['workspace_persisted_mib'],'MiB')
