"""Eight authored 16px tile grammars; 256px seamless periodic macro structure.
No gradients, blurred/noise overlays or arbitrary stretched patches.
Textures are decorative only: traversable seams/water/lava aren't collision walls.
"""
from PIL import Image,ImageDraw
import random,math
# shadow, base, cluster, edge, highlight, accent, path
PALETTES=[
 ['#0d1821','#162a2c','#23403a','#355849','#52765b','#75bfa0','#3e4140'],
 ['#302b29','#5a4732','#70583c','#8a704b','#b39a69','#edcb85','#8d7750'],
 ['#101c32','#20334a','#2a485e','#3d6679','#7ca0b0','#a2e8ed','#416278'],
 ['#20142b','#372239','#4e3049','#693b5b','#93526f','#e68db4','#51404f'],
 ['#171725','#292736','#3a3545','#514859','#736477','#bfa0ab','#4a414f'],
 ['#0b202a','#16343e','#20505a','#34707a','#63979b','#8ee9d5','#365860'],
 ['#20151e','#38232a','#513039','#6f4344','#976052','#ffb46d','#5b4041'],
 ['#121b30','#243048','#34435f','#4b5b76','#7386a5','#bdb4f0','#45536c'],
]
def make_terrain(b):
 shadow,base,mid,edge,hi,accent,path=PALETTES[b]
 im=Image.new('RGBA',(256,256),base);d=ImageDraw.Draw(im);rng=random.Random(6100+b)
 if b==0:
  # Uneven leafy moss islands and branching root fibres, not rows of pebbles.
  for gy in range(0,256,32):
   for gx in range(0,256,32):
    if rng.random()<.25:continue
    x=gx+rng.randrange(2,12);y=gy+rng.randrange(2,15)
    d.polygon([(x,y+4),(x+5,y+4),(x+5,y),(x+15,y),(x+15,y+3),(x+23,y+3),(x+23,y+11),(x+17,y+11),(x+17,y+16),(x+4,y+16),(x+4,y+12),(x,y+12)],fill=mid)
    for xx,yy in [(x+5,y+4),(x+15,y+7),(x+7,y+11)]:d.line((xx,yy,xx+4,yy),fill=edge)
    if rng.random()<.3:d.line((x+1,y+24,x+9,y+20,x+20,y+23),fill=shadow)
 elif b==1:
  # Wind-carved horizontal dune contour bands and sparse angular shale.
  for y in range(0,256,32):
   points=[(x,y+round(3*math.sin((x+y)*math.tau/64))) for x in range(-8,265,4)]
   d.line(points,fill=mid,width=2);d.line([(x,yy+3) for x,yy in points],fill=edge)
  for n in range(28):
   x=rng.randrange(250);y=rng.randrange(250);d.polygon([(x,y),(x+5,y-2),(x+9,y+3),(x+3,y+5)],fill=shadow);d.line((x+1,y,x+5,y-1),fill=hi)
 elif b==2:
  # Broad interlocking frozen lake plates with snow banks, not tiled bathroom slabs.
  for y in range(-16,256,64):
   for x in range(-16,256,64):
    d.polygon([(x+2,y+4),(x+42,y+1),(x+63,y+22),(x+57,y+59),(x+20,y+64),(x+1,y+42)],fill=mid if (x+y)//64%3 else path)
    d.line((x+4,y+6,x+41,y+4,x+59,y+23),fill=edge,width=2)
    d.line((x+18,y+64,x+25,y+44,x+43,y+34,x+40,y+18),fill=base,width=2)
    if rng.random()<.4:
     d.polygon([(x+5,y+9),(x+28,y+6),(x+26,y+12),(x+16,y+19),(x+4,y+19)],fill=hi)
 elif b==3:
  # Silt footprints, pooled mud and scattered reeds, never stone cobbles.
  for n in range(42):
   x=rng.randrange(250);y=rng.randrange(250);d.polygon([(x,y+3),(x+8,y),(x+17,y+4),(x+14,y+10),(x+2,y+11)],fill=shadow if n%2 else mid)
   d.line((x+4,y+7,x+11,y+7),fill=edge)
   if n%3==0:d.line((x+8,y+2,x+6,y-5),fill=edge);d.line((x+10,y+2,x+13,y-3),fill=hi)
 elif b==4:
  # Broken flagstone floors with dark grout and chipped orthogonal corners.
  for y in range(0,256,32):
   for x in range(0,256,32):
    d.rectangle((x+1,y+1,x+30,y+30),fill=mid if rng.random()<.45 else path)
    d.line((x+3,y+2,x+27,y+2),fill=edge);d.line((x+2,y+3,x+2,y+24),fill=edge)
    d.rectangle((x+1,y+1,x+3,y+3),fill=base);d.line((x+29,y+8,x+24,y+13,x+26,y+17),fill=base)
    if rng.random()<.2:d.rectangle((x+8,y+23,x+16,y+24),fill=shadow)
 elif b==5:
  # Low, asymmetric mineral shelves and small sea-grass clusters.
  for n in range(42):
   x=rng.randrange(250);y=rng.randrange(250)
   d.polygon([(x,y+5),(x+6,y),(x+17,y+2),(x+20,y+8),(x+8,y+13),(x+1,y+10)],fill=mid)
   d.line((x+6,y+1,x+15,y+3),fill=edge)
   if n%3==0:
    for dx in [2,5,9]:d.line((x+dx,y+12,x+dx+2,y+7),fill=edge)
 elif b==6:
  # Interlocked basalt polygons with cooled dark seams (active lava is stage.rs).
  for y in range(0,256,32):
   for x in range(0,256,32):
    d.polygon([(x+2,y+1),(x+25,y+1),(x+31,y+10),(x+29,y+27),(x+10,y+30),(x+1,y+20)],fill=mid if rng.random()<.5 else path)
    d.line((x+3,y+3,x+23,y+3,x+28,y+10),fill=edge);d.line((x+3,y+20,x+11,y+28,x+27,y+25),fill=shadow)
    if rng.random()<.15:d.point((x+18,y+15),fill=hi)
 else:
  # Recessed tiles and orthogonal conductor inlays.
  for y in range(0,256,32):
   for x in range(0,256,32):
    d.rectangle((x+1,y+1,x+30,y+30),fill=mid if (x+y)//32%2 else base)
    d.line((x+2,y+29,x+29,y+29,x+29,y+2),fill=shadow)
    if (x//32+y//32)%4==0:d.line((x+4,y+11,x+11,y+11,x+11,y+22,x+24,y+22),fill=edge,width=2);d.rectangle((x+21,y+19,x+24,y+22),outline=hi)
 # Large low-contrast material motifs interrupt the tiny repeated tile rhythm.
 # Draw wrapped copies, keeping features periodic and on integer logical pixels.
 for q in range(7):
  x=(q*71+b*37)%256;y=(q*113+b*53)%256
  for dx in [-256,0,256]:
   for dy in [-256,0,256]:
    xx=x+dx;yy=y+dy
    if b==0:
     d.line((xx-20,yy+12,xx-8,yy+5,xx,yy+7,xx+9,yy-2,xx+24,yy-5),fill=edge,width=2)
     d.line((xx-8,yy+5,xx-12,yy-5,xx-8,yy-10),fill=mid,width=2)
    elif b==1:
     d.line((xx-22,yy+4,xx-10,yy,xx+8,yy+2,xx+22,yy-3),fill=mid,width=3)
     d.line((xx-20,yy+8,xx-7,yy+5,xx+11,yy+7),fill=edge)
    elif b==2:
     d.polygon([(xx-16,yy-6),(xx+8,yy-10),(xx+22,yy-4),(xx+11,yy+3),(xx-19,yy+5)],fill=edge)
     d.line((xx-14,yy-5,xx+7,yy-7,xx+17,yy-4),fill=hi)
    elif b==3:
     d.arc((xx-24,yy-9,xx+24,yy+9),10,170,fill=edge,width=2)
     d.arc((xx-17,yy-5,xx+17,yy+6),10,160,fill=mid,width=2)
    elif b==4:
     d.line((xx-12,yy-20,xx-5,yy-8,xx-8,yy,xx+3,yy+12,xx-1,yy+21),fill=shadow,width=2)
     d.line((xx-6,yy,xx+7,yy-3,xx+13,yy+1),fill=base,width=2)
    elif b==5:
     for n in range(4):d.arc((xx-18+n*4,yy-13+n*2,xx+18-n*4,yy+13-n*2),10,170,fill=edge,width=2)
    elif b==6:
     d.polygon([(xx-18,yy),(xx-8,yy-12),(xx+14,yy-7),(xx+20,yy+5),(xx+6,yy+13),(xx-14,yy+9)],fill=base)
     d.line((xx-16,yy,xx-7,yy-9,xx+12,yy-5),fill=edge,width=2)
    else:
     d.rectangle((xx-20,yy-12,xx+20,yy+12),fill=base,outline=edge)
     for lx,ly in [(-16,-8),(15,-8),(-16,8),(15,8)]:d.rectangle((xx+lx,yy+ly,xx+lx+1,yy+ly+1),fill=mid)
     d.line((xx-9,yy-2,xx+9,yy-2,xx+9,yy+5,xx-4,yy+5),fill=shadow,width=2)
 return im
