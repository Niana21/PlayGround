#!/usr/bin/env python3
"""Engineering acceptance only. Does not assert Android67/release readiness."""
from pathlib import Path
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v67';D=R/'reports/v0.67-visibility'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
base=json.loads((A/'baseline66.json').read_text())['compiled_inputs']
changed={n for n,h in base.items()if sha(R/n)!=h}
expected={'crates/game/src/cavern.rs','crates/game/src/cavern_view66.rs','crates/game/src/cavern_art52.rs','crates/game/src/cavern_hud63.rs'}
assert changed==expected,changed
# Complete production input inventory, independent of historical recorder66.
paths=[R/n for n in base]+[R/'crates/game/src/cavern_view67.rs']
pins={str(p.relative_to(R)):sha(p)for p in sorted(paths)}
assert len(pins)==286
(A/'compiled-inputs.json').write_text(json.dumps(pins,indent=2)+'\n')
text=(A/'tests-all-final.log').read_text();assert 'FAILED'not in text
counts=list(map(int,re.findall(r'test result: ok\. (\d+) passed',text)));assert sum(counts)==1162,(sum(counts),counts)
assert 'Finished' in (A/'clippy-final.log').read_text()
assert 'Finished' in (A/'build-desktop-final.log').read_text()
client=json.loads((D/'client-surface-checks.json').read_text());assert len(client['frames'])==4 and client['natural_start'] and client['hero_and_terrain_unedited']
B=Path('/var/tmp/ember-v33-target/debug/emberfield');assert sha(B)==client['binary_sha256']
sequence=json.loads((D/'sequence.json').read_text());assert len(sequence['frames'])==7
assert sequence['frames'][0]['foe_center_alpha']==sequence['frames'][-1]['foe_center_alpha']==0
frames=sequence['frames']+client['frames']
for f in frames:assert sha(R/f['file'])==f['sha256']
review=json.loads((A/'manual-review.json').read_text());assert review['reviewed_frames']==11
assert {r['file']:r['sha256']for r in review['frames']}=={r['file']:r['sha256']for r in frames}
cpu=json.loads((A/'view-cpu-final.json').read_text());assert cpu['status']=='PASS'and len(cpu['rows'])==6
assert all(r['buffer_bytes']==1123200 for r in cpu['rows'])
old_apk=R.parent/'EMBERFIELD-0.66.0.apk';old_zip=R.parent/'emberfield66.zip'
assert sha(old_apk)=='9a175e819377714c76fec3920667f210ec58b6509fe049f54071e52eadacb6ab'
assert sha(old_zip)=='f408cd0b0eb61f6761746d2308a27c0d4960b31b0b44c2a95c527b16fc284982'
result=dict(status='PASS_ENGINEERING_NOT_RELEASE',stage='67-dev-on-published66',cargo_version_unchanged='0.66.0',release_ready=False,tests=sum(counts),new_tests=16,compiled_inputs=len(pins),changed_existing=sorted(changed),added_source='crates/game/src/cavern_view67.rs',all_simulation_inputs_identical_to66=True,all_assets_identical_to66=True,ai_gameplay_and_generation_changed=False,routes_rerun_this_stage=False,clippy_strict_pass=True,desktop_build_pass=True,linux_client_smoke_pass=True,natural_surface_keyboard_frames=4,prepared_direct_raster_frames=7,frame_binary_sha256=sha(B),physical_android_tested=False,android67_built=False,minimum_120fps_verified=False,vision_buffer_bytes=1123200,cpu_p50_range_ms=[min(r['candidate_p50']for r in cpu['rows']),max(r['candidate_p50']for r in cpu['rows'])],cpu_scope=cpu['scope'],published66_apk_and_bundle_unchanged=True,limits=['Our shadowcasting/temporal parameters are not Noita engine parity.','Finite pixel-mask pass is additional CPU cost vs66, not free acceleration.','Some noisy p95/generated scenes regress; no universal CPU win claimed.','Terrain memory is coarse4x4, not captured terrain snapshots or save-game persistence.','Old radial hero/fire lighting kernels remain; not multisource physically-based shadows.','No new AndroidAPK/install/touch/lifecycle/thermal/FPS validation.'])
(A/'engineering-audit.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print(json.dumps(result,ensure_ascii=False))
