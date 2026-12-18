#!/usr/bin/env python3
"""Validate the produced Emberfield Android APK/AAB before publishing CI artifacts.

Requires Android build-tools 36.0.0, NDK 28.2.13676358 and Pillow.
The debug certificate is reported, not pinned, unless
EMBERFIELD_EXPECTED_CERT_SHA256 is explicitly configured in CI.
"""
import hashlib
import io
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path
from zipfile import ZipFile

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts"
SDK = Path(os.environ["ANDROID_HOME"])
BT = SDK / "build-tools" / "36.0.0"
NDK = Path(os.environ.get("ANDROID_NDK_HOME", str(SDK / "ndk" / "28.2.13676358")))
READELF = NDK / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin" / "llvm-readelf"
APK = OUT / "emberfield-0.77.0-arm64-debug.apk"
AAB = OUT / "emberfield-0.77.0-arm64-unsigned.aab"
VERSION = "0.77.0"
VERSION_CODE = 78
APP_ID = "org.emberfield.prototype.remains"
APP_LABEL = "Emberfield Expedition 0.77"


def run(args, log_name):
    result = subprocess.run([str(arg) for arg in args], capture_output=True, text=True)
    (OUT / log_name).write_text(result.stdout + result.stderr, encoding="utf-8")
    if result.returncode:
        raise RuntimeError(f"{log_name}: command exited with {result.returncode}")
    return result.stdout + result.stderr


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require_file(path):
    if not path.is_file() or path.stat().st_size == 0:
        raise FileNotFoundError(f"Missing or empty build output: {path}")


OUT.mkdir(parents=True, exist_ok=True)
for tool in (BT / "apksigner", BT / "zipalign", BT / "aapt", READELF):
    require_file(tool)
require_file(APK)
require_file(AAB)

signature = run(
    [BT / "apksigner", "verify", "--verbose", "--print-certs", APK],
    "apk-signature-v77.log",
)
run([BT / "zipalign", "-c", "-P", "16", "-v", "4", APK], "apk-zipalign-v77.log")
badging = run([BT / "aapt", "dump", "badging", APK], "apk-badging-v77.log")
assert f"name='{APP_ID}'" in badging, "Unexpected application ID"
assert f"versionName='{VERSION}'" in badging, "Unexpected versionName"
assert f"versionCode='{VERSION_CODE}'" in badging, "Unexpected versionCode"
assert f"application-label:'{APP_LABEL}'" in badging, "Unexpected launcher label"

manifest = run(
    [BT / "aapt", "dump", "xmltree", APK, "AndroidManifest.xml"],
    "apk-manifest-v77.log",
)
assert re.search(r"android:screenOrientation[^\n]*\(type 0x10\)0x6", manifest), (
    "sensorLandscape orientation not found"
)
assert "GameActivity" in manifest, "GameActivity missing from APK manifest"
assert re.search(r"android:resizeableActivity[^\n]*0xffffffff", manifest), (
    "Activity is not marked resizeable"
)

with ZipFile(APK) as apk_zip, ZipFile(AAB) as aab_zip:
    assert apk_zip.testzip() is None, "APK ZIP CRC validation failed"
    assert aab_zip.testzip() is None, "AAB ZIP CRC validation failed"

    activity_descriptor = b"Lorg/emberfield/prototype/remains/GameActivity;"
    apk_dex = [name for name in apk_zip.namelist() if re.fullmatch(r"classes\d*\.dex", name)]
    aab_dex = [
        name for name in aab_zip.namelist()
        if re.fullmatch(r"base/dex/classes\d*\.dex", name)
    ]
    assert any(activity_descriptor in apk_zip.read(name) for name in apk_dex), (
        "GameActivity missing from APK DEX"
    )
    assert any(activity_descriptor in aab_zip.read(name) for name in aab_dex), (
        "GameActivity missing from AAB DEX"
    )

    packed_icon = Image.open(io.BytesIO(apk_zip.read("res/drawable/icon.png"))).convert("RGBA")
    source_icon = Image.open(ROOT / "android/app/src/main/res/drawable/icon.png").convert("RGBA")
    assert packed_icon.size == source_icon.size
    assert packed_icon.tobytes() == source_icon.tobytes(), "Stale launcher icon in APK"

    native = apk_zip.read("lib/arm64-v8a/libemberfield.so")
    assert native == aab_zip.read("base/lib/arm64-v8a/libemberfield.so"), (
        "APK and AAB contain different native libraries"
    )
    assert not any(
        name.startswith("META-INF/") and name.endswith((".RSA", ".DSA", ".EC"))
        for name in aab_zip.namelist()
    ), "AAB unexpectedly contains a signing certificate"

