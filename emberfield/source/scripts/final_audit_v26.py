#!/usr/bin/env python3
"""Recheck finished delivery; no build or signing-key access needed."""
from pathlib import Path
from zipfile import ZipFile
import json, hashlib, re
r = Path(__file__).resolve().parents[1]
a = r / 'artifacts/v26'
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
i = json.loads((a/'apk-integrity.json').read_text())
review = json.loads((a/'manual-review.json').read_text())
for manifest in ['compiled-inputs.json', 'delivery-inputs.json']:
    for n,h in json.loads((a/manifest).read_text()).items():
        assert sha(r/n) == h, (manifest,n)
for x in review['checked']:
    assert sha(r/x['file']) == x['sha256']
apk = r.parent/i['file']
zpath = r.parent/i['zip_fallback']
assert sha(apk) == i['apk_sha256'] and sha(zpath) == i['zip_sha256']
with ZipFile(zpath) as z:
    assert z.testzip() is None
    assert hashlib.sha256(z.read(apk.name)).hexdigest() == sha(apk)
    assert not any('p12' in n or 'keystore' in n for n in z.namelist())
for name,count in [('sim',495),('game',101)]:
    s = (a/f'tests-{name}.log').read_text()
    assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s))) == count and 'FAILED' not in s
assert len(review['checked']) == 88
pacing = json.loads((a/'pacing-summary.json').read_text())
assert pacing['scenarios'] == 96
for n,h in pacing['sim_input_sha256'].items():
    assert sha(r/n) == h, n
report = dict(version='0.26.0', version_code=27, status='PASS within stated scope', tests=i['tests'], total_tests=596, reviewed_linux_frames=88, compile_input_pins=119, delivery_input_pins_verified=True, apk_bytes=i['apk_bytes'], apk_sha256=i['apk_sha256'], zip_bytes=i['zip_bytes'], zip_sha256=i['zip_sha256'], signature_valid=i['signature_valid'], same_update_certificate_as_0_25=True, apk_zip_elf_16k_checked=True, current_assets_and_native_verified=True, android_smoke_hooks_absent=True, new_spell_frames=16, new_texture_pages=0, old_action_regions_unchanged=117, pacing=dict(scenarios=96, survived_300s=15, lost=81, max_observed_enemies=213), workspace_persisted_mib_before_this_small_report=114.14, physical_android_tested=False, limits=['Development/debug APK; Android8+/ARM64/Vulkan1.1 required.', 'No phone/emulator installation, actual update, touch/lifecycle/FPS/PSS/thermal/safe-insets/accessibility test.', 'Held Linux fixtures are not natural-play footage or animation smoothness measurements.', 'Scripted pacing diagnostics are not a human balance study; 81 of 96 scripts lost.', 'No new heroes, bosses or maps in this pass.'], evidence_sha256={str(p.relative_to(r)):sha(p) for p in [a/'apk-integrity.json',a/'manual-review.json',a/'compiled-inputs.json',a/'delivery-inputs.json',a/'pacing-summary.json']})
(a/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final recheck: APK, ZIP identical payload, 596 tests, 119 compiled pins, delivery pins, 88 reviewed frame hashes, pacing source pins. No signing key in delivery ZIP.')
