"""Top-down architecture and ecology inspired by the seven reference directions."""
from PIL import Image,ImageDraw
import random, math
COLORS=[('#182829','#365044','#78977a','#75e6d1'),('#392b29','#725b43','#b69970','#edbc78'),('#182c40','#3b6174','#8cb9c8','#b8ffff'),('#30212e','#644052','#ac6584','#f47cac'),('#22212c','#4b4654','#9d8f93','#e48aa5'),('#102b34','#2b5c65','#7ba4a6','#55f5ec'),('#2b2025','#5b3c39','#a27153','#ffc060'),('#20283e','#484e70','#9490b1','#b1b3ff')]
import json
from pathlib import Path
LAYOUTS=json.loads((Path(__file__).resolve().parents[1]/'assets/data/stage-layouts.json').read_text())
def district(seed,x,y):
 mask=(1<<64)-1
 h=seed^((((x+3)//12)&mask)*0x9e3779b97f4a7c15&mask)^((((y+3)//12)&mask)*0xbf58476d1ce4e5b9&mask)
 h^=h>>30;h=h*0xbf58476d1ce4e5b9&mask
 return h^(h>>27)
def region(seed,b,x,y):
 if -1<=x<=1 and -1<=y<=1:return 0
 u=(x+3)%12;v=(y+3)%12
 if b not in (4,5,7):
  h=district(seed,x,y)
  if h&1:u=(12-u)%12
  if h&2:v=(12-v)%12
 return {'.':0,'#':1,'~':2,'!':3,'S':4,'=':5}[LAYOUTS[b][v][u]]
def connections(seed,b,x,y):
 r=region(seed,b,x,y);out=0
 for i,(dx,dy) in enumerate([(-1,0),(1,0),(0,-1),(0,1)]):
  other=region(seed,b,x+dx,y+dy)
  if (other in (2,5) if r==2 else other==r):out|=1<<i
 return out
def surface(seed,b,x,y):
 u=(x+3)%12;v=(y+3)%12
 if b==0 and (u==3 or (v==3 and u<9) or (u==7 and v>3)):return 1
 if b==1 and 2<=u<=9 and 2<=v<=9:return 3 if (u+v)%5==0 else 2
 if b==2 and (u+v)%7<=1:return 3
 if b==3 and (u==0 or v==0 or u==6):return 1
 if b==4:return (1 if v==3 else 2) if 2<=v<=4 else 3
 if b==5 and (u in (0,3,8) or v==0):return 2
 if b==6 and (u==6 or v==6):return 1
 if b==7:
  if 2<=u<=5:return 1 if u==3 else 2
  if v in (0,6):return 3
 return 3 if district(seed,x,y)%13==0 else 0

def tile(b,kind,f=0):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im);rng=random.Random(800+b)
 if kind=='bridge':
  d.rectangle((0,0,63,63),fill='#302333' if b==3 else '#294557' if b==2 else '#103945')
  d.rectangle((0,3,63,60),fill='#1b1821')
  for x in range(0,64,8):
   d.rectangle((x+1,7,x+6,56),fill='#635042');d.line((x+1,9,x+1,53),fill='#a18a64');d.line((x+4,18,x+4,30),fill='#423938')
  for yy in [4,57]:
   d.rectangle((0,yy,63,yy+2),fill='#ae9873')
   for xx in range(3,64,15):d.rectangle((xx,yy,xx+2,yy+2),fill='#29252d')
 elif kind=='wall':
  d.rectangle((0,0,63,63),fill=dark)
  if b in (1,4,7):
   for row in range(5):
    y=row*13;offset=12 if row%2 else 0
    for x in range(-offset,64,24):
     d.rectangle((x+1,y+1,x+22,y+11),fill=mid);d.line((x+2,y+1,x+20,y+1),fill=hi,width=2);d.line((x+2,y+3,x+2,y+8),fill=hi)
     if rng.random()<.5:d.line((x+17,y+5,x+14,y+5,x+14,y+9),fill=dark,width=2)
  else:
   for n in range(16):
    x=rng.randrange(-8,56);y=rng.randrange(-8,56);r=rng.randrange(10,23)
    pts=[(x,y+5),(x+7,y),(x+r,y+2),(x+r+5,y+10),(x+r,y+r),(x+3,y+r-2)]
    d.polygon(pts,fill=mid);d.line(pts[:3],fill=hi,width=2)
   if b==0:
    for x in range(3,64,12):d.line((x,0,x+7,20,x+4,42,x+11,63),fill='#122721',width=4);d.line((x+2,3,x+8,22,x+5,43),fill='#52765b',width=2)
  # Lit upper lip and moss/broken mortar; lower edge is a readable collision face.
  d.line((0,1,63,1),fill=hi,width=2);d.rectangle((0,56,63,63),fill=dark)
  for x in range(0,64,8):d.line((x,57,x+4,57),fill=mid,width=2)
 elif kind=='water':
  d.rectangle((0,0,63,63),fill='#302337' if b==3 else '#294b64' if b==2 else '#103945')
  for row in range(7):
   y=row*10+(f%2)*2
   for x in range(-12,64,26):
    xx=x+(f*3+row*5)%12;d.line((xx,y,xx+9,y,xx+12,y+2,xx+18,y+2),fill='#624456' if b==3 else '#547889' if b==2 else '#285b69',width=2)
  if b==5:
   for x in [8,36,56]:d.line((x,5,x-5,18,x-5,32),fill='#236b7b',width=2)
 elif kind=='ember':
  d.rectangle((0,0,63,63),fill=dark)
  for n in range(6):
   x=n*11+(f+n)%3;d.line((x,0,x,18,x+5,18,x+5,40,x+1,40,x+1,63),fill=mid,width=6)
   d.line((x,0,x,18,x+5,18,x+5,40,x+1,40,x+1,63),fill=accent,width=2)
  for n in range(8):
   x=(n*17+f*7)%62;y=(n*29-f*5)%62;d.rectangle((x,y,x+1,y+1),fill='#ffdb85' if b==6 else '#eee5ff')
 else:
  d.polygon([(10,17),(19,8),(46,8),(55,17),(55,47),(46,56),(19,56),(10,47)],fill=dark)
  d.polygon([(14,18),(21,12),(43,12),(51,18),(51,45),(43,52),(21,52),(14,45)],outline=hi,width=2)
  for x in [18,44]:d.rectangle((x,17,x+3,47),fill=mid)
  d.polygon([(32,14),(43,31),(32,48),(21,31)],fill=mid);d.polygon([(32,20),(39,31),(32,42),(25,31)],fill=accent if f==0 else hi)
  # Eight different ritual emblems, quieter than weapon telegraphs.
  d.rectangle((22,19,41,44),fill=dark)
  ink=accent if f==0 else mid
  if b==0:
   d.line((31,42,31,23),fill=ink,width=2)
   for yy in (25,32,39):d.line((31,yy,23,yy-5),fill=ink,width=2);d.line((31,yy,39,yy-5),fill=ink,width=2)
  elif b==1:
   d.ellipse((23,23,40,40),outline=ink,width=2);d.line((31,19,31,43),fill=ink,width=2);d.line((21,31,42,31),fill=ink,width=2)
  elif b==2:
   d.polygon([(31,19),(39,29),(35,42),(27,42),(23,29)],outline=ink,width=2);d.line((31,22,31,40),fill=hi,width=2)
  elif b==3:
   for x,y in [(27,27),(36,29),(31,37)]:d.ellipse((x-4,y-4,x+4,y+4),outline=ink,width=2)
  elif b==4:
   d.rectangle((24,22,39,35),fill=ink);d.rectangle((27,35,36,40),fill=ink)
   for x in (27,35):d.rectangle((x,26,x+2,29),fill=dark)
  elif b==5:
   d.polygon([(23,28),(27,22),(36,22),(41,28),(32,41)],outline=ink,width=2)
   for x in (26,31,37):d.line((32,38,x,25),fill=ink,width=2)
  elif b==6:
   d.polygon([(24,36),(26,24),(31,29),(35,19),(40,34),(36,41),(28,41)],fill=ink)
  else:
   for yy in (23,30,37):d.line((24,yy,39,yy,39,yy+4,24,yy+4),fill=ink,width=2)

 return im

def prop(b,v):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,80));d=ImageDraw.Draw(im)
 if b==0 or (b in (3,5) and v%2==0):
  # Tall luminous mushroom clusters: individual caps, gills, stems, not a stump.
  for x,y,r in [(18,35,12),(42,22,15),(30,50,9)]:
   d.line((x,y+10,x-2,y+30),fill=dark,width=6);d.line((x-1,y+10,x-3,y+28),fill=hi,width=2)
   d.polygon([(x-r,y+6),(x-r+3,y-5),(x-2,y-11),(x+7,y-8),(x+r,y),(x+r-1,y+7)],fill=dark)
   d.polygon([(x-r+2,y+3),(x-r+5,y-4),(x,y-8),(x+6,y-6),(x+r-2,y+1),(x+r-3,y+4)],fill=mid)
   d.line((x-r+3,y+5,x+r-3,y+5),fill=accent,width=2)
   for xx,yy in [(x-4,y-4),(x+4,y-2),(x-7,y)]:d.rectangle((xx,yy,xx+2,yy+1),fill=hi)
 elif b in (1,4):
  # Ruined arches / ossuary steles.
  d.rectangle((8,21,20,69),fill=dark);d.rectangle((44,21,56,69),fill=dark);d.rectangle((10,24,18,66),fill=mid);d.rectangle((46,24,54,66),fill=mid)
  d.polygon([(6,25),(11,12),(23,7),(42,7),(54,13),(59,25),(48,27),(43,18),(23,18),(18,27)],fill=mid)
  d.line((10,20,15,13,23,10,42,10,51,15),fill=hi,width=2)
  for x in [12,48]:
   for y in [30,43,56]:d.line((x,y,x+5,y),fill=hi,width=2)
  if v%2:d.rectangle((27,27,38,54),fill=dark);d.line((32,31,32,49),fill=accent,width=2);d.line((28,36,36,36),fill=accent,width=2)
 elif b in (2,7):
  for x,y,h in [(14,55,30),(31,65,57),(47,57,38)]:
   d.polygon([(x-9,y),(x-9,y-h+9),(x,y-h),(x+10,y-h+9),(x+10,y)],fill=dark);d.polygon([(x-6,y-2),(x-6,y-h+10),(x,y-h+3),(x,y-3)],fill=mid);d.polygon([(x+2,y-4),(x+2,y-h+5),(x+7,y-h+11),(x+7,y-4)],fill=hi);d.line((x-4,y-h+12,x-4,y-6),fill=accent,width=2)
 elif b==6:
  d.polygon([(6,64),(13,33),(23,23),(48,26),(58,62),(48,72),(15,72)],fill=dark)
  for x,y in [(16,44),(31,34),(44,43)]:
   d.polygon([(x-6,y+15),(x-7,y),(x+5,y-4),(x+10,y+12)],fill=mid);d.line((x,y+9,x+2,y,x+5,y-1),fill=accent,width=2)
   d.polygon([(x-2,y),(x-3,y-9-v),(x+1,y-5),(x+4,y-17),(x+7,y-4),(x+4,y+1)],fill='#df7750');d.line((x+2,y-7,x+3,y-2),fill='#ffe5a0',width=2)
 else:
  for x in [12,28,46]:
   d.line((x,67,x,37),fill=mid,width=4);d.ellipse((x-8,30,x+8,44),fill=dark);d.line((x-5,35,x+5,35),fill=accent,width=2)
 return im

