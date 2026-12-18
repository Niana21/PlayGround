#!/usr/bin/env python3
"""Independent final consistency check; never infers device FPS from kernel times."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import hashlib,json,re,base64,io,os
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v35';P=R.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());d=json.loads((A/'delivery.json').read_text());m=json.loads((A/'manual-runtime-review.json').read_text());v=json.loads((R/'reports/v0.35-performance/runtime-checks.json').read_text());perf=json.loads((A/'performance-summary.json').read_text())
assert i['version_code']==d['version_code']==36 and i['tests']==d['tests']==567
assert not i['physical_android_tested'] and not i['minimum_120fps_verified'] and not d['minimum_120fps_verified']
assert i['debug_hooks_absent'] and i['side_view_only'] and i['refresh_request_implemented'] and not i['swappy_integrated']
assert i['signature_valid'] and i['zipalign_16k'] and i['packaged_native_matches_reproduced_compile_and_strip']
pins=json.loads((A/'compiled-inputs.json').read_text());assert len(pins)==139
for n,h in pins.items():assert sha(R/n)==h,n
assert len(m['frames'])==24 and m['frames']==v['frames'] and len(m['exact_4px_world_crops'])==4
assert m['all_final_frames_reviewed'] and m['binary_sha256']==v['binary_sha256']
assert all(n['inside'] for layout in v['layout_checks'] for n in layout['nodes'])
assert len(v['actions'])==4 and all(a['verified'] for a in v['actions'])
assert v['actions'][0]['seeds']==['41','2654435810','2654435810']
assert v['actions'][1]['gold_after']==110 and v['actions'][2]['gold_after']==82
for row in m['frames']:assert sha(R/row['file'])==row['sha256'],row['file']
for n in m['exact_4px_world_crops']:
 cr=Image.open(R/n).convert('RGB').crop(tuple(m['crop_box']));assert cr.resize((320,128),Image.Resampling.NEAREST).resize(cr.size,Image.Resampling.NEAREST).tobytes()==cr.tobytes()
log=(A/'tests-all.log').read_text();assert 'FAILED' not in log
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))==567
assert sum(map(int,re.findall(r'failed; (\d+) ignored',log)))==2
assert (A/'fmt.log').read_text()==''
assert 'Finished `dev`' in (A/'clippy.log').read_text() and 'error:' not in (A/'clippy.log').read_text()
assert len(re.findall('OUTCOME Escaped',(A/'routes.log').read_text()))==8
assert 'PASS 9 refresh-mode selection cases' in (A/'refresh-policy-tests.log').read_text()
gen=json.loads((A/'generation-audit.json').read_text());assert gen['unique_material_maps']==66 and gen['all_actor_samples_clear']
assert len(perf['rounds'])==3 and len(perf['summary'])==5 and not perf['minimum_120fps_verified']
for rows in perf['rounds']:
 assert len(rows)==5 and rows[1]['lights']==24 and all(r['samples_each']==300 for r in rows)
for scene in range(5):assert len({rows[scene]['digest'] for rows in perf['rounds']})==1
assert all(r['new_p50_median_ms']<r['old_p50_median_ms'] for r in perf['summary'])
assert 'FRAME_METRICS' in (A/'runtime-ordinary.log').read_text()
apk=P/d['apk_file'];assert sha(apk)==i['apk_sha256']==d['apk_sha256']
with ZipFile(apk) as z:assert z.testzip() is None and hashlib.sha256(z.read('lib/arm64-v8a/libemberfield.so')).hexdigest()==i['native_sha256']
with ZipFile(P/d['zip_file']) as z:assert z.testzip() is None and hashlib.sha256(z.read(apk.name)).hexdigest()==sha(apk)
assert sha(P/d['zip_file'])==d['zip_sha256']
with ZipFile(P/d['source_zip']) as z:
 assert z.testzip() is None
 for n in z.namelist():assert not n.endswith(('.p12','.pfx','.jks','.keystore','.so','.key','.pem')) and 'jniLibs/' not in n and not n.endswith('local.properties')
 for line in z.read('SOURCE_SHA256SUMS').decode().splitlines():
  h,n=line.split('  ',1);assert hashlib.sha256(z.read(n)).hexdigest()==h,n;assert z.read(n)==(R/n).read_bytes(),n
 for n,h in pins.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
 for n in ['scripts/final_audit_v35.py','scripts/measure_android_v35.sh','docs/NOITA-WANDS-AND-120FPS.md','reports/v0.35-performance/runtime-checks.json']:assert z.read(n)==(R/n).read_bytes(),n
assert sha(P/d['source_zip'])==d['source_zip_sha256']
for line in (P/'EMBERFIELD-0.35.0-SHA256.txt').read_text().splitlines():
 h,n=line.split('  ',1);assert sha(P/n)==h,n
page=(R/'START_HERE.html').read_text();images=re.findall(r'src="(data:image/[^\"]+)"',page);assert len(images)==4
for uri in images:Image.open(io.BytesIO(base64.b64decode(uri.split(',',1)[1],validate=True))).verify()
assert not re.search(r'<(?:script|img|link)[^>]+(?:src|href)=[\"\']https?://',page)
assert '120FPS: ЦЕЛЬ ПОКА НЕ ПОДТВЕРЖДЕНА' in page
exclude={'.arena','.cache','.local','.mypy_cache','.next','.nox','.npm','.nuxt','.output','.parcel-cache','.playwright-cli','.pytest_cache','.ruff_cache','.svelte-kit','.tox','.turbo','.venv','.vite','__pycache__','build','coverage','dist','node_modules','out','target'}
size=count=0
for root,dirs,names in os.walk(P):
 dirs[:]=[n for n in dirs if n not in exclude]
 for n in names:
  p=Path(root)/n
  if not p.is_symlink():size+=p.stat().st_size;count+=1
assert size<127*1048576 and count<10000,(size/1048576,count)
report=dict(status='PASS within documented scope;120FPS acceptance NOT passed',version='0.35.0',version_code=36,tests=567,ignored=2,source_pins=139,reviewed_linux_frames=24,exact_4px_world_crops=4,natural_input_simulation_routes=8,unique_raster_maps_audited=66,java_selection_cases=9,paired_cpu_scenes=5,paired_cpu_rounds=3,physical_android_tested=False,minimum_120fps_verified=False,apk_sha256=sha(apk),snapshot_mib=round(size/1048576,2),snapshot_files=count,limits=i['limits'])
(A/'final-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS final0.35/code36:567tests/139pins/24Linuxframes/4exact-crops/8routes/66maps/9Java/5pairedCPUscenes/APK+ZIP+sourceZIP;',report['snapshot_mib'],'MiB;120FPS NOT verified')
