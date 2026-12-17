#!/usr/bin/env python3
from pathlib import Path
from PIL import Image
import json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v29'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
pins=json.loads((A/'compiled-inputs.json').read_text())
for n,h in pins.items():assert sha(R/n)==h,n
binary=sha(Path('/var/tmp/ember-v27-target/debug/emberfield'));pin=sha(A/'compiled-inputs.json');rows=[];grid=[];excluded=[]
for folder,want in [('v0.29-pixel',8),('v0.29',32),('v0.29-resonance',56),('v0.29-motion',24),('v0.29-stress',12),('v0.29-ui',12)]:
 d=R/'reports'/folder;m=json.loads((d/'runtime-checks.json').read_text());assert len(m['checked'])==want and m['binary_sha256']==binary and m['compiled_inputs_sha256']==pin,folder
 for row in m['checked']:
  row=row.copy();p=d/row['file'];assert sha(p)==row['sha256'],p
  row['file']=str(p.relative_to(R));im=Image.open(p).convert('RGB');assert list(im.size)==row['size'];rows.append(row)
  if im.size!=(1280,720) or folder=='v0.29-ui' or row.get('mode') in ['choices','build']:continue
  hud=im.crop((40,105,290,135)).tobytes();playing=sum(hud[i:i+3]==bytes((191,51,82)) for i in range(0,len(hud),3))>200
  if not playing:
   assert folder=='v0.29-stress',('Unexpected non-playing capture',row['file'])
   excluded.append(dict(file=row['file'],reason='No health HUD; genuine level-choice UI requires manual confirmation. Native UI is not a world-grid raster.'));continue
  crop=im.crop((320,160,960,560));ok=crop.tobytes()==crop.resize((320,200),Image.Resampling.NEAREST).resize(crop.size,Image.Resampling.NEAREST).tobytes()
  grid.append(dict(file=row['file'],native_2_by_2_world_crop_exact=ok));assert ok,row['file']
assert len(rows)==len({r['file'] for r in rows})==144
(A/'frame-verification.json').write_text(json.dumps(dict(binary_sha256=binary,pin_sha256=pin,checked=rows,native_grid_crop_bounds=[320,160,960,560],native_grid_crops=grid,native_grid_excluded=excluded,manual_review_required=True),indent=2)+'\n')
print('PASS144hash-bound real frames;',len(grid),'exact2x2world crops;',len(excluded),'native-choice exclusions;manual review still required')
