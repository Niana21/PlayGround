#!/usr/bin/env python3
"""Original side-view silhouettes: no extracted or rescaled top-down sprites."""
from PIL import Image,ImageDraw
from pathlib import Path
R=Path(__file__).resolve().parents[1];out=R/'assets/cave';out.mkdir(exist_ok=True)
frames=[]
for f in range(12):
 im=Image.new('RGBA',(16,24));d=ImageDraw.Draw(im)
 ink='#111d2b';deep='#21353f';shade='#3a5156';mid='#617b77';hi='#9aab94';gold='#b09b70';skin='#c7b18c'
 stride=[-2,-1,0,2,1,0][f%6] if f<6 else 0;bob=[0,-1,0,0,-1,0][f%6] if f<6 else [0,0,-1,0,0,0][f%6]
 # Ground contact stable while cloak/head rise; leg negative space stays clear.
 for x,s,near in [(9,-stride,False),(5,stride,True)]:
  d.polygon([(x-1,16),(x+1,16),(x+s+1,21),(x+s+2,22),(x+s-2,22),(x+s-1,20)],fill=ink)
  d.line((x,17,x+s,21),fill=shade if near else deep);d.line((x+s-1,21,x+s+1,21),fill=mid if near else shade)
 def poly(pts,c):d.polygon([(x,y+bob) for x,y in pts],fill=c)
 def line(pts,c):d.line([(x,y+bob) for x,y in pts],fill=c)
 poly([(5,8),(9,8),(11,13),(10,17),(12,19),(7,18),(4,20),(1,18),(3,14),(2,11)],ink)
 poly([(4,10),(7,9),(8,13),(6,17),(3,18),(2,17),(4,13)],shade)
 poly([(7,10),(9,10),(10,13),(9,17),(7,18),(6,16)],deep)
 line([(4,12),(5,13),(4,16)],mid);line([(4,18),(5,17)],hi)
 poly([(3,7),(4,3),(7,1),(10,2),(12,5),(12,8),(9,11),(5,10),(2,8)],ink)
 poly([(4,6),(5,3),(8,2),(10,3),(7,4),(6,8),(4,8)],shade)
 line([(5,4),(7,2),(9,2)],mid)
 poly([(8,5),(11,5),(12,7),(10,9),(8,8)],deep)
 line([(9,5),(10,5),(10,6),(11,7)],skin);line([(9,7),(9,7)],ink)
 line([(6,10),(8,13),(9,16)],gold);line([(4,16),(9,16)],gold)
 poly([(9,10),(11,11),(11,13),(13,14),(12,15),(9,14),(8,12)],shade)
 line([(10,11),(10,12),(12,14)],mid);line([(12,14),(13,14)],skin)
 line([(4,11),(3,14),(4,16)],deep)
 frames.append(im)
raw=b''.join(x.tobytes() for x in frames);(out/'hero.rgba').write_bytes(raw)
sheet=Image.new('RGBA',(16*12,24))
for i,im in enumerate(frames):sheet.paste(im,(i*16,0))
sheet.save(out/'hero.png')
foes=[]
for kind in range(2):
 for f in range(6):
  im=Image.new('RGBA',(16,16));d=ImageDraw.Draw(im)
  if kind==0:
   wing=[2,4,7,9,7,4][f];d.polygon([(7,7),(4,wing),(0,wing-1),(2,12),(5,10),(7,12)],fill='#27313f');d.polygon([(9,7),(12,wing),(15,wing-1),(14,12),(11,10),(9,12)],fill='#27313f')
   d.line((1,wing+1,5,8,6,10),fill='#6a6b80');d.line((14,wing+1,11,8,10,10),fill='#85808d');d.polygon([(7,5),(9,5),(11,10),(9,13),(7,12),(5,9)],fill='#403d54');d.point((8,7),fill='#c2b596')
  else:
   b=[0,-1,0,1,0,-1][f];d.polygon([(5,4+b),(8,2+b),(11,5+b),(10,9+b),(12,12),(9,11),(7,15),(7,11),(4,12),(5,8+b)],fill='#293c42');d.polygon([(6,5+b),(8,3+b),(10,5+b),(9,8+b),(6,8+b)],fill='#92b5a0');d.line((6,9+b,7,11,6,13),fill='#547e77');d.point((9,6+b),fill='#22343c')
  foes.append(im)
(out/'foes.rgba').write_bytes(b''.join(x.tobytes() for x in foes))
sheet=Image.new('RGBA',(16*6,32))
for i,im in enumerate(foes):sheet.paste(im,(i%6*16,i//6*16))
sheet.save(out/'foes.png')
print('Original side-view art:12hero+12enemy frames; native16pxcanvas; no old top-down sprite edits')
