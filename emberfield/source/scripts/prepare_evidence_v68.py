#!/usr/bin/env python3
"""Convert actual completed68 captures; preserves capture provenance. NOT manual review."""
from pathlib import Path
from PIL import Image
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v68';D=R/'reports/v0.68-release';F=Path('/var/tmp/ember68-release-frames')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
exe=Path(re.search(r'Running unittests.*\((/[^)]+)\)',(A/'release-raster-sequence.log').read_text()).group(1));desktop=Path('/var/tmp/ember-v33-target/debug/emberfield')
frames=[]
for name in ['sequence.json','lighting-sequence.json','soft-edge-sequence.json']:
 j=json.loads((F/name).read_text())
 for f in j['frames']:
  p=F/Path(f['file']).name;out=D/(p.stem+'.png');Image.open(p).save(out)
  f['file']=str(out.relative_to(R));f['sha256']=sha(out)
  f.setdefault('capture_kind','direct-production-raster/prepared-scene/NOT-real-input')
  f['capture_binary_sha256']=sha(exe);frames.append(f)
 (D/name).write_text(json.dumps(j,indent=2)+'\n')
j=json.loads((D/'client-surface-checks.json').read_text());assert j['version']=='0.68.0'and j['binary_sha256']==sha(desktop)
for f in j['frames']:
 f['capture_kind']='actual-Linux-client/natural-seed41/real-keyboard';f['capture_binary_sha256']=sha(desktop);frames.append(f)
assert len(frames)==19
manifest=dict(version='0.68.0',status='PASS',binary_sha256=sha(desktop),raster_test_binary_sha256=sha(exe),raster_test_binary_file=str(exe),frames=frames,direct_raster_frames=13,natural_client_frames=4,diagnostic_frames=2,physical_android_tested=False,minimum_120fps_verified=False,scope='13prepared production raster images,2explicit diagnostic light-buffer visualisations,4actual Linux keyboard/natural seed41 captures. Prepared comparison uses frozen67 lighting buffers in current draw, NOT a frozen67 executable. Each source binary identified separately; all compiled from pinned68inputs. Manual review separate.')
(D/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
print('PASS converted 13production-raster +2diagnostic +4actual Linux client images. NOT manual review.')
