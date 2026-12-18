"""Original connected environment tiles and individually authored prop silhouettes.
One5MiB page; bounded palette, integer pixels, no external/extracted assets.
Connection bits L/R/world-bottom/world-top; image Y is inverted relative to world.
"""
from PIL import Image, ImageDraw
from stage_art import COLORS
import random

def pixel(im):
 im=im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST).resize(im.size,Image.Resampling.NEAREST)
 im.putalpha(im.getchannel('A').point(lambda a:0 if a<32 else 85 if a<128 else 170 if a<213 else 255))
 return im

def wall(b,mask):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,64),dark);d=ImageDraw.Draw(im)
 if b==0:
  # Interwoven trunks under dense angular foliage, not a mossy brick recolour.
  for x in range(-4,64,16):
   d.polygon([(x,64),(x+2,6),(x+8,0),(x+13,2),(x+11,40),(x+16,64)],fill='#29362c')
   d.line((x+6,4,x+5,34,x+9,61),fill='#675340',width=4)
   d.line((x+9,8,x+8,35,x+12,56),fill='#9a8056',width=2)
  for x,y in [(2,8),(26,0),(44,13),(6,36),(35,37),(57,42)]:
   d.polygon([(x-9,y),(x+3,y-6),(x+17,y+2),(x+12,y+12),(x-7,y+16)],fill=mid)
   d.line((x-6,y+4,x+2,y,x+12,y+5),fill=hi,width=2)
 elif b==1:
  # Cut sandstone with narrow blue-glazed joints and broken reliefs.
  for row in range(4):
   y=row*16
   for x in range(-16 if row%2 else 0,64,32):
    d.rectangle((x+1,y+1,x+30,y+14),fill=mid);d.line((x+2,y+2,x+28,y+2),fill=hi,width=2)
    d.line((x+3,y+4,x+3,y+11),fill='#c0a17a',width=2)
    d.line((x+22,y+7,x+18,y+9,x+21,y+13),fill=dark,width=2)
  d.line((30,1,30,62),fill='#517d7d',width=2)
 elif b==2:
  # Continuous glacial scarp: large facets and a vertically banded face.
  d.polygon([(0,0),(64,0),(64,32),(52,42),(42,31),(29,44),(16,34),(0,43)],fill=mid)
  for x in range(0,64,16):
   d.polygon([(x,0),(x+11,0),(x+16,26),(x+5,34)],fill=hi)
   d.line((x+5,4,x+9,22,x+5,31),fill='#c5eded',width=2)
   d.line((x+3,39,x+4,57),fill='#37566c',width=4)
 elif b==3:
  # Rare peat embankment; future-proof for authored mire walls.
  for y in range(4,64,12):
   d.line((0,y,16,y-2,37,y+2,63,y),fill=mid,width=6)
   d.line((2,y,14,y-2,29,y+1),fill=hi,width=2)
 elif b==4:
  # Ossuary architecture: rectangular loculi, pillars and inset skull niches.
  for y in range(0,64,24):
   for x in range(0,64,32):
    d.rectangle((x+1,y+1,x+30,y+22),fill=mid)
    d.rectangle((x+5,y+5,x+26,y+17),fill=dark)
    d.line((x+4,y+3,x+27,y+3),fill=hi,width=2)
    for xx in (x+10,x+21):
     d.rectangle((xx-3,y+8,xx+2,y+13),fill='#b7aa98')
     d.point((xx-2,y+9),fill=dark);d.point((xx+1,y+9),fill=dark)
  for x in (0,60):d.rectangle((x,0,x+3,63),fill='#716b71')
 elif b==5:
  for x in range(0,64,16):
   d.line((x,63,x+4,22,x+1,4),fill=mid,width=10);d.line((x,52,x+4,23),fill=hi,width=2)
 elif b==6:
  # Basalt organ-pipes, no constantly glowing fake hazardous ground.
  for x in range(-4,64,16):
   d.polygon([(x,8),(x+7,0),(x+15,7),(x+14,64),(x,64)],fill=mid)
   d.line((x+7,4,x+7,60),fill=hi,width=4)
   d.line((x+12,12,x+12,54),fill='#402c32',width=2)
 else:
  # Riveted retaining machinery and ceramic insulators, not crypt brickwork.
  for y in range(0,64,32):
   d.rectangle((2,y+2,61,y+29),fill=mid)
   d.line((4,y+4,58,y+4,58,y+25),fill=hi,width=2)
   for x in (6,54):d.rectangle((x,y+8,x+3,y+11),fill='#b5adb1')
   for x in range(18,46,6):d.rectangle((x,y+13,x+2,y+24),fill=dark)
 # Neighbours erase internal bevels. World-top is IMAGE-top.
 for bit,box,lip in [(1,(0,0,3,63),(4,0,5,63)),(2,(60,0,63,63),(58,0,59,63)),(4,(0,60,63,63),(0,57,63,58)),(8,(0,0,63,3),(0,4,63,5))]:
  if not mask&bit:
   d.rectangle(box,fill=dark)
   if b not in (0,2,6):d.rectangle(lip,fill=hi if bit in (1,8) else mid)
   # Broken pixel silhouettes soften exposed organic edges without lying about collision.
   if b in (0,2,6):
    for n in range(0,64,12):
     if bit in (1,2):d.rectangle((0 if bit==1 else 60,n,3 if bit==1 else 63,n+3),fill=mid)
     else:d.rectangle((n,0 if bit==8 else 60,n+3,3 if bit==8 else 63),fill=mid)
 return pixel(im)

