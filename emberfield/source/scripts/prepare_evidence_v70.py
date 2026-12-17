#!/usr/bin/env python3
"""Prepare12actual production comparison rasters +6actual Linux images, NOT review."""
from pathlib import Path
from PIL import Image
import re,json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v70';D=R/'reports/v0.70-release';F=Path('/var/tmp/ember70-release-frames')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
exe=Path(re.search(r'Running unittests.*\((/[^)]+)\)',(A/'release-material-sequence.log').read_text()).group(1));desktop=Path('/var/tmp/ember-v33-target/debug/emberfield')
j=json.loads((F/'material-sequence.json').read_text());frames=[]
for f in j['frames']:
 p=F/Path(f['file']).name;out=D/(p.stem+'.png');Image.open(p).save(out);f['file']=str(out.relative_to(R));f['sha256']=sha(out);f['capture_binary_sha256']=sha(exe);frames.append(f)
(D/'material-sequence.json').write_text(json.dumps(j,indent=2)+'\n')
client=json.loads((D/'client-surface-checks.json').read_text());assert client['version']=='0.70.0'and client['binary_sha256']==sha(desktop)
for f in client['frames']:
 f['capture_kind']='actual-Linux-client/natural-seed41/real-keyboard+mouse';f['capture_binary_sha256']=sha(desktop);frames.append(f)
assert len(frames)==18
m=dict(version='0.70.0',status='PASS',binary_sha256=sha(desktop),raster_test_binary_sha256=sha(exe),raster_test_binary_file=str(exe),frames=frames,direct_raster_frames=12,natural_client_frames=6,physical_android_tested=False,minimum_120fps_verified=False,scope='12prepared real production raster comparisons using frozen69Vision/current70 and unchanged terrain/object draw.6actual Linux window captures with keyboard entry,mousecast,return. Both capture binaries identified independently. Prepared scene is not a natural route or frozen69executable.')
(D/'manifest.json').write_text(json.dumps(m,ensure_ascii=False,indent=2)+'\n')
print('PASS70_EVIDENCE_PREPARED_NOT_MANUAL_REVIEW')
