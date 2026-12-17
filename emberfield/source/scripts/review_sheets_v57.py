#!/usr/bin/env python3
"""Contact sheets for human inspection only; not retouched client evidence."""
from pathlib import Path
from PIL import Image,ImageDraw
import json
R=Path(__file__).resolve().parents[1];D=R/'reports/v0.57-visuals';O=R.parent/'.cache/ember57-review';O.mkdir(parents=True,exist_ok=True)
def sheet(ims,names,out):
 for off in range(0,len(ims),6):
  group=ims[off:off+6];im=Image.new('RGB',(1536,456*((len(group)+1)//2)),(13,19,25));draw=ImageDraw.Draw(im)
  for k,src in enumerate(group):
   src=src.copy();src.thumbnail((768,432));x=k%2*768;y=k//2*456;im.paste(src,(x,y));draw.text((x+10,y+436),names[off+k],fill='white')
  im.save(O/f'{out}-{off//6}.jpg',quality=94)
for p in sorted(D.glob('*checks.json')):
 j=json.loads(p.read_text());rows=j.get('frames',[])
 sheet([Image.open(R/r['file']).convert('RGB')for r in rows],[Path(r['file']).stem for r in rows],p.stem)
 for row in j.get('animations',[]):
  src=Image.open(R/row['file']);ims=[];names=[]
  for i in range(src.n_frames):
   src.seek(i);ims.append(src.convert('RGB'));names.append(f'{Path(row["file"]).stem} encodedframe{i}')
  sheet(ims,names,Path(row['file']).stem)
print('Review sheets:',O)
