#!/usr/bin/env python3
"""Original native-pixel cave construction. Fixed palettes/shapes, no borrowed art."""
from pathlib import Path
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1];O=R/'assets/cave';O.mkdir(parents=True,exist_ok=True)
# Keep the12 authored poses, add6 distinct airborne/tucked-leg poses.
old=Image.open(O/'hero.png').convert('RGBA');frames=[old.crop((i*16,0,i*16+16,24)) for i in range(12)]
for f in range(6):
 im=frames[f].copy();d=ImageDraw.Draw(im);d.rectangle((0,16,15,23),fill=(0,0,0,0))
 d.polygon([(3,12),(7,13),(10,12),(11,16),(13,18),(9,17),(7,19),(5,17),(1,18),(3,15)],fill='#172b36')
 d.line((4,13,5,15,3,17),fill='#617b77');d.line((8,14,9,16,11,17),fill='#3a5156')
 # Tucked boots pump through six visibly different native-pixel offsets.
 toe=[8,9,10,11,10,9][f];height=[21,20,19,19,20,21][f]
 d.line((5,17,6,19,toe,height,toe+2,height),fill='#111d2b',width=2)
 d.line((6,17,7,19,toe,height-1),fill='#819486');d.point((toe+1,height),fill='#617b77')
 d.line((8,17,10,18,13,17+(f%2)),fill='#111d2b',width=2);d.point((11,17+(f%2)),fill='#617b77')
 tail=[0,1,2,3,2,1][f]
 d.line((3,14,2,16,tail,18),fill='#3a5156');d.point((tail,18),fill='#617b77')
 if f%3==1:d.point((1,17),fill='#819486')
 frames.append(im)
(O/'hero33.rgba').write_bytes(b''.join(im.tobytes() for im in frames));sheet=Image.new('RGBA',(16*18,24))
for i,im in enumerate(frames):sheet.paste(im,(i*16,0))
sheet.save(O/'hero33.png')
# Fine skeletal finger supports and negative-space membranes on flying enemies.
foes=[]
for k in range(2):
 for f in range(6):
  im=Image.new('RGBA',(16,16));d=ImageDraw.Draw(im)
  if k==0:
   tip=[1,3,6,9,6,3][f]
   d.polygon([(7,7),(4,tip+1),(0,tip),(2,9),(1,12),(4,10),(6,12),(8,9)],fill='#222b3b')
   d.polygon([(9,7),(12,tip+1),(15,tip),(14,9),(15,12),(12,10),(10,12),(8,9)],fill='#303042')
   for a,b in [(0,6),(15,10)]:
    d.line((a,tip,b,8),fill='#77788b');d.line((a+1 if a==0 else a-1,tip+2,b,9),fill='#444354')
   d.polygon([(6,5),(7,3),(8,5),(10,4),(10,7),(11,9),(9,12),(7,12),(5,9)],fill='#443e51')
   d.line((7,7,7,10,8,11),fill='#737180');d.point((7,6),fill='#c9ba9a');d.point((9,6),fill='#c9ba9a')
  else:
   b=[0,-1,0,1,0,-1][f]
   d.polygon([(5,3+b),(8,1+b),(11,4+b),(11,8+b),(13,11),(10,11),(8,15),(7,11),(3,13),(5,8)],fill='#1e333c')
   d.polygon([(5,5+b),(7,3+b),(10,4+b),(10,7+b),(8,10+b),(6,8+b)],fill='#4e827d')
   d.line((6,4+b,8,2+b,10,4+b),fill='#a1bb9f');d.line((6,6+b,8,5+b,9,6+b),fill='#bdd1aa');d.point((8,7+b),fill='#142934')
   d.line((6,9,5,11,4,11),fill='#5b8d81');d.line((9,10,8,12,8,13),fill='#6c9e8c');d.point((11,10),fill='#91b29a')
  foes.append(im)
for f in range(6):
 im=foes[6+f].copy();d=ImageDraw.Draw(im);d.point((7,6),fill='#e4b37e');d.line((6,7,9,7),fill='#e4b37e');d.point((8,5),fill='#f2d5a0');foes.append(im)