def bank(b,mask):
 # Transparent irregular sediment/foam lip over animated water. Only exposed edges.
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
 for bit in (1,2,4,8):
  if mask&bit:continue
  for n in range(0,64,4):
   width=4+((n*7+b*3)%4)*2
   if bit==1:box=(0,n,width,n+3);lip=(width,n,width+1,n+3)
   elif bit==2:box=(63-width,n,63,n+3);lip=(61-width,n,62-width,n+3)
   elif bit==4:box=(n,63-width,n+3,63);lip=(n,61-width,n+3,62-width)
   else:box=(n,0,n+3,width);lip=(n,width,n+3,width+1)
   d.rectangle(box,fill=mid);d.rectangle(lip,fill=hi if b==2 else '#526c70' if b==5 else dark)
 return pixel(im)

def surface_tile(b,kind):
 from pixel_terrain import make_terrain
 im=make_terrain(b).crop((32,32,96,96));d=ImageDraw.Draw(im);dark,mid,hi,accent=COLORS[b]
 rng=random.Random(11000+b*17+kind)
 if kind==0:return pixel(im)
 if b==0:
  d.rectangle((0,0,63,63),fill='#343c31' if kind==1 else '#233a31')
  for n in range(18):
   x=rng.randrange(0,31)*2;y=rng.randrange(0,31)*2
   d.line((x,y,x+4,y),fill='#585541' if kind==1 else '#3d5640',width=2)
  if kind==3:
   for x,y in [(8,16),(38,4),(28,42)]:d.line((x,y,x+8,y+6,x+16,y+4),fill='#52674d',width=2)
 elif b==1:
  # Large worn slabs, not dozens of identical bright blue squares.
  d.rectangle((0,0,63,63),fill='#4e4232')
  d.rectangle((2,2,61,61),fill='#6c573f');d.line((4,3,59,3),fill='#927a54',width=2)
  d.line((3,4,3,56),fill='#80694b',width=2)
  if kind==3:
   d.polygon([(8,6),(35,2),(48,15),(44,43),(19,55),(8,36)],fill='#524632')
   d.line((33,4,29,18,37,32,31,49),fill='#302b29',width=2)
  else:
   d.polygon([(31,15),(47,31),(31,47),(15,31)],outline='#557571',width=2)
   d.polygon([(31,24),(38,31),(31,38),(24,31)],fill='#7d694a')
 elif b==2:
  d.rectangle((0,0,63,63),fill='#4d6b7a' if kind==3 else '#344f65')
  d.polygon([(0,0),(30,0),(20,12),(32,21),(20,36),(4,40),(0,54)],fill='#6e8c96')
  for x,y in [(8,10),(38,32),(18,52)]:d.line((x,y,x+10,y),fill='#9db7bb',width=2)
 elif b==3:
  d.rectangle((0,0,63,63),fill='#4c3643')
  for y in range(0,64,16):
   d.rectangle((1,y+2,62,y+12),fill='#634f4c');d.line((2,y+2,61,y+2),fill='#8b7760',width=2)
   d.line((12,y+7,36,y+7),fill='#3c303c',width=2)
   for x in (4,56):d.rectangle((x,y+5,x+1,y+6),fill='#b3a08a')
 elif b==4:
  if kind==1:
   d.rectangle((0,0,63,63),fill='#45303a');d.rectangle((0,6,63,57),fill='#6a4147')
   for y in (8,52):d.line((0,y,63,y),fill='#aa8860',width=2)
   d.polygon([(31,12),(41,31),(31,50),(21,31)],outline='#9c7662',width=2)
  else:
   d.rectangle((0,0,63,63),fill=dark)
   for y in range(0,64,32):
    for x in range(0,64,32):
     d.rectangle((x+1,y+1,x+30,y+30),fill=mid);d.line((x+3,y+2,x+27,y+2),fill='#706671',width=2)
     if kind==3:d.line((x+6,y+2,x+12,y+12,x+8,y+23),fill=dark,width=2)
 elif b==5:
  d.rectangle((0,0,63,63),fill='#284749')
  for y in range(0,64,16):
   d.rectangle((1,y+1,62,y+14),fill='#426365');d.line((2,y+2,59,y+2),fill='#71908a',width=2)
   d.line((20,y+2,20,y+13),fill='#20373b',width=2)
 elif b==6:
  d.rectangle((0,0,63,63),fill='#504039')
  for n in range(14):
   x=rng.randrange(30)*2;y=rng.randrange(30)*2
   d.polygon([(x,y),(x+7,y),(x+10,y+6),(x+2,y+8)],fill='#776252' if n%2 else '#392d2b')
 else:
  d.rectangle((0,0,63,63),fill='#293347')
  for x in range(0,64,16):
   d.rectangle((x+1,1,x+14,62),fill='#404d62');d.line((x+2,2,x+12,2),fill='#6d7a88',width=2)
  if kind==1:
   for x in (16,44):d.rectangle((x,0,x+3,63),fill='#a39369');d.line((x+1,0,x+1,63),fill='#d1bf8c',width=2)
  elif kind==3:
   for y in range(4,64,8):d.line((2,y,60,y),fill=dark,width=2)
 return pixel(im)

