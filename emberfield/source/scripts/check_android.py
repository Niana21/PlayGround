#!/usr/bin/env python3
"""Validate built Android archives. Requires Android build-tools 36.0.0 and NDK."""
import hashlib,json,os,re,subprocess,tempfile,io
from PIL import Image
from pathlib import Path
from zipfile import ZipFile
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'artifacts'
SDK=Path(os.environ['ANDROID_HOME'])
BT=SDK/'build-tools/36.0.0'
NDK=Path(os.environ.get('ANDROID_NDK_HOME',str(SDK/'ndk/28.2.13676358')))
READELF=NDK/'toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf'
def run(args,log):
    p=subprocess.run([str(a) for a in args],capture_output=True,text=True)
    (OUT/log).write_text(p.stdout+p.stderr)
    if p.returncode: raise RuntimeError(f'{log}: exit {p.returncode}')
    return p.stdout+p.stderr
def sha(data): return hashlib.sha256(data).hexdigest()
apk=OUT/'emberfield-0.22.0-arm64-debug.apk'
aab=OUT/'emberfield-0.22.0-arm64-unsigned.aab'
sign=run([BT/'apksigner','verify','--verbose','--print-certs',apk],'apk-signature-v22.log')
run([BT/'zipalign','-c','-P','16','-v','4',apk],'apk-zipalign-v22.log')
badging=run([BT/'aapt','dump','badging',apk],'apk-badging-v22.log')
assert "name='org.emberfield.prototype.remains'" in badging
assert "versionName='0.22.0'" in badging
assert "versionCode='23'" in badging
manifest=run([BT/"aapt","dump","xmltree",apk,"AndroidManifest.xml"],"apk-manifest-v22.log")
assert re.search(r'android:screenOrientation[^\n]*\(type 0x10\)0x6',manifest), 'sensorLandscape not found'

assert "application-label:'Emberfield Realms 0.22'" in badging
assert 'GameActivity' in manifest
assert re.search(r'android:resizeableActivity[^\n]*0xffffffff',manifest)
with ZipFile(apk) as z,ZipFile(aab) as b:
    assert z.testzip() is None and b.testzip() is None
    descriptor=b'Lorg/emberfield/prototype/remains/GameActivity;'
    apk_dex=[n for n in z.namelist() if re.fullmatch(r'classes\d*\.dex',n)]
    aab_dex=[n for n in b.namelist() if re.fullmatch(r'base/dex/classes\d*\.dex',n)]
    assert any(descriptor in z.read(n) for n in apk_dex), 'Immersive Activity missing in APK DEX'
    assert any(descriptor in b.read(n) for n in aab_dex), 'Immersive Activity missing in AAB DEX'
    packed_icon=Image.open(io.BytesIO(z.read('res/drawable/icon.png'))).convert('RGBA')
    source_icon=Image.open(ROOT/'android/app/src/main/res/drawable/icon.png').convert('RGBA')
    assert packed_icon.size==source_icon.size and packed_icon.tobytes()==source_icon.tobytes(), 'Stale launcher icon'
    native=z.read('lib/arm64-v8a/libemberfield.so')
    assert native==b.read('base/lib/arm64-v8a/libemberfield.so')
    assert not any(n.startswith('META-INF/') and n.endswith(('.RSA','.DSA','.EC')) for n in b.namelist()), 'AAB unexpectedly signed'
