"""Original material art, not sampled from reference games.
Every mark is an integer logical pixel. Surface hierarchy: quiet traversable
floor, readable structural walls, bright functional/emissive accents only.
The high-density tiles use one logical pixel per world-canvas pixel.
"""
from PIL import Image, ImageDraw, ImageColor
import math,random,json
from pathlib import Path
# Ink / recess / shade / body / plane / light / edge / emissive / warm / pearl.
P=[
 ['#101b22','#17262a','#21332f','#2d4435','#3e5a40','#59734d','#829267','#a6cb9a','#80684c','#c6cbb0'],
 ['#29252b','#383035','#4d3e36','#685139','#836645','#a58458','#c4a476','#74b6ab','#967755','#dfc9a0'],
 ['#131e32','#1c3046','#294459','#3b5e73','#527e8d','#76a2aa','#a6c8c9','#a5e1d9','#6b7b92','#deeee1'],
 ['#211a2c','#302335','#402e40','#57394d','#70495b','#8a5c6b','#ad7f87','#d0a0a8','#7a6559','#d7c4b4'],
 ['#1b1c2a','#292837','#3b3644','#4d4654','#655c67','#827580','#a6999c','#c5ac8f','#77685d','#d2c7b2'],
 ['#11232c','#1a343b','#26494c','#366062','#507c79','#749b8c','#a0ba9d','#8ee0c5','#8a8c68','#d5d9ba'],
 ['#231d2a','#34272f','#473238','#5b4140','#76534a','#96715a','#bb9672','#edb576','#856b5b','#e1c49a'],
 ['#161e33','#232e45','#344158','#48576e','#627387','#83919f','#b0b8ba','#c3b6e2','#a39672','#e1d8c1'],
]
def export(im):return im.resize((im.width*2,im.height*2),Image.Resampling.NEAREST)
def step_oval(d,box,fill):
 x0,y0,x1,y1=map(int,box);cx=(x0+x1)/2;cy=(y0+y1)/2;rx=max(1,(x1-x0)/2);ry=max(1,(y1-y0)/2)
 for y in range(y0,y1+1):
  q=1-((y-cy)/ry)**2
  if q>=0:
   width=int(rx*math.sqrt(q));d.line((round(cx)-width,y,round(cx)+width,y),fill=fill)
def stone(d,x,y,w,h,c,variant=0):
 # Light upper plane, exposed face below, chipped corners and sparse cracks.
 ink,deep,shade,body,plane,light,edge,*_=c
 d.polygon([(x+2,y),(x+w-3,y),(x+w-1,y+2),(x+w,y+h-3),(x+w-3,y+h),(x+2,y+h),(x,y+h-2),(x,y+3)],fill=deep)
 d.polygon([(x+3,y+1),(x+w-4,y+1),(x+w-2,y+3),(x+w-3,y+h-3),(x+2,y+h-3),(x+1,y+4)],fill=body)
 d.line((x+3,y+1,x+w-5,y+1,x+w-3,y+3),fill=light)
 d.line((x+1,y+4,x+1,y+h-5),fill=plane)
 d.line((x+4,y+h-2,x+w-4,y+h-2),fill=shade)
 if variant%3==0 and w>10:
  d.line((x+w-6,y+3,x+w-8,y+5,x+w-6,y+8),fill=shade)
 if variant%4==0:d.line((x+5,y+4,x+9,y+4),fill=plane)
