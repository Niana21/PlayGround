#!/usr/bin/env python3
"""Validate the actual APK requested by the user; no AAB/device claims."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,io,json,os,re,subprocess,tempfile
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v31';APK=R.parent/'EMBERFIELD-0.31.0.apk'
SDK=Path(os.environ['ANDROID_HOME']);BT=SDK/'build-tools/36.0.0'
NDK=Path(os.environ.get('ANDROID_NDK_HOME',str(SDK/'ndk/28.2.13676358')))
READELF=NDK/'toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf'
CERT='6afc39f2780cf7ef46cd89fd229d6c23b4a2df8a5044503ba54c409f0edc8c1b'
def sha(b):return hashlib.sha256(b).hexdigest()
def run(args,name):
 p=subprocess.run(list(map(str,args)),capture_output=True,text=True)
 (A/name).write_text(p.stdout+p.stderr)
 assert p.returncode==0,(name,p.returncode,p.stderr)
 return p.stdout+p.stderr
sign=run([BT/'apksigner','verify','--verbose','--print-certs',APK],'apk-signature.log')
cert=re.search(r'certificate SHA-256 digest: (\w+)',sign).group(1);assert cert==CERT,'Wrong update certificate'
run([BT/'zipalign','-c','-P','16','-v','4',APK],'apk-zipalign.log')
badging=run([BT/'aapt','dump','badging',APK],'apk-badging.log')
for s in ["name='org.emberfield.prototype.remains'","versionName='0.31.0'","versionCode='32'","sdkVersion:'26'","targetSdkVersion:'36'","application-label:'Emberfield Realms 0.31'"]:
 assert s in badging,s
manifest=run([BT/'aapt','dump','xmltree',APK,'AndroidManifest.xml'],'apk-manifest.log')
assert re.search(r'android:screenOrientation[^\n]*\(type 0x10\)0x6',manifest)
assert re.search(r'android:resizeableActivity[^\n]*0xffffffff',manifest)
assert 'android.hardware.vulkan.version' in manifest
assert 'GameActivity' in manifest
with ZipFile(APK) as z:
 assert z.testzip() is None
 names=z.namelist();assert len(names)==len(set(names))
 payload_bytes=sum(i.compress_size for i in z.infolist())
 overhead_bytes=APK.stat().st_size-payload_bytes
 assert 0<overhead_bytes<256*1024,('Incremental ZIP retained obsolete entries or excessive padding',overhead_bytes)
 assert {n.split('/')[1] for n in names if n.startswith('lib/')}=={'arm64-v8a'}
 assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.pem','.key')) for n in names)
 dex=[n for n in names if re.fullmatch(r'classes\d*\.dex',n)]
 assert any(b'Lorg/emberfield/prototype/remains/GameActivity;' in z.read(n) for n in dex)
 icon=Image.open(io.BytesIO(z.read('res/drawable/icon.png'))).convert('RGBA')
 original=Image.open(R/'android/app/src/main/res/drawable/icon.png').convert('RGBA')
 assert icon.size==original.size and icon.tobytes()==original.tobytes()
 native=z.read('lib/arm64-v8a/libemberfield.so')
compiled=Path(os.environ['CARGO_TARGET_DIR'])/'aarch64-linux-android/android/libemberfield.so'
assert compiled.read_bytes()==(R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so').read_bytes(),'Gradle input differs from native compile'
# AGP applies llvm-strip --strip-unneeded even after Cargo strip=symbols.
# Independently reproduce that transformation; do not trust Gradle output alone.
with tempfile.TemporaryDirectory(prefix='ember-strip-proof-',dir='/var/tmp') as td:
 stripped=Path(td)/'libemberfield.so';stripped.write_bytes(compiled.read_bytes())
 run([NDK/'toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip','--strip-unneeded',stripped],'elf-strip-reproduction.log')
 assert native==stripped.read_bytes(),'APK is not independently reproduced native compile + strip'
assert native==(R/'android/app/build/intermediates/stripped_native_libs/debug/stripDebugDebugSymbols/out/lib/arm64-v8a/libemberfield.so').read_bytes()
assert sha(native)!='d4da635e9d50f89738a9adf86df4581b7abf7f16cd8985935ebbbd9e4134c995','Old0.25native reused'
assert sha(native)!='a56fa9a5f6db9f43bfa042deaf1ba2f550e611d0c69cd393c5293f0500557293','Old0.24native reused'
assert sha(native)!='735060f50330c647b483fb1d6a95a33c167d34906a6e3acb1f9ce6ad360395a8','Old0.23native reused'
assert sha(native)!='095e395c528052f2cee07006c61f476206381b100781ccad5a956fba22dc19a1','Old0.22native accidentally reused'
assert b'EMBERFIELD_SMOKE_' not in native,'Debug test fixture shipped in native library'
assets=[R/'assets/fonts/EmberfieldPixel.ttf',R/'assets/sprites/atlas.png',R/'assets/sprites/actions.png',R/'assets/sprites/actions.json',R/'assets/sprites/atlas.json',R/'assets/maps/environment.json',R/'assets/maps/environment.png',R/'assets/i18n/ru.json',R/'assets/i18n/en.json']
assets += [R/f'assets/maps/terrain_{i}.png' for i in range(8)]
assets += [R/'assets/sprites/ui-frame.png']
for p in assets:assert p.read_bytes() in native,('Old or missing embedded asset',str(p))
with tempfile.TemporaryDirectory(prefix='ember-apk-check-',dir='/var/tmp') as td:
 so=Path(td)/'libemberfield.so';so.write_bytes(native)
 headers=run([READELF,'-lW',so],'elf-program-headers.log')
 align=[l.split()[-1] for l in headers.splitlines() if l.strip().startswith('LOAD ')]
 assert align and all(int(v,16)>=16384 for v in align),align
 run([READELF,'-dW',so],'elf-needed.log')
 symbols=run([READELF,'--dyn-syms',so],'elf-symbols.log')
 for s in ['ANativeActivity_onCreate','android_main','Java_org_emberfield_prototype_remains_GameActivity_nativeSetInsets']:assert s in symbols,s
# Independent baseline/source and final packed-art evidence.
old=json.loads((R/'artifacts/v26/apk-integrity.json').read_text())
assert sha(native)!=old['native_sha256'],'Old0.26native reused'
art=json.loads((A/'art-review.json').read_text())
assert art['all_final_pixels_are_2_by_2'] and art['all_centres_and_bounds_aligned']
assert art['stance_shadows_follow_authored_feet'] and art['hover_shadows_have_no_contact_core']
assert art['rgba_growth_bytes']==0 and art['new_texture_pages']==0
assert art['atlas_regions']==711 and art['action_regions']==133
previous=json.loads((R/'artifacts/v27/apk-integrity.json').read_text())
assert sha(native)!=previous['native_sha256'],'Old0.27native reused'
previous28=json.loads((R/'artifacts/v28/apk-integrity.json').read_text())
assert sha(native)!=previous28['native_sha256'],'Old0.28native reused'
previous29=json.loads((R/'artifacts/v29/apk-integrity.json').read_text())
assert sha(native)!=previous29['native_sha256'],'Old0.29native reused'
previous30=json.loads((R/'artifacts/v30/apk-integrity.json').read_text())
assert sha(native)!=previous30['native_sha256'],'Old0.30native reused'
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha((R/n).read_bytes())==h,n
assert len(pins)==126
counts={}
for k,want in [('sim',495),('game',118)]:
 t=(A/f'tests-{k}.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(k,n);counts[k]=n
 t=(A/f'clippy-{k}.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t
assert not (A/'fmt.log').read_text();assert (A/'assets.log').read_text().startswith('PASS:')
report=dict(version='0.31.0',version_code=32,file=APK.name,apk_bytes=APK.stat().st_size,apk_sha256=sha(APK.read_bytes()),native_sha256=sha(native),signature_valid=True,certificate_sha256=cert,same_update_certificate_as_0_27=True,application_id='org.emberfield.prototype.remains',min_sdk=26,target_sdk=36,abi='arm64-v8a',apk_crc_ok=True,zipalign_16k=True,zip_payload_bytes=payload_bytes,zip_overhead_bytes=overhead_bytes,elf_load_alignments=align,packaged_native_matches_reproduced_compile_and_strip=True,compiled_native_sha256=sha(compiled.read_bytes()),input_native_equals_gradle_input=True,all_smoke_hooks_absent=True,current_assets_embedded=True,new_static_atlas_pages=0,rgba_page_growth_bytes=0,runtime_cache_soft_budget_bytes=12582912,compiled_input_pins_verified=len(pins),tests=counts,total_tests=sum(counts.values()),debug_apk=True,physical_android_tested=False,limits=['Built and statically validated, not installed on a phone or emulator','No physical update, touch/lifecycle/FPS/PSS/thermal validation','Requires Android8+/ARM64/Vulkan1.1','Stepped authored cast/contact shadows, not realtime physical light/shadow rendering'])
(A/'apk-integrity.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.31.0-SHA256.txt').write_text(report['apk_sha256']+'  '+APK.name+'\n')
print('PASS APK0.31.0/code32:signing/CRC/16K/native/assets/no-smoke-hooks/126source-pins/613tests')
print('APK',report['apk_bytes'],'bytes SHA256',report['apk_sha256'])