for hook in (b'EMBERFIELD_SMOKE_FIRE',b'EMBERFIELD_SMOKE_STATS',b'EMBERFIELD_SMOKE_REROLL',b'EMBERFIELD_SMOKE_GUIDE',b'EMBERFIELD_SMOKE_REGIONAL',b'EMBERFIELD_SMOKE_CORE',b'EMBERFIELD_SMOKE_EVOLUTION',b'EMBERFIELD_SMOKE_TREASURE',b'EMBERFIELD_SMOKE_ACTIONS',b'EMBERFIELD_SMOKE_BIOME',b'EMBERFIELD_SMOKE_SEED',b'EMBERFIELD_SMOKE_SURVEY',b'EMBERFIELD_SMOKE_VOWS',b'EMBERFIELD_SMOKE_DIRECTOR',b'EMBERFIELD_SMOKE_LEVEL',b'EMBERFIELD_SMOKE_SHORT_RUN',b'EMBERFIELD_SMOKE_SHOWCASE',b'EMBERFIELD_SMOKE_LANG',b'EMBERFIELD_SMOKE_REMAINS',b'EMBERFIELD_SMOKE_BUILD',b'EMBERFIELD_SMOKE_SUPPLY',b'EMBERFIELD_SMOKE_SAFE_INSETS'):
    assert hook not in native,hook
embedded_assets = [ROOT/'assets/fonts/EmberfieldPixel.ttf', ROOT/'assets/sprites/atlas.png', ROOT/'assets/sprites/actions.png', ROOT/'assets/sprites/actions.json', ROOT/'assets/sprites/atlas.json', ROOT/'assets/maps/environment.json', ROOT/'assets/maps/environment.png', ROOT/'assets/i18n/ru.json', ROOT/'assets/i18n/en.json']
embedded_assets += [ROOT/f'assets/maps/terrain_{i}.png' for i in range(8)]
for asset in embedded_assets:
    assert asset.read_bytes() in native, f'Native does not embed current pixel asset: {asset.name}'
with tempfile.TemporaryDirectory() as d:
    so=Path(d)/'libemberfield.so';so.write_bytes(native)
    headers=run([READELF,'-lW',so],'elf-program-headers-v22.log')
    load=[l.split()[-1] for l in headers.splitlines() if l.strip().startswith('LOAD ')]
    assert load and all(int(v,16)>=16384 for v in load),load
    run([READELF,'-dW',so],'elf-needed-v22.log')
    symbols=run([READELF,'--dyn-syms',so],'elf-symbols-v22.log')
    assert 'ANativeActivity_onCreate' in symbols and 'android_main' in symbols
    assert 'Java_org_emberfield_prototype_remains_GameActivity_nativeSetInsets' in symbols
cert=re.search(r'certificate SHA-256 digest: (\w+)',sign).group(1)
report=dict(version='0.22.0',version_code=23,orientation='sensorLandscape',application_id='org.emberfield.prototype.remains',launcher_label='Emberfield Realms 0.22',apk_bytes=apk.stat().st_size,aab_bytes=aab.stat().st_size,apk_sha256=sha(apk.read_bytes()),aab_sha256=sha(aab.read_bytes()),native_sha256=sha(native),native_identical=True,embedded_pixel_assets_match_source=True,zip_crc_ok=True,apk_signature_valid=True,apk_16k_zipalign=True,elf_load_alignments=load,debug_hooks_absent=True,aab_unsigned=True,certificate_sha256=cert,same_signing_certificate_as_0_1=False,same_signing_certificate_as_0_6=(cert=='3612355151908d8f2ae7a5cab5a4127f789f5cf6afc52d0740e1a727a2e0f3a7'),
            same_signing_certificate_as_0_2=(cert=="3ced53c707916e018e89fb300347d58d683a7fab95f27067bfe91f948510a63f"),same_signing_certificate_as_0_3=(cert=="3ced53c707916e018e89fb300347d58d683a7fab95f27067bfe91f948510a63f"),physical_android_tested=False)
report['launcher_icon_pixels_match_source']=True
report['immersive_activity_dex_and_jni_present']=True
report['resizeable_activity']=True
report['same_signing_certificate_as_0_6_1']=(cert=='6afc39f2780cf7ef46cd89fd229d6c23b4a2df8a5044503ba54c409f0edc8c1b')
assert report['same_signing_certificate_as_0_6_1'], 'Signing-key mismatch: do not ship an incompatible update'
print('NOTE: 0.22 keeps the ID and certificate of 0.6.1+. Update without uninstalling; 0.6 and older stay separate. Physical update has not been tested.')
(OUT/'package-integrity-v22.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