for hook in (
    b"EMBERFIELD_SMOKE_FIRE", b"EMBERFIELD_SMOKE_STATS", b"EMBERFIELD_SMOKE_REROLL",
    b"EMBERFIELD_SMOKE_GUIDE", b"EMBERFIELD_SMOKE_REGIONAL", b"EMBERFIELD_SMOKE_CORE",
    b"EMBERFIELD_SMOKE_EVOLUTION", b"EMBERFIELD_SMOKE_TREASURE", b"EMBERFIELD_SMOKE_ACTIONS",
    b"EMBERFIELD_SMOKE_BIOME", b"EMBERFIELD_SMOKE_SEED", b"EMBERFIELD_SMOKE_SURVEY",
    b"EMBERFIELD_SMOKE_VOWS", b"EMBERFIELD_SMOKE_DIRECTOR", b"EMBERFIELD_SMOKE_LEVEL",
    b"EMBERFIELD_SMOKE_SHORT_RUN", b"EMBERFIELD_SMOKE_SHOWCASE", b"EMBERFIELD_SMOKE_LANG",
    b"EMBERFIELD_SMOKE_REMAINS", b"EMBERFIELD_SMOKE_BUILD", b"EMBERFIELD_SMOKE_SUPPLY",
    b"EMBERFIELD_SMOKE_SAFE_INSETS",
):
    assert hook not in native, f"Debug-only hook leaked into Android binary: {hook.decode()}"

# These are the production assets included by the active Android game
# modules (cavern.rs, cavern_art52.rs, cavern_graphics73.rs,
# cavern_organic53.rs and cavern_style76.rs). Older atlas/map source packs
# are not the runtime asset pipeline for this client.
embedded_assets = [
    ROOT / "assets/fonts/EmberfieldPixel.ttf",
    ROOT / "assets/cave/enemies52.rgba",
    ROOT / "assets/cave/props54.rgba",
    ROOT / "assets/cave/hero73.rgba",
    ROOT / "assets/cave/organic53.idx",
    ROOT / "assets/cave/aerial77.rgba",
]
for asset in embedded_assets:
    assert asset.is_file(), f"Source asset missing: {asset}"
    assert asset.read_bytes() in native, f"Native library does not embed current asset: {asset.name}"

with tempfile.TemporaryDirectory() as temp_dir:
    library = Path(temp_dir) / "libemberfield.so"
    library.write_bytes(native)
    headers = run([READELF, "-lW", library], "elf-program-headers-v77.log")
    load_alignments = [
        line.split()[-1]
        for line in headers.splitlines()
        if line.strip().startswith("LOAD ")
    ]
    assert load_alignments, "No ELF LOAD segments found"
    assert all(int(value, 16) >= 16384 for value in load_alignments), (
        f"ELF LOAD segment alignment below 16 KiB: {load_alignments}"
    )
    run([READELF, "-dW", library], "elf-needed-v77.log")
    symbols = run([READELF, "--dyn-syms", library], "elf-symbols-v77.log")
    for symbol in (
        "ANativeActivity_onCreate",
        "android_main",
        "Java_org_emberfield_prototype_remains_GameActivity_nativeSetInsets",
        "Java_org_emberfield_prototype_remains_GameActivity_nativeSetRefresh",
    ):
        assert symbol in symbols, f"Required native symbol missing: {symbol}"

certificate_match = re.search(r"certificate SHA-256 digest: ([0-9a-fA-F]+)", signature)
assert certificate_match, "Could not read APK signing certificate SHA-256"
certificate = certificate_match.group(1).lower()
expected_certificate = os.environ.get("EMBERFIELD_EXPECTED_CERT_SHA256", "").strip().lower()
if expected_certificate:
    assert certificate == expected_certificate, (
        "APK signing certificate differs from EMBERFIELD_EXPECTED_CERT_SHA256"
    )

report = {
    "version": VERSION,
    "version_code": VERSION_CODE,
    "orientation": "sensorLandscape",
    "application_id": APP_ID,
    "launcher_label": APP_LABEL,
    "apk_bytes": APK.stat().st_size,
    "aab_bytes": AAB.stat().st_size,
    "apk_sha256": sha(APK.read_bytes()),
    "aab_sha256": sha(AAB.read_bytes()),
    "native_sha256": sha(native),
    "native_identical_in_apk_and_aab": True,
    "embedded_pixel_assets_match_source": True,
    "zip_crc_ok": True,
    "apk_signature_valid": True,
    "apk_16k_zipalign": True,
    "elf_load_alignments": load_alignments,
    "debug_hooks_absent": True,
    "aab_unsigned": True,
    "certificate_sha256": certificate,
    "expected_certificate_pinned": bool(expected_certificate),
    "launcher_icon_pixels_match_source": True,
    "immersive_activity_dex_and_jni_present": True,
    "resizeable_activity": True,
    "physical_android_tested": False,
}
(OUT / "package-integrity-v77.json").write_text(
    json.dumps(report, indent=2) + "\n", encoding="utf-8"
)
print("PASS: APK signature, 16 KiB ZIP alignment, app metadata and manifest")
print("PASS: APK/AAB archives, DEX Activity, identical ARM64 native library")
print("PASS: JNI entry points, ELF 16 KiB LOAD alignment and required symbols")
print("PASS: embedded pixel assets, launcher icon, debug hooks and unsigned AAB")
print("NOTE: physical-device installation, rendering, touch and lifecycle remain untested")
print(json.dumps(report, indent=2))