def shot(b,f):
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im);dark,mid,hi,accent=COLORS[b]
 if b==0:
  d.polygon([(3,14),(21,13),(18,8),(29,16),(18,24),(21,19),(3,18)],fill=dark);d.line((4,16,24,16),fill=accent,width=2);d.line((20,12,25,16,20,20),fill=hi,width=2)
 elif b in (1,2):
  d.polygon([(3,16),(16,7),(29,16),(16,24)],fill=dark);d.polygon([(6,15),(17,10),(26,16),(17,21)],fill=hi);d.line((11,14,20,14),fill=accent,width=2)
 elif b==3:
  d.ellipse((7,7,24,24),fill=dark);d.ellipse((9,9,22,22),fill=mid);d.rectangle((13,11,17,14),fill=accent)
  for x,y in [(4,13),(22,5),(24,23)]:d.rectangle((x,y,x+2,y+2),fill=hi)
 elif b==4:
  d.rectangle((7,12,24,18),fill=hi)
  for x,y in [(5,10),(5,17),(22,10),(22,17)]:d.rectangle((x,y,x+4,y+4),fill=accent)
  d.line((10,14,19,14),fill=dark,width=2)
 elif b==5:
  d.polygon([(4,16),(12,8),(22,7),(28,16),(22,25),(12,23)],fill=mid);d.line((10,14,14,10,20,10),fill=accent,width=2);d.line((10,20,20,23,24,19),fill=hi,width=2)
 elif b==6:
  d.polygon([(2,11),(10,13),(8,7),(18,11),(23,8),(29,16),(23,23),(13,23),(5,18)],fill='#b64a43');d.polygon([(10,16),(19,12),(25,16),(19,21)],fill='#ffad58');d.line((17,16,22,16),fill='#ffe4a0',width=2)
 else:
  d.line((2,18,10,12,13,19,20,11,29,15),fill=dark,width=6);d.line((2,18,10,12,13,19,20,11,29,15),fill=accent,width=2)
 if f:d.rectangle((15,15,17,17),fill=accent)
 return im
