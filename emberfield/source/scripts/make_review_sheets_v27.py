#!/usr/bin/env python3
from pathlib import Path
from PIL import Image,ImageDraw
import json,hashlib
R=Path(__file__).resolve().parents[1]
for directory,label in [('reports/v0.27','materials'),('reports/v0.27-resonance','resonance'),('reports/v0.27-feedback','feedback'),('reports/v0.27-motion','motion')]:
 records=json.loads((R/directory/'runtime-checks.json').read_text())['checked']
 for lang in ['ru','en']:
  subset=[x for x in records if x['language']==lang]
  for start in range(0,len(subset),8):
   page=Image.new('RGB',(1280,416),'#18202a');d=ImageDraw.Draw(page)
   for i,x in enumerate(subset[start:start+8]):
    p=R/directory/x['file'];assert hashlib.sha256(p.read_bytes()).hexdigest()==x['sha256']
    im=Image.open(p).convert('RGB').resize((320,180),Image.Resampling.NEAREST);xx=i%4*320;yy=i//4*208
    page.paste(im,(xx,yy+28));d.text((xx+3,yy+8),x['file'],fill='#e1d4c4')
   dest=Path(f'/var/tmp/ember-v27-{label}-{lang}-{start//8}.jpg');page.save(dest,quality=93);print(dest)
