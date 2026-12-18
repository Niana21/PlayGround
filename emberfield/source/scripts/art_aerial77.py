#!/usr/bin/env python3
"""Original two-frame16x24 aerial bank from our own hero57 pixels; no imported art."""
from pathlib import Path
from PIL import Image,ImageDraw
import hashlib,sys
R=Path(__file__).resolve().parents[1]
raw=(R/'assets/cave/hero57.rgba').read_bytes();base=Image.frombytes('RGBA',(16,24),raw[:1536]);out=[]
for pose in ['rise','fall']:
 im=base.copy();d=ImageDraw.Draw(im);d.rectangle((3,17,12,23),fill=(0,0,0,0))
 if pose=='rise':
  d.line([(6,17),(5,19),(3,19)],fill=(66,107,110,255),width=2);d.line([(9,17),(11,19),(12,18)],fill=(96,133,125,255),width=2)
 else:
  d.line([(6,17),(5,21),(4,23)],fill=(66,107,110,255),width=2);d.line([(9,17),(10,21),(12,22)],fill=(96,133,125,255),width=2);d.line([(3,14),(1,11)],fill=(51,84,88,255),width=2)
 out.append(im.tobytes())
b=b''.join(out);p=R/'assets/cave/aerial77.rgba'
if '--check'in sys.argv:assert p.read_bytes()==b
else:p.write_bytes(b)
print('Original aerial bank',len(b),hashlib.sha256(b).hexdigest())