def leaves(d,x,y,r,c):
 # Overlapping lobes and internal branch separation, not random single pixels.
 ink,deep,shade,body,plane,light,edge,*_=c
 pts=[(x-r,y),(x-r+3,y-r//2),(x-3,y-r//2),(x,y-r),(x+r//2,y-r+2),(x+r//2,y-r//2),(x+r,y-r//2+2),(x+r,y+2),(x+r-3,y+2),(x+r-3,y+r//2),(x+3,y+r//2),(x,y+r//2+3),(x-r+3,y+r//2+1)]
 d.polygon(pts,fill=deep);d.polygon([(px,py-2) for px,py in pts],fill=body)
 d.line((x-r+3,y-2,x-4,y-4,x,y-2),fill=plane)
 d.line((x-1,y-r+2,x+3,y-r+2,x+5,y-r+4),fill=light)
 d.line((x+r//2,y-1,x+4,y+2,x-1,y+1),fill=shade)
 d.line((x-5,y+2,x-2,y+3),fill=plane)
def terrain(b):
 c=P[b];ink,deep,shade,body,plane,light,edge,accent,warm,pearl=c
 size=256;im=Image.new('RGBA',(size,size),shade);d=ImageDraw.Draw(im);rng=random.Random(29000+b)
 def wrapped(fun,*args):
  for dx in [-size,0,size]:
   for dy in [-size,0,size]:fun(dx,dy,*args)
 if b in (0,3,5):
  # Broad material islands do not tile as a carpet of bright pebbles.
  for n in range(34):
   x=rng.randrange(size);y=rng.randrange(size);w=rng.randrange(12,35);h=rng.randrange(5,14)
   def patch(dx,dy):
    xx=x+dx;yy=y+dy
    d.polygon([(xx,yy),(xx+4,yy-3),(xx+w-6,yy-3),(xx+w,yy),(xx+w-2,yy+h),(xx+6,yy+h+2),(xx+3,yy+h)],fill=body if n%3 else deep)
    if n%3!=0:
     d.line((xx+5,yy-2,xx+13,yy-2,xx+16,yy),fill=plane)
     d.line((xx+5,yy+2,xx+8,yy+2),fill=shade)
     d.line((xx+w-8,yy+h-2,xx+w-4,yy+h-3),fill=shade)
     if b in (0,5):
      d.line((xx+9,yy+4,xx+12,yy+3,xx+15,yy+4),fill=plane)
      d.line((xx+18,yy+2,xx+20,yy+1),fill=shade)
   wrapped(patch)
  for n in range(60):
   x=rng.randrange(size);y=rng.randrange(size)
   def tuft(dx,dy):
    xx=x+dx;yy=y+dy
    if b==0:
     d.line((xx,yy+3,xx-2,yy-1),fill=body);d.line((xx+2,yy+3,xx+3,yy),fill=plane)
     if n%4==0:d.line((xx+5,yy+3,xx+7,yy+1),fill=body)
    elif b==3:
     d.line((xx,yy,xx+7,yy,xx+10,yy+2),fill=deep);d.line((xx+2,yy+3,xx+6,yy+3),fill=plane)
    else:
     d.line((xx,yy+3,xx+1,yy-2,xx+3,yy),fill=plane);d.line((xx+4,yy+3,xx+6,yy-1),fill=body)
   wrapped(tuft)
 elif b==1:
  for n in range(34):
   x=rng.randrange(size);y=rng.randrange(size)
   def dune(dx,dy):
    xx=x+dx;yy=y+dy;w=18+(n%5)*3
    d.line((xx,yy+3,xx+7,yy,xx+w,yy,xx+w+8,yy+2),fill=body)
    d.line((xx+5,yy+4,xx+w-3,yy+4),fill=deep)
   wrapped(dune)
  for n in range(32):
   x=rng.randrange(size);y=rng.randrange(size)
   def sand(dx,dy):
    xx=x+dx;yy=y+dy;d.line((xx,yy,xx+3,yy),fill=plane if n%3 else deep)
   wrapped(sand)
 elif b==2:
  # Full64px periodic lattice; wrapped facets cannot reveal a256px tile seam.
  for y in range(0,size,64):
   for x in range(0,size,64):
    xx=(x+(y//64%2)*22)%size
    def icepatch(dx,dy):
     px=xx+dx;py=y+dy
     d.polygon([(px,py+8),(px+38,py),(px+61,py+13),(px+57,py+49),(px+25,py+62),(px+3,py+42)],fill=body)
     d.line((px+4,py+9,px+23,py+4,px+38,py+3),fill=plane)
     d.line((px+43,py+17,px+31,py+31,px+34,py+51),fill=shade)
     if (x//64+y//64)%3==0:d.line((px+8,py+12,px+22,py+8),fill=light)
    wrapped(icepatch)
 elif b in (4,6):
  # Small bevels, large calm planes: value contrast lower than walls/actors.
  for y in range(0,size,24):
   for x in range(-16,size,32):
    xx=x+(y//24%2)*16;v=(x//32+y//24+b)%5
    d.rectangle((xx+1,y+1,xx+30,y+22),fill=body if v else shade)
    d.line((xx+3,y+2,xx+26,y+2),fill=plane);d.line((xx+29,y+5,xx+29,y+19),fill=deep)
    if v==2:d.line((xx+20,y+2,xx+17,y+7,xx+19,y+10),fill=shade)
    if b==6 and v==3:d.line((xx+8,y+17,xx+14,y+19,xx+20,y+18),fill=deep)
 else:
  for y in range(0,size,32):
   for x in range(0,size,32):
    d.rectangle((x+1,y+1,x+30,y+30),fill=body if (x+y)//32%3 else shade)
    d.line((x+3,y+2,x+28,y+2),fill=plane);d.line((x+29,y+4,x+29,y+28,x+3,y+28),fill=deep)
    for xx,yy in [(x+4,y+4),(x+26,y+25)]:d.point((xx,yy),fill=plane)
    if (x//32+y//32)%4==0:d.line((x+6,y+11,x+13,y+11,x+13,y+22,x+24,y+22),fill=shade)
 return im
def wall(b,mask):
 c=P[b];ink,deep,shade,body,plane,light,edge,accent,warm,pearl=c
 im=Image.new('RGBA',(64,64),deep);d=ImageDraw.Draw(im)
 if b==0:
  # Continuous wooded barrier: bark occupies shadow, layered foliage the cap.
  for x in range(-4,64,17):
   d.polygon([(x,63),(x+2,15),(x+8,7),(x+14,17),(x+12,63)],fill='#3e3c30')
   d.line((x+5,59,x+5,37,x+9,21),fill=warm,width=2);d.line((x+10,29,x+8,43,x+10,60),fill='#252e28')
   d.line((x+5,38,x+8,36),fill='#ae9270')
  for x,y,r in [(5,10,14),(29,6,16),(54,12,16),(10,29,13),(37,25,17),(62,34,13)]:leaves(d,x,y,r,c)
 elif b==1:
  for row in range(4):
   y=row*16
   for x in range(-16 if row%2 else 0,64,32):stone(d,x,y,31,15,c,row+x//32)
  d.line((31,1,31,62),fill=deep);d.line((32,3,32,13),fill='#598c87')
  d.line((32,34,32,44),fill='#598c87')
 elif b==2:
  for x in range(-8,64,18):
   d.polygon([(x,0),(x+16,0),(x+18,38),(x+9,48),(x+1,34)],fill=body)
   d.polygon([(x+2,1),(x+8,1),(x+11,31),(x+7,40),(x+4,26)],fill=light)
   d.line((x+5,3,x+8,25),fill=edge);d.line((x+15,13,x+14,36),fill=shade)
   d.line((x+8,49,x+9,58),fill=plane)
  d.rectangle((0,0,63,4),fill=light);d.line((2,1,59,1),fill=pearl)
 elif b==3:
  for y in range(0,64,12):
   d.polygon([(0,y+2),(13,y),(32,y+3),(50,y),(63,y+3),(63,y+11),(0,y+11)],fill=body)
   d.line((2,y+3,12,y+1,28,y+4,43,y+2),fill=plane)
   d.line((5,y+9,24,y+9,32,y+7),fill=shade)
  for x,y in [(6,18),(40,5),(57,39)]:d.line((x,y,x+2,y+8,x-1,y+15),fill=deep,width=2)
 elif b==4:
  for y in range(0,64,24):
   for x in range(0,64,32):
    stone(d,x,y,31,23,c,1);d.rectangle((x+5,y+5,x+26,y+18),fill=ink);d.line((x+6,y+18,x+25,y+18),fill=shade)
    for xx in [x+11,x+21]:
     d.polygon([(xx-3,y+9),(xx-2,y+7),(xx+2,y+7),(xx+3,y+10),(xx+1,y+14),(xx-2,y+14)],fill='#a79c89')
     d.point((xx-1,y+10),fill=ink);d.point((xx+2,y+10),fill=ink)
  for x in [0,60]:d.rectangle((x,0,x+3,63),fill=plane);d.line((x,0,x,63),fill=light)
 elif b==5:
  for x in range(0,64,16):
   d.polygon([(x,64),(x+2,16),(x+10,4),(x+14,21),(x+12,64)],fill=body)
   d.line((x+5,56,x+5,26,x+9,16),fill=light,width=2);d.line((x+11,34,x+10,60),fill=shade)
  for x,y in [(5,12),(43,40),(56,6)]:d.line((x,y+11,x-2,y+4,x+1,y),fill=accent)
 elif b==6:
  for x in range(-4,64,16):
   d.polygon([(x,8),(x+7,0),(x+15,8),(x+14,64),(x,64)],fill=body)
   d.polygon([(x+2,9),(x+7,4),(x+9,8),(x+9,62),(x+3,62)],fill=plane)
   d.line((x+7,6,x+7,59),fill=light);d.line((x+12,12,x+12,58),fill=shade)
   d.line((x+3,28,x+7,31,x+11,29),fill=shade)
 else:
  for y in range(0,64,32):
   stone(d,0,y,63,31,c,1);d.rectangle((10,y+7,52,y+24),fill=shade)
   for x in range(15,49,6):d.rectangle((x,y+11,x+2,y+22),fill=deep);d.line((x,y+10,x+2,y+10),fill=plane)
   for x in [5,56]:d.rectangle((x,y+6,x+2,y+8),fill=edge);d.point((x+2,y+8),fill=shade)
 # Exposed top catches light; lower/right faces are dark. Joined edges are not bevelled.
 for bit in (1,2,4,8):
  if mask&bit:continue
  if bit==8:d.rectangle((0,0,63,2),fill=light);d.line((2,0,61,0),fill=edge)
  elif bit==4:d.rectangle((0,59,63,63),fill=ink);d.line((1,59,62,59),fill=shade)
  elif bit==1:d.rectangle((0,0,1,63),fill=plane);d.line((0,3,0,56),fill=light)
  else:d.rectangle((61,0,63,63),fill=ink)
 return export(im)
def bank(b,mask):
 c=P[b];im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
 for bit in [1,2,4,8]:
  if mask&bit:continue
  for n in range(64):
   width=[3,3,4,5,5,4,4,3,2,2,3,4][(n+b*3)%12]
   for j in range(width+2):
    color=c[4] if j==width else c[1] if j>width else c[3] if j>0 else c[2]
    if bit==1:xy=(j,n)
    elif bit==2:xy=(63-j,n)
    elif bit==4:xy=(n,63-j)
    else:xy=(n,j)
    d.point(xy,fill=color)
 return export(im)
def surface(b,kind):
 c=P[b];im=Image.new('RGBA',(64,64),c[2]);d=ImageDraw.Draw(im)
 if kind==0:return export(terrain(b).crop((32,32,96,96)))
 if b==0:
  d.rectangle((0,0,63,63),fill='#3c3b2e' if kind==1 else '#273d30')
  for y in range(4,64,13):
   for x in range((y//13%2)*6,64,19):
    d.line((x,y,x+8,y),fill='#504b35' if kind==1 else '#3b5139')
    d.line((x+2,y+2,x+5,y+2),fill='#2c3028')
  if kind==3:
   for y in [12,41]:d.line((0,y,17,y-3,28,y+2,45,y-1,63,y+3),fill=c[1],width=2);d.line((0,y-1,16,y-4),fill=c[4])
 elif b==1:
  for y in range(0,64,32):
   for x in range(0,64,32):stone(d,x,y,31,31,c,kind+x//32+y//32)
  if kind==2:
   d.line((28,12,35,19,28,26,21,19,28,12),fill='#577e75');d.point((28,18),fill=c[6])
 elif b==2:
  d.rectangle((0,0,63,63),fill=c[3]);d.polygon([(0,0),(19,0),(25,8),(19,17),(23,27),(10,31),(0,28)],fill=c[5])
  d.line((3,2,17,2,22,8),fill=c[6]);d.line((50,0,43,16,49,25,40,44,45,63),fill=c[1]);d.line((49,1,42,16),fill=c[4])
  if kind==3:d.polygon([(0,49),(17,44),(34,52),(47,50),(63,57),(63,63),(0,63)],fill=c[5])
 elif b in (3,5):
  wood=['#28292e','#3c3834','#594b3b','#7a6650','#9e8967'] if b==3 else ['#1c3137','#2b4345','#3e5954','#63796a','#94a38b']
  d.rectangle((0,0,63,63),fill=wood[0])
  for y in range(0,64,12):
   d.rectangle((0,y+1,63,y+10),fill=wood[2]);d.line((1,y+1,62,y+1),fill=wood[3]);d.line((5,y+6,24,y+6,29,y+4,39,y+4),fill=wood[1]);d.line((36,y+8,52,y+8),fill=wood[3])
   for x in [3,59]:d.point((x,y+4),fill=wood[4]);d.point((x+1,y+5),fill=wood[0])
 elif b==4:
  if kind==1:
   d.rectangle((0,0,63,63),fill='#352b35');d.rectangle((0,6,63,57),fill='#633c46')
   for yy in [8,11,52,55]:d.line((0,yy,63,yy),fill='#a08564' if yy in [8,55] else '#402d39')
   d.line((29,24,36,31,29,38,22,31,29,24),fill='#8a645b')
  else:
   for y in [0,32]:
    for x in [0,32]:stone(d,x,y,31,31,c,kind+x//32)
 elif b==6:
  for y in range(0,64,16):
   for x in range(-8,64,24):stone(d,x+(y//16%2)*12,y,23,15,c,kind+x//24)
 else:
  for x in range(0,64,16):
   d.rectangle((x+1,0,x+14,63),fill=c[3]);d.line((x+2,0,x+2,63),fill=c[4]);d.line((x+13,0,x+13,63),fill=c[1])
   for yy in [4,57]:d.point((x+5,yy),fill=c[5]);d.point((x+6,yy+1),fill=c[1])
  if kind==1:
   for x in [16,44]:d.rectangle((x,0,x+2,63),fill=c[8]);d.line((x,0,x,63),fill=c[6])
 return export(im)
def macro(b,kind,f=0):
 c=P[b];im=Image.new('RGBA',(64,64),c[1]);d=ImageDraw.Draw(im)
 if kind=='water':
  for y in range(0,64,9):
   for x in range(-16,64,29):
    xx=x+(y*3+f*2)%13;yy=y+((f+y//9)%3==0)
    d.line((xx,yy,xx+10,yy,xx+13,yy+2,xx+21,yy+2),fill=c[3]);d.line((xx+2,yy-1,xx+7,yy-1),fill=c[4])
  if b==2:
   for x,y in [(4,15),(36,42)]:d.line((x,y,x+11,y-3,x+15,y),fill=c[5])
 elif kind=='bridge':
  for x in range(0,64,8):
   d.rectangle((x+1,3,x+6,60),fill='#64533d');d.line((x+1,4,x+1,57),fill='#a38e65');d.line((x+4,16,x+3,23,x+4,39),fill='#403c31');d.line((x+2,44,x+3,51),fill='#88734f')
  for y in [3,59]:
   d.rectangle((0,y,63,y+2),fill='#9a8664');d.line((0,y+2,63,y+2),fill='#3c3731')
   for x in range(3,64,16):d.point((x,y),fill='#c5b48a');d.point((x+1,y+1),fill=c[0])
 elif kind=='ember':
  # Hazard flow, not a floor decoration. Four rooted channel phases.
  for n in range(4):
   x=n*17+3;pts=[(x,0),(x+2,13),(x-2,25),(x+4,38),(x+1,51),(x+4,63)]
   d.line(pts,fill='#74454b' if b!=6 else '#9d4d3e',width=7)
   d.line(pts,fill='#c18187' if b!=6 else '#e8a05a',width=3)
   for j,(xx,yy) in enumerate(pts[1:-1]):
    if (f+j+n)%4<2:d.line((xx,yy-2,xx,yy+2),fill='#dfc9bd' if b!=6 else '#f4d79a')
 elif kind=='shrine':
  # Ritual plinth has a bevelled base, recessed frame and biome-specific emblem.
  stone(d,8,7,47,49,c,1);d.rectangle((15,14,48,48),fill=c[0]);d.line((15,48,48,48),fill=c[4]);d.line((16,14,47,14),fill=c[1])
  color=c[7] if f==0 else c[4]
  if b in (0,3,5):
   d.line((31,43,31,22),fill=color,width=2)
   for y in [25,32,39]:d.line((31,y,24,y-4),fill=color);d.line((32,y,39,y-5),fill=color)
  elif b==4:
   d.rectangle((24,23,39,36),fill=color);d.rectangle((27,36,36,41),fill=color)
   for x in [27,35]:d.rectangle((x,27,x+2,30),fill=c[0])
  elif b==6:d.polygon([(24,38),(26,25),(31,29),(35,20),(40,35),(36,42),(28,42)],fill=color)
  elif b==7:
   for y in [23,30,37]:d.line((24,y,39,y,39,y+4,24,y+4),fill=color)
  else:
   d.line((31,20,41,31,31,43,21,31,31,20),fill=color,width=2);d.line((31,23,31,39),fill=c[6])
 else:return wall(b,0)
 return export(im)
def frame_image():
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 # Transparent centre retains native hover/selection backgrounds. Narrow fixed
 # corners are sliced, never stretched into curves or smooth rounded panels.
 d.line((2,0,29,0,31,2,31,29,29,31,2,31,0,29,0,2,2,0),fill='#111a25')
 d.line((3,1,28,1,30,3),fill='#879088');d.line((1,3,1,28),fill='#626f6b')
 d.line((2,29,29,29,29,3),fill='#26343d');d.line((3,30,28,30,30,28,30,4),fill='#394a50')
 for x,y in [(3,3),(27,3),(3,27),(27,27)]:
  d.rectangle((x,y,x+1,y+1),fill='#b09c77');d.point((x+1,y+1),fill='#655b51')
 d.line((6,3,10,3),fill='#556a66');d.line((3,6,3,10),fill='#556a66')
 return export(im)
def generate_environment(root):
 # 384 compact64px tiles: logical texels, doubled by integer nearest in runtime.
 # One6MiB page, not24MiB of duplicated2x export pixels.
 images={}
 for b in range(8):
  for mask in range(16):images[f'wall_{b}_{mask}']=wall(b,mask);images[f'bank_{b}_{mask}']=bank(b,mask)
  for k in range(4):images[f'surface_{b}_{k}']=surface(b,k)
  # Existing large emblem keeps its authored silhouette; material pass elsewhere.
  from art_environment import landmark
  images[f'landmark_{b}']=landmark(b)
  for kind,count in [('bridge',1),('water',4),('ember',4),('shrine',2)]:
   for f in range(count):images[f'tile_{kind}_{b}_{f}']=macro(b,kind,f)
 out=Image.new('RGBA',(1024,1536));meta={}
 for i,(key,im) in enumerate(sorted(images.items())):
  assert im.size==(128,128),(key,im.size)
  x=i%16*64;y=i//16*64;out.paste(im.resize((64,64),Image.Resampling.NEAREST),(x,y));meta[key]=[x,y,64,64]
 root=Path(root);out.save(root/'assets/maps/environment.png');(root/'assets/maps/environment.json').write_text(json.dumps(meta,indent=2)+'\n')
 frame_image().save(root/'assets/sprites/ui-frame.png')
 return out,meta