(O/'foes33.rgba').write_bytes(b''.join(im.tobytes() for im in foes));sheet=Image.new('RGBA',(16*6,48))
for i,im in enumerate(foes):sheet.paste(im,(i%6*16,i//6*16))
sheet.save(O/'foes33.png')
# Quiet parallax mural: broken mine vaults, sediment shelves, hand-built roots.
im=Image.new('RGB',(896,384),'#0d1c25');d=ImageDraw.Draw(im)
for x,y,w,h in [(0,74,170,130),(134,42,168,201),(294,102,193,192),(451,52,171,210),(622,124,188,239),(785,74,131,234)]:
 d.polygon([(x,y+26),(x+13,y+26),(x+13,y+13),(x+30,y+13),(x+30,y),(x+w-34,y),(x+w-34,y+12),(x+w-14,y+12),(x+w-14,y+27),(x+w,y+27),(x+w,y+h),(x,y+h)],fill='#172a31')
 for yy in range(y+8,y+h,13):
  d.line((x+8,yy,x+w-9,yy),fill='#14252d')
  for xx in range(x+5+(yy//13%2)*14,x+w-10,29):d.line((xx,yy,xx,yy+11),fill='#12232c')
 d.rectangle((x+19,y+35,x+w-22,y+h),fill='#0b1a24')
 d.line((x+18,y+40,x+18,y+h),fill='#1a2d33');d.line((x+w-21,y+40,x+w-21,y+h),fill='#172930')
 for s in range(4):d.line((x+30+s*4,y+27-s*4,x+w-34-s*4,y+27-s*4),fill='#1b2e34')
for x,y in [(33,92),(155,135),(267,80),(390,170),(541,128),(680,216),(826,126)]:
 # Braced timber with knuckles, iron bands and angled braces, all stepped pixels.
 d.rectangle((x,y,x+4,y+95),fill='#273236');d.line((x+1,y,x+1,y+93),fill='#303d3c')
 d.rectangle((x-12,y-3,x+43,y+1),fill='#263437');d.line((x-11,y-3,x+43,y-3),fill='#34413d')
 d.line((x+4,y+23,x+26,y+1),fill='#2d3939',width=3)
 for yy in [y+18,y+53,y+85]:d.line((x,yy,x+4,yy),fill='#131f29');d.point((x+2,yy+1),fill='#526057')
for x,y in [(20,25),(96,61),(210,30),(360,80),(488,33),(604,92),(752,75),(860,50)]:
 d.line((x,y,x+3,y+15,x-2,y+27,x+4,y+38,x+2,y+52),fill='#263934',width=2)
 d.line((x+2,y+17,x+12,y+23,x+15,y+35),fill='#21332f');d.line((x,y+30,x-9,y+38),fill='#263832')
 for xx,yy in [(x+3,y+16),(x+12,y+23),(x-8,y+38)]:d.line((xx,yy,xx+3,yy),fill='#435542')
for base,yy in [(0,205),(180,275),(378,320),(630,365)]:
 d.polygon([(base,yy),(base+21,yy-3),(base+21,yy-5),(base+52,yy-5),(base+52,yy-8),(base+81,yy-8),(base+81,yy-5),(base+144,yy-5),(base+144,yy),(base+180,yy),(base+180,yy+35),(base,yy+35)],fill='#1b2b30')
 d.line((base+24,yy-5,base+51,yy-5),fill='#2d3c39');d.line((base+84,yy-4,base+126,yy-4),fill='#283b36')
im.save(O/'vault33.png');(O/'vault33.rgb').write_bytes(im.tobytes())
#8 small hand-laid stone/soil patterns. Palette indices, not random pixel noise.
patterns=[
['2222222222222222','2333332222222222','2344433322222222','2233333322211112','2222222222212112','2222222211112222','2221111111222222','2221222222222332','2222222222233432','2222222222233332','2233322222222222','2334332222222222','2233322222111222','2222222211121222','2222211112222222','2222222222222222'],
['2222222222222222','2222223333322222','2222334444322222','2222333333322222','2222222222222222','2211112222222222','2222211112222222','2222222211122222','2222222222122222','2223332222222222','2234433222222222','2233333222222222','2222222211112222','2222222112221222','2222221222222222','2222222222222222']]
raw=bytearray()
for k in range(8):
 for y in range(16):
  for x in range(16):
   # Mirror authored clusters, different aligned sediment orientations.
   xx=15-x if k&2 else x;yy=15-y if k&4 else y
   raw.append(int(patterns[k&1][yy][xx]))
(O/'stone33.idx').write_bytes(raw)
print('Original v33 assets:18hero+18foe frames,896x384 authored vault,8stone patterns')