def landmark(b):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(128,128));d=ImageDraw.Draw(im)
 # Low-contrast, ground-level navigation medallion. Never covers actors.
 if b==0:
  for n in range(8):
   import math
   a=n*math.tau/8;x=64+round(math.cos(a)*43);y=64+round(math.sin(a)*43)
   d.line((64,64,x,y,x+6,y-4),fill='#334b39',width=8);d.line((64,64,x,y),fill='#647454',width=2)
  d.polygon([(64,35),(83,52),(77,78),(53,85),(43,61)],fill='#2c4436');d.line((52,58,64,46,75,56),fill='#849070',width=2)
 elif b==1:
  d.ellipse((8,8,119,119),fill='#443d32',outline='#9c8054',width=4)
  d.ellipse((18,18,109,109),outline='#637e73',width=4)
  for x,y in [(64,18),(110,64),(64,110),(18,64)]:d.line((64,64,x,y),fill='#a48a5e',width=4)
  d.polygon([(64,27),(73,62),(64,93),(55,66)],fill='#ac976c');d.ellipse((57,57,70,70),fill='#537a75')
 elif b==2:
  d.polygon([(6,68),(22,33),(61,14),(104,29),(121,69),(91,103),(36,112)],fill='#304c60',outline='#779b9e',width=2)
  d.line((28,60,43,46,58,49,70,64,87,68,100,58),fill='#b2c6b6',width=6)
  for x,y in [(40,49),(53,50),(66,62),(81,67)]:d.line((x,y,x-8,y+15),fill='#8da9a4',width=4)
  d.line((67,13,59,38,68,69,55,110),fill='#193b55',width=4)
 elif b==3:
  for x,y,r in [(42,45,24),(81,50,29),(64,84,20)]:
   d.ellipse((x-r,y-r//2,x+r,y+r//2),fill='#3a2739',outline='#765365',width=4)
   d.arc((x-r+7,y-r//2+4,x+r-7,y+r//2-2),15,170,fill='#9c6d7c',width=2)
  for x,y in [(30,30),(94,86),(37,90)]:d.line((x,y+14,x,y-7,x+5,y-11),fill='#856674',width=2)
 elif b==4:
  d.rectangle((7,7,120,120),fill='#302933',outline='#73615d',width=4)
  for x,y in [(10,10),(102,10),(10,102),(102,102)]:d.rectangle((x,y,x+15,y+15),outline='#9e8570',width=2)
  d.polygon([(64,22),(92,38),(92,70),(80,83),(80,99),(48,99),(48,83),(36,70),(36,38)],fill='#85796d')
  d.rectangle((44,49,56,61),fill='#3a3039');d.rectangle((72,49,84,61),fill='#3a3039');d.polygon([(64,64),(70,75),(58,75)],fill='#3a3039')
  for x in range(52,80,8):d.line((x,86,x,96),fill='#3a3039',width=2)
 elif b==5:
  d.ellipse((10,10,117,117),outline='#527977',width=4)
  for x,y in [(64,18),(111,64),(64,110),(17,64)]:d.line((64,64,x,y),fill='#6a8d85',width=4)
  d.polygon([(29,70),(37,42),(64,29),(92,42),(99,70),(64,94)],fill='#345957',outline='#7b9c8c',width=2)
  for x in [42,56,72,86]:d.line((64,87,x,42),fill='#59827a',width=2)
 elif b==6:
  d.polygon([(26,20),(90,12),(118,64),(91,107),(34,116),(9,70)],fill='#3b2c2b',outline='#82634d',width=4)
  d.polygon([(41,38),(83,31),(97,66),(77,91),(43,91),(28,66)],fill='#534039',outline='#9c7b57',width=2)
  d.line((28,19,40,41,31,61,45,80,34,115),fill='#271f26',width=4)
 else:
  d.rectangle((10,10,117,117),fill='#2c3546',outline='#788195',width=4)
  for y in (28,48,68,88):
   d.line((24,y,42,y,42,y+12,87,y+12,87,y,104,y),fill='#9c957c',width=4)
  d.rectangle((53,44,74,84),fill='#414d65',outline='#a5a995',width=2)
 return pixel(im)

def prop(b,v):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,80));d=ImageDraw.Draw(im)
 # Contact and cast shadows are now drawn once by the runtime.
 if b==0:
  if v==0: # split ancient tree
   d.polygon([(20,72),(25,41),(17,22),(25,24),(31,40),(39,16),(45,13),(40,47),(45,72)],fill='#18251e')
   d.line((29,65,31,42,39,27),fill='#74634a',width=6)
   for x,y,r in [(17,24,15),(39,18,18),(45,35,14),(22,42,13)]:
    d.polygon([(x-r,y),(x-6,y-r),(x+8,y-r+4),(x+r,y+4),(x+3,y+r),(x-r,y+8)],fill=mid)
    d.line((x-r+4,y,x-6,y-r+5,x+6,y-r+8),fill=hi,width=2)
  elif v==1: # moss-covered fallen trunk
   d.polygon([(5,57),(13,43),(49,49),(59,62),(51,72),(12,67)],fill='#29332a');d.rectangle((15,50,49,64),fill='#67523d')
   for y in (52,58,62):d.line((15,y,46,y+4),fill='#9b8259',width=2)
   d.ellipse((5,48,20,68),fill='#ab9670',outline='#322d29',width=2);d.ellipse((9,52,16,63),outline='#67523d',width=2)
   d.line((22,48,36,48,43,52),fill='#668251',width=6)
  elif v==2: # broad shelf fungi
   for x,y,r in [(18,43,14),(39,27,18),(37,57,12)]:
    d.rectangle((x-2,y+3,x+3,y+21),fill='#9b9d78');d.ellipse((x-r,y-9,x+r,y+7),fill=mid,outline=dark,width=2);d.line((x-r+3,y+4,x+r-3,y+4),fill=accent,width=2)
    d.rectangle((x-5,y-4,x,y-1),fill=hi)
  else: # fern silhouette
   for x,y in [(17,69),(33,73),(48,67)]:
    d.line((x,y,x-4,y-39),fill=hi,width=2)
    for k in range(4):
     yy=y-8-k*8;w=13-k*2;d.polygon([(x-2,yy+4),(x-w,yy-5),(x-2,yy-2),(x+w,yy-10)],fill=mid)
 elif b==1:
  if v==0: # leaning broken pillar
   d.polygon([(13,69),(23,20),(42,14),(49,27),(35,73)],fill=dark);d.polygon([(18,66),(27,25),(40,21),(42,30),(31,67)],fill=mid)
   d.line((27,28,19,64),fill=hi,width=4);d.line((37,32,31,40,34,48),fill=dark,width=2)
  elif v==1: # crescent ribs
   d.arc((6,28,59,70),0,175,fill='#aa9977',width=6)
   for x in (14,24,34,44,54):d.line((x,51,x-4,33),fill='#d1bc88',width=4)
   d.polygon([(8,68),(20,60),(33,65),(29,72)],fill=mid)
  elif v==2: # blue-glazed gate fragments
   for x,h in [(9,42),(43,57)]:
    d.rectangle((x,70-h,x+12,70),fill=mid);d.line((x+2,72-h,x+2,66),fill=hi,width=2)
    for y in range(76-h,64,10):d.rectangle((x+5,y,x+9,y+4),fill='#5b9491')
   d.polygon([(7,32),(14,20),(31,18),(38,25),(32,31),(18,29)],fill=hi)
  else: # brittle fan-shaped glass outcrop
   for x,y in [(8,52),(21,24),(41,31),(56,49)]:
    d.polygon([(29,70),(x-5,y),(x,y-8),(x+4,y),(38,71)],fill=mid);d.line((32,65,x,y-3),fill='#84b3aa',width=2)
 elif b==2:
  if v==0:
   for x,y,h in [(14,65,28),(31,72,62),(48,66,39)]:
    d.polygon([(x-9,y),(x-8,y-h+10),(x,y-h),(x+9,y-h+10),(x+8,y)],fill=mid);d.line((x,y-h+4,x,y-4),fill='#b7e8e5',width=4)
  elif v==1: # snow-buried boulder
   d.polygon([(7,63),(15,36),(30,28),(49,38),(58,64),(48,72),(18,73)],fill=mid)
   d.polygon([(12,49),(17,36),(31,31),(47,40),(51,48),(39,47),(30,52),(23,47)],fill='#b4cccd')
   d.line((24,55,21,68),fill=hi,width=2)
  elif v==2: # frost-killed pine, very different silhouette
   d.rectangle((28,18,34,71),fill='#5e6b73')
   for y,w in [(26,13),(40,23),(55,29)]:
    d.polygon([(31,y-19),(31-w,y+4),(27,y),(31,y+7),(38,y),(31+w,y+4)],fill='#36566b');d.line((31,y-17,31-w+4,y+1),fill='#c2d5d0',width=4)
  else: # fossil vertebrae emerging from snow
   d.line((8,63,55,49),fill='#9faeaa',width=6)
   for x,y in [(14,61),(25,57),(37,53),(48,50)]:d.line((x,y+7,x-3,y-11,x+2,y-14),fill='#cbd6c5',width=4)
 elif b==3:
  if v==0: # bent willow
   d.line((21,72,28,34,44,18),fill='#6f5360',width=8)
   for x,y in [(12,23),(28,11),(46,17),(52,31)]:
    d.ellipse((x-12,y-8,x+12,y+10),fill=mid)
    for dx in (-6,2,8):d.line((x+dx,y+4,x+dx-5,y+34),fill='#6f5364',width=2)
  elif v==1:
   for x,y in [(14,53),(30,36),(47,55)]:
    d.line((x,y,x-2,72),fill=hi,width=4);d.polygon([(x-10,y),(x-9,y-15),(x,y-24),(x+10,y-13),(x+9,y+1)],fill=dark);d.ellipse((x-6,y-17,x+6,y-2),fill=mid);d.line((x-3,y-12,x+2,y-12),fill=accent,width=2)
  elif v==2: # reed fan
   for x,y in [(8,33),(19,19),(31,29),(44,17),(54,35)]:
    d.line((31,72,x,y),fill=hi,width=2);d.line((x,y-9,x,y+5),fill='#b38b91',width=4)
  else: # sunken raft
   for y in (47,54,61,68):d.line((8,y,55,y-7),fill='#806958',width=6)
   d.line((17,44,22,72),fill='#4e3c49',width=4);d.line((43,39,48,67),fill='#4e3c49',width=4)
 elif b==4:
  if v==0: # narrow effigy on pedestal
   d.rectangle((14,65,51,72),fill=mid);d.rectangle((22,41,43,66),fill=dark);d.polygon([(31,18),(44,28),(46,49),(18,49),(21,28)],fill=mid)
   d.ellipse((26,9,38,23),fill=hi);d.line((25,33,40,43),fill=hi,width=4)
  elif v==1: # sarcophagus, no repeated arch
   d.polygon([(17,23),(44,23),(54,36),(49,70),(13,70),(9,36)],fill=dark);d.polygon([(20,28),(41,28),(48,38),(44,64),(18,64),(15,38)],fill=mid)
   d.ellipse((27,32,36,41),fill=hi);d.line((31,43,31,59),fill=hi,width=4);d.line((23,47,40,47),fill=hi,width=2)
  elif v==2: # candelabrum
   d.line((32,68,32,28),fill='#9b8063',width=4);d.line((15,40,15,48,49,48,49,40),fill='#b29972',width=4);d.rectangle((21,66,44,72),fill=mid)
   for x,y in [(15,33),(32,20),(49,33)]:
    d.rectangle((x-2,y,x+3,y+9),fill='#d4c4a0');d.polygon([(x-2,y-2),(x,y-10),(x+4,y-2)],fill='#e6b46b')
  else: # fractured funerary arch
   for x in (8,45):d.rectangle((x,32,x+10,71),fill=mid);d.line((x+2,35,x+2,67),fill=hi,width=2)
   d.polygon([(6,34),(12,16),(28,10),(40,12),(43,22),(22,22),(18,35)],fill=mid);d.line((13,26,17,19,28,15),fill=hi,width=2)
 elif b==5:
  if v==0: # coral tree
   d.line((31,72,31,24),fill=hi,width=6)
   for x,y in [(9,35),(17,17),(46,14),(56,36)]:d.line((31,56,x,y+13,x,y),fill=mid,width=6);d.line((x-4,y+5,x+4,y+5),fill=accent,width=2)
  elif v==1: # fan shell
   d.polygon([(31,70),(7,45),(12,25),(28,18),(48,24),(58,44)],fill=mid,outline=dark,width=2)
   for x,y in [(12,40),(19,28),(31,22),(44,30),(53,43)]:d.line((31,66,x,y),fill=hi,width=2)
  elif v==2: # broken anchor
   d.line((31,15,31,65),fill='#6a9190',width=6);d.ellipse((23,7,39,23),outline=hi,width=4)
   d.arc((8,34,56,73),0,180,fill=hi,width=6);d.polygon([(5,49),(19,52),(11,62)],fill=mid);d.polygon([(59,49),(45,52),(53,62)],fill=mid)
  else: # kelp fronds
   for x,h in [(12,35),(29,60),(47,44)]:
    d.line((x,71,x-3,51,x+3,26,x,71-h),fill=mid,width=4)
    for y in range(70-h,63,12):d.polygon([(x,y),(x+12,y+3),(x+4,y+9),(x-9,y+6)],fill=hi)
 elif b==6:
  if v==0: # cooled basalt fan
   for x,y,h in [(12,68,30),(27,73,55),(43,69,42)]:
    d.polygon([(x-7,y),(x-7,y-h+7),(x,y-h),(x+9,y-h+7),(x+9,y)],fill=mid);d.line((x,y-h+5,x,y-5),fill=hi,width=4)
  elif v==1: # fumarole, non-damaging low ember at its mouth
   d.polygon([(6,69),(18,43),(45,39),(58,65),(47,73),(17,74)],fill=mid);d.ellipse((19,42,45,57),fill=dark);d.arc((20,43,44,55),0,170,fill='#b3774b',width=2)
   for x,y in [(25,30),(37,19),(28,8)]:d.line((x,y,x+7,y+4),fill='#7d777085',width=4)
  elif v==2: # charred snag
   d.polygon([(23,73),(28,35),(15,19),(20,14),(31,28),(38,9),(43,7),(38,39),(45,72)],fill=dark)
   d.line((31,67,33,36,39,21),fill=hi,width=4);d.line((28,44,22,34),fill='#9a5841',width=2)
  else: # slag furnace grate
   d.rectangle((8,43,55,70),fill=mid);d.ellipse((8,33,55,52),fill=hi);d.ellipse((14,37,49,48),fill=dark)
   for x in (18,28,38,48):d.line((x,42,x,67),fill='#9c7351',width=2)
 else:
  if v==0: # coil insulator
   d.rectangle((25,16,37,70),fill=dark)
   for y in range(24,64,10):d.rectangle((15,y,49,y+5),fill=hi);d.line((17,y+2,46,y+2),fill='#bcb8b7',width=2)
   d.polygon([(31,6),(38,16),(31,26),(24,16)],fill=accent)
  elif v==1: # observatory armillary
   d.line((31,68,31,43),fill=hi,width=6);d.rectangle((17,66,47,72),fill=mid)
   d.ellipse((9,13,55,54),outline=hi,width=4);d.ellipse((23,11,41,57),outline='#aca789',width=2);d.line((8,36,55,25),fill='#b1a27d',width=4)
  elif v==2: # turbine wreck
   d.ellipse((19,39,44,64),fill=mid,outline=hi,width=2)
   for pts in [[(26,42),(10,21),(28,15),(34,40)],[(40,44),(57,29),(59,47),(43,55)],[(33,60),(38,76),(18,72),(23,57)]]:d.polygon(pts,fill=hi);d.line(pts[:2],fill='#c0bca4',width=2)
  else: # conductive arch
   for x in (10,45):d.rectangle((x,29,x+9,71),fill=mid);d.line((x+2,32,x+2,66),fill=hi,width=2)
   d.line((13,28,24,14,41,14,50,28),fill='#a7a28d',width=6)
   d.line((23,24,30,30,35,22,43,28),fill=accent,width=2)
 from art_volume_v27 import prop_finish
 return prop_finish(pixel(im),b,v)

def generate(root):
 from pathlib import Path
 import json
 out=Image.new('RGBA',(1024,1280));rects={}
 def put(k,im,x,y):out.alpha_composite(im,(x,y));rects[k]=[x,y,*im.size]
 for b in range(8):
  for mask in range(16):
   i=b*16+mask;x=i%16*64;y=i//16*64
   put(f'wall_{b}_{mask}',wall(b,mask),x,y)
   put(f'bank_{b}_{mask}',bank(b,mask),x,y+512)
  for k in range(4):
   i=b*4+k;put(f'surface_{b}_{k}',surface_tile(b,k),i%16*64,1024+i//16*64)
  put(f'landmark_{b}',landmark(b),b*128,1152)
 out.save(root/'assets/maps/environment.png');(root/'assets/maps/environment.json').write_text(json.dumps(rects,indent=2)+'\n')
 return out,rects
