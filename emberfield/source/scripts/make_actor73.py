#!/usr/bin/env python3
"""Own Emberfield hero57 art -> action-specific pixel poses. No Noita art inputs."""
from pathlib import Path
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1]
b=(R/'assets/cave/hero57.rgba').read_bytes()
base=Image.frombytes('RGBA',(16,24),b[6*1536:7*1536]);frames=[]
for kind in ['fly','swim','land','hurt','cast','dead']:
 for phase in range(4):
  src=base.copy();out=Image.new('RGBA',(16,24));d=ImageDraw.Draw(out)
  if kind=='fly':
   out.alpha_composite(src,(0,-phase%2));d=ImageDraw.Draw(out)
   d.line((4,17,2+(phase%2),20),fill=(77,90,83,255));d.line((10,17,12,19+(phase%2)),fill=(139,135,98,255))
  elif kind=='swim':
   small=src.resize((17,15),Image.Resampling.NEAREST).rotate(-12+(phase-1)*3,Image.Resampling.NEAREST,expand=False)
   out.alpha_composite(small,(-1,5));d=ImageDraw.Draw(out);d.line((2,15,phase%2,17),fill=(128,134,99,255));d.line((12,14,15,12+phase%2),fill=(173,161,110,255))
  elif kind=='land':
   h=20+min(phase,3);out.alpha_composite(src.resize((16,h),Image.Resampling.NEAREST),(0,24-h))
  elif kind=='hurt':
   out.alpha_composite(src.rotate(6-phase*3,Image.Resampling.NEAREST,expand=False),(0,0));d=ImageDraw.Draw(out);d.line((3,10,1,12+phase%2),fill=(176,146,108,255))
  elif kind=='cast':
   out.alpha_composite(src,(0,0));d=ImageDraw.Draw(out);d.line((9,12,13-min(phase,2),12),fill=(190,170,120,255));d.point((11,11),fill=(211,189,137,255))
  else:
   out.alpha_composite(src.resize((19,12),Image.Resampling.NEAREST).rotate(-10,Image.Resampling.NEAREST),(-2,12))
  frames.append(out.tobytes())
(R/'assets/cave/hero73.rgba').write_bytes(b''.join(frames))
assert len(frames)==24
print('OWN_ACTION_POSES',len(frames))
