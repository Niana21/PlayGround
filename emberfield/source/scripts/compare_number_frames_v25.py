#!/usr/bin/env python3
"""Compare matching prepared0.24/0.25crowded windows; not an FPS or OCR metric."""
from pathlib import Path
from PIL import Image,ImageChops
import json,hashlib
R=Path(__file__).resolve().parents[1];records=[]
for lang in ['ru','en']:
 for width in [1280,960]:
  name=f'feedback-crowded-{lang}-{width}.png';before=R/'reports/v0.24'/name;after=R/'reports/v0.25'/name
  a=Image.open(before).convert('RGB');b=Image.open(after).convert('RGB');assert a.size==b.size
  w,h=a.size;box=(int(w*.3),int(h*.25),int(w*.7),int(h*.75))
  def magenta(im):
   pixels=im.crop(box).tobytes()
   return sum(r>120 and blue>100 and r>g+35 and blue>g+25 for r,g,blue in zip(pixels[0::3],pixels[1::3],pixels[2::3]))
  old=magenta(a);new=magenta(b);assert old>0 and new<old,(name,old,new)
  records.append(dict(file=name,size=list(a.size),before_sha256=hashlib.sha256(before.read_bytes()).hexdigest(),after_sha256=hashlib.sha256(after.read_bytes()).hexdigest(),roi=list(box),before_magenta_like_pixels=old,after_magenta_like_pixels=new,reduction_percent=round((old-new)/old*100,1),changed_bbox=ImageChops.difference(a,b).getbbox()))
(R/'artifacts/v25/frame-comparison.json').write_text(json.dumps(dict(meaning='Bright magenta-like pixel count in the matched central ROI. A visual clutter proxy only: not number OCR, glyph bounds proof, natural combat, general accessibility or performance measurement.',checked=records),indent=2)+'\n')
print('PASS4matched prepared crowded frames contain less critical-label ink; inspect final images')
