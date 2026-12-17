#!/usr/bin/env python3
"""Independent checks of this actual APK; no phone/performance claims."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,os,re,subprocess,tempfile
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v77';APK=R.parent/'EMBERFIELD-0.77.0.apk'
SDK=Path(os.environ['ANDROID_HOME']);BT=SDK/'build-tools/36.0.0';NDK=Path(os.environ['ANDROID_NDK_HOME']);TC=NDK/'toolchains/llvm/prebuilt/linux-x86_64/bin'
def sha(b):return hashlib.sha256(b).hexdigest()
def run(args,name):
 p=subprocess.run(list(map(str,args)),capture_output=True,text=True);(A/name).write_text(p.stdout+p.stderr);assert p.returncode==0,(name,p.stderr);return p.stdout+p.stderr
sign=run([BT/'apksigner','verify','--verbose','--print-certs',APK],'apk-signature.log')
cert=re.search(r'certificate SHA-256 digest: (\w+)',sign).group(1)
assert cert=='86597ebeaaa8816fc791ae3f83669a850adae988e0caa3f95a80b388950eefd6'
run([BT/'zipalign','-c','-P','16','-v','4',APK],'apk-zipalign.log')
badging=run([BT/'aapt','dump','badging',APK],'apk-badging.log')
for s in ["name='org.emberfield.prototype.remains'","versionName='0.77.0'","versionCode='78'","sdkVersion:'26'","targetSdkVersion:'36'","application-label:'Emberfield Expedition 0.77'","LauncherActivity"]:assert s in badging,s
manifest=run([BT/'aapt','dump','xmltree',APK,'AndroidManifest.xml'],'apk-manifest.log')
for s in ['GameActivity','LauncherActivity',':engine','android.hardware.vulkan.version']:assert s in manifest,s
with ZipFile(APK) as z:
 assert z.testzip() is None
 names=z.namelist();assert len(names)==len(set(names));assert {n.split('/')[1] for n in names if n.startswith('lib/')}=={'arm64-v8a'}
 assert not any(n.endswith(('.p12','.pfx','.jks','.keystore','.key','.pem')) for n in names)
 payload=sum(i.compress_size for i in z.infolist());overhead=APK.stat().st_size-payload;assert 0<overhead<256*1024
 dex=b''.join(z.read(n) for n in names if re.fullmatch(r'classes\d*\.dex',n))
 for s in [b'LauncherActivity;',b'GameActivity;',b'RefreshPolicy;',b'setFrameRate']:assert s in dex,s
 native=z.read('lib/arm64-v8a/libemberfield.so')
compiled=Path(os.environ['CARGO_TARGET_DIR'])/'aarch64-linux-android/android/libemberfield.so'
assert compiled.read_bytes()==(R/'android/app/src/main/jniLibs/arm64-v8a/libemberfield.so').read_bytes()
with tempfile.TemporaryDirectory(prefix='ember-v33-elf-',dir='/var/tmp') as td:
 so=Path(td)/'libemberfield.so';so.write_bytes(compiled.read_bytes())
 run([TC/'llvm-strip','--strip-unneeded',so],'elf-strip.log');assert so.read_bytes()==native
 headers=run([TC/'llvm-readelf','-lW',so],'elf-program-headers.log')
 align=[l.split()[-1] for l in headers.splitlines() if l.strip().startswith('LOAD ')];assert align and all(int(v,16)>=16384 for v in align)
 symbols=run([TC/'llvm-readelf','--dyn-syms',so],'elf-symbols.log')
 run([TC/'llvm-readelf','-dW',so],'elf-needed.log')
 for s in ['ANativeActivity_onCreate','android_main','Java_org_emberfield_prototype_remains_GameActivity_nativeSetInsets','Java_org_emberfield_prototype_remains_GameActivity_nativeSetRefresh']:assert s in symbols,s
assert b'nativeSetMode' not in dex and b'--classic' not in native
assert 'Java_org_emberfield_prototype_remains_GameActivity_nativeSetMode' not in symbols
for s in [b'EMBERFIELD_OBJECT77_FRAMES',b'object77_cpu_benchmark',b'contract77_tests',b'EMBERFIELD_LIGHT71_CPU',b'EMBERFIELD_LIGHT71_FRAMES',b'paired_light71_cpu',b'light71_raster_sequence',b'light71_reference70',b'EMBERFIELD_MATERIAL70_CPU',b'EMBERFIELD_MATERIAL70_FRAMES',b'paired_material70_cpu',b'material70_raster_sequence',b'shadow70_reference_view69',b'EMBERFIELD_SHADOW69_CPU',b'EMBERFIELD_QUALITY69_FRAMES',b'paired_shadow69_cpu',b'shadow69_quality_sequence',b'shadow69_reference',b'EMBERFIELD_SHADOW68_CPU',b'EMBERFIELD_EDGE68_FRAMES',b'paired_shadow68_cpu',b'soft_edge68_raster_sequence',b'shadow68_reference',b'EMBERFIELD_RASTER67_CPU',b'EMBERFIELD_VIEW67_FRAMES',b'EMBERFIELD_LIGHT67_FRAMES',b'EMBERFIELD_VIEW67_CPU',b'paired_raster67_release_cpu',b'lighting67_raster_sequence',b'EMBERFIELD_COVER_LAB66', b'COVER66_PREPARED',b'COVER66_AUDIT',b'VIEW66_CPU_PASS',b'cavern_view_reference65',b'EMBERFIELD_ACCESS_LAB65',b'EMBERFIELD_ACCESS_RIGHT65',b'ACCESS65_PREPARED',b'ACCESS65_AUDIT',b'EMBERFIELD_SEAM_LAB64',b'SEAM64_PREPARED',b'SEAM64_AUDIT',b'EMBERFIELD_HUD_AUDIT63',b'HUD63_AUDIT',b'interpreter_cpu_benchmark62',b'cave_wand62_oracle',b'WAND62_CPU scene=',b'paired_raster61_benchmark',b'cavern_reference60',b'RASTER61 scene=',b'EMBERFIELD_COMBAT_LAB60',b'COMBAT_LAB60_PREPARED',b'COMBAT_AUDIT60',b'EMBERFIELD_FLASK_TOUCH59',b'FLASK_TOUCH59_EVENT',b'EMBERFIELD_FLASK_LAB59',b'FLASK_LAB59_PREPARED',b'FLASK_AUDIT59',b'EMBERFIELD_FLASK_AUDIT59',b'EMBERFIELD_REACH_INSPECT',b'REACH_INSPECT_PREPARED',b'EMBERFIELD_SURFACE_AUDIT54',b'SURFACE_AUDIT54',b'EMBERFIELD_SEDIMENT_LAB',b'SEDIMENT_LAB_PREPARED',b'SEDIMENT_AUDIT50',b'EMBERFIELD_ANCIENT_INSPECT',b'ANCIENT_INSPECT_PREPARED',b'EMBERFIELD_WALK_LAB',b'WALK_LAB_PREPARED',b'EMBERFIELD_BODY_LAB',b'BODY_LAB_PREPARED',b'PHYSICS_AUDIT48',b'EMBERFIELD_FLORA_LAB',b'FLORA_LAB_PREPARED',b'FLORA_AUDIT',b'EMBERFIELD_ENEMY_LAB',b'ENEMY_LAB_PREPARED',b'ENEMY_AUDIT',b'EMBERFIELD_DEPTH_LAB',b'DEPTH_LAB_PREPARED',b'EMBERFIELD_WAND_LAB',b'WAND_LAB_PREPARED',b'WAND_AUDIT',b'EMBERFIELD_FRAME_DELAY_MS',b'EMBERFIELD_TEMPO_LAB',b'TEMPO_LAB_PREPARED',b'tick_reference42',b'conduct_reference42',b'RASTER_FROZEN_REUSE',b'EMBERFIELD_BLAST_LAB',b'BLAST_LAB_PREPARED',b'BLAST_AUDIT',b'EMBERFIELD_SMOKE_',b'EMBERFIELD_CAVE_CHECK',b'CAVE_CHECK_PREPARED:',b'EMBERFIELD_WORLD_SEED',b'EMBERFIELD_WORLD_INSPECT',b'WORLD_INSPECT_PREPARED',b'EMBERFIELD_LOOT_INSPECT',b'EMBERFIELD_LOOT_GOLD',b'LOOT_INSPECT_PREPARED',b'EMBERFIELD_UI_AUDIT',b'UI_LAYOUT_AUDIT',b'EMBERFIELD_TOUCH_PREVIEW',b'EMBERFIELD_TOUCH_REPLAY',b'TOUCH_REPLAY_SAMPLE',b'EMBERFIELD_COMBAT_INSPECT',b'COMBAT_AUDIT',b'COMBAT_INSPECT_PREPARED',b'EMBERFIELD_MATERIAL_LAB',b'MATERIAL_LAB_PREPARED',b'MATERIAL_AUDIT']:assert s not in native,s
for n in ['assets/cave/aerial77.rgba','assets/cave/hero57.rgba','assets/cave/hero73.rgba','assets/cave/enemies52.rgba','assets/cave/props54.rgba','assets/cave/organic53.idx','assets/fonts/EmberfieldPixel.ttf']:assert (R/n).read_bytes() in native,n
assert sha(native)!=json.loads((R/'artifacts/v76/apk-integrity.json').read_text())['native_sha256']
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha((R/n).read_bytes())==h,n
log=(A/'release-tests-all.log').read_text();assert 'FAILED' not in log and 'test result: ok.' in log
count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
assert count==1437,count
assert 'Finished `dev`' in (A/'release-clippy.log').read_text() and 'error:' not in (A/'release-clippy.log').read_text()
assert (A/'release-fmt.log').read_text()==''
assert len(re.findall(r'OUTCOME Escaped', (A/'release-routes.log').read_text()+(A/'release-routes-safe.log').read_text()))==8
report=dict(version='0.77.0',version_code=78,file=APK.name,apk_bytes=APK.stat().st_size,apk_sha256=sha(APK.read_bytes()),native_sha256=sha(native),compiled_native_sha256=sha(compiled.read_bytes()),certificate_sha256=cert,signature_valid=True,same_certificate_as_previous=False,application_id='org.emberfield.prototype.remains',min_sdk=26,target_sdk=36,abi='arm64-v8a',apk_crc_ok=True,zipalign_16k=True,elf_load_alignments=align,zip_overhead_bytes=overhead,packaged_native_matches_reproduced_compile_and_strip=True,debug_hooks_absent=True,side_view_only=True,cave_assets_embedded=True,compiled_input_pins_verified=len(pins),tests=count,natural_input_simulation_routes_escaped=8,debug_apk=True,physical_android_tested=False,minimum_120fps_verified=False,refresh_request_implemented=True,twin_sticks_implemented=True,internal_resolution=[384,216],swappy_integrated=False,limits=['Not installed on phone/emulator; no touch/lifecycle/update/FPS/PSS/thermal proof','Exact geometry-validated render caching; pixel shadowcasting with inward3pixel sight feather,55ms rise and inward2pixel local light feather is our approximation, not Noita engine parity.16sourcecap,4x4memory; no disk save or GI','Bounded near-player material window, not whole-world fluid physics','Original graph-first generator, not Noita Herringbone Wang; fourteenth generator revision; original regional set-pieces and graph contacts; six contiguous provinces within three depth bands, three-depth graph/96 logical sites plus surface valley; not unconstrained geology','No disk save; gatedfloorcarry implemented;3slots/16cardoptions, no trigger/shuffle/payload','Clay/humus are Soil deposit classifications/tints, not new particle materials or plasticity','Giant fungal tree spans chambers of this map, not independent game floors; no full biological metabolism','Loaded Soil roof failure is a local1-3cell cap approximation, not FEM or universal stone collapse; generation excavates arriving loose spoil, runtime does not delete sand for routes','Walking tests cover bounded curbs/debris fixtures, not proof of zero snagging in all worlds','Generation-onlysoftseams:onlyRocktoSoil,up to6;localbodypathnotglobaloptimal/fuelproof;extra transient generationCPU/memory,notFPSoptimization'])
(A/'apk-integrity.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.77.0-SHA256.txt').write_text(report['apk_sha256']+'  '+APK.name+'\n')
print('PASS APK0.77/code78: signing/CRC/16K/native/assets/no-debug-hooks/source-pins/tests',count)
print(report['apk_bytes'],report['apk_sha256'])
