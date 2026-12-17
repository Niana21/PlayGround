#!/usr/bin/env python3
from pathlib import Path
from PIL import Image,ImageDraw
import json,hashlib
R=Path(__file__).resolve().parents[1];sheets=[]
for directory,label in [('reports/v0.31-pixel','pixel'),('reports/v0.31','materials'),('reports/v0.31-resonance','resonance'),('reports/v0.31-motion','motion'),('reports/v0.31-stress','stress'),('reports/v0.31-ui','ui')]:
 manifest=R/directory/'runtime-checks.json'
 if not manifest.exists():continue
 records=json.loads(manifest.read_text())['checked']
 for lang in ['ru','en']:
  subset=[x for x in records if x['language']==lang]
  for start in range(0,len(subset),8):
   page=Image.new('RGB',(1280,416),'#18202a');d=ImageDraw.Draw(page);keys=[]
   for i,x in enumerate(subset[start:start+8]):
    p=R/directory/x['file'];assert hashlib.sha256(p.read_bytes()).hexdigest()==x['sha256']
    im=Image.open(p).convert('RGB').resize((320,180),Image.Resampling.NEAREST);xx=i%4*320;yy=i//4*208
    page.paste(im,(xx,yy+28));d.text((xx+3,yy+8),x['file'],fill='#e1d4c4');keys.append(str(p.relative_to(R)))
   dest=Path(f'/var/tmp/ember-v31-{label}-{lang}-{start//8}.png');page.save(dest);print(dest)
   sheets.append(dict(file=str(dest),sha256=hashlib.sha256(dest.read_bytes()).hexdigest(),frames=keys))
(R/'artifacts/v31/runtime-sheet-map.json').write_text(json.dumps(sheets,indent=2)+'\n')
