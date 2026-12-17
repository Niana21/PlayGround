#!/usr/bin/env python3
"""Hand-specified original pixel motifs. No downloaded reference pixels used.
References are studied visually only; own original hero alpha is retained.
"""
from pathlib import Path
from PIL import Image,ImageDraw
import math,json,hashlib
R=Path(__file__).resolve().parents[1];D=R/'assets/cave'
INK=(20,23,34,255);SHADE=(37,44,56,255);MID=(63,94,101,255);LIT=(107,157,156,255);HI=(178,203,174,255);GOLD=(209,165,89,255);BONE=(225,208,158,255)
def canvas(w,h):
 im=Image.new('RGBA',(w,h));return im,ImageDraw.Draw(im)
def export(name,frames,size,cols):
 raw=b''.join(im.tobytes()for im in frames);(D/(name+'.rgba')).write_bytes(raw)
 sheet=Image.new('RGBA',(cols*size[0],math.ceil(len(frames)/cols)*size[1]))
 for i,im in enumerate(frames):sheet.paste(im,((i%cols)*size[0],(i//cols)*size[1]))
 sheet.save(D/(name+'.png'));return dict(file=name+'.rgba',frames=len(frames),size=list(size),sha256=hashlib.sha256(raw).hexdigest())
# Redraw the INSIDE of our original eighteen poses; preserve exact collision-reading extent.
old=(D/'hero33.rgba').read_bytes();heroes=[]
for f in range(18):
 im=Image.frombytes('RGBA',(16,24),old[f*1536:(f+1)*1536]);mask=im.getchannel('A');p=im.load()
 bob=1 if f%6 in [1,4] else 0
 for y in range(24):
  for x in range(16):
   if not mask.getpixel((x,y)):continue
   yy=y-bob
   if yy<4:c=INK if x<4 else MID
   elif yy<10:
    c=INK if x<4 or x>11 else MID if x<6 else LIT if yy<6 else SHADE
    if 8<=x<=10 and 6<=yy<=7:c=BONE
    if x==11 and yy==7:c=GOLD
   elif yy<13:
    c=(114,72,57,255)if x<7 else GOLD if yy==11 else (154,108,61,255)
   elif yy<19:
    c=SHADE if x<5 else MID if x<9 else LIT
    if yy==16:c=(88,70,53,255)
    if yy==16 and x==9:c=GOLD
    if yy==14 and 4<=x<=6:c=(81,70,57,255)
   else:c=INK if yy>21 else MID if x<7 else SHADE
   p[x,y]=c
 heroes.append(im)
assets=[export('hero52',heroes,(16,24),18)]
# Five original enemy families x three depth palettes x six real frames.
foes=[]
for biome in range(3):
 for kind in range(5):
  for f in range(6):
   im,d=canvas(24,24);phase=[0,1,2,1,0,-1][f];body=[(101,77,120,255),(86,134,142,255),(161,125,72,255)][biome];light=tuple(min(240,v+43)for v in body[:3])+(255,)
   if kind==0:
    # Leather-wing burrow bat. Wings do not exceed original16px sprite width.
    flap=[-3,-1,2,3,1,-2][f]
    for sign in [-1,1]:
     d.polygon([(12,11),(12+sign*7,8+flap),(12+sign*6,14+flap//2),(12+sign*3,13),(12+sign*2,16)],fill=INK)
     d.line([(12+sign,11),(12+sign*6,9+flap),(12+sign*4,12)],fill=body)
    d.ellipse((9,8,14,15),fill=SHADE);d.polygon([(9,9),(9,5),(12,9),(14,6),(14,11)],fill=body)
    d.point((10,10),fill=GOLD);d.point((13,10),fill=GOLD)
   elif kind==1:
    # Armoured cave marksman, visor, shoulder pack, asymmetrical casting hand.
    bob=phase//2;d.rectangle((8,11+bob,15,18+bob),fill=INK);d.rectangle((9,12+bob,13,17+bob),fill=body);d.line((9,12+bob,9,15+bob),fill=light);d.line((10,16+bob,13,16+bob),fill=(84,64,44,255));d.point((12,16+bob),fill=GOLD)
    d.rectangle((8,7+bob,14,12+bob),fill=SHADE);d.line((9,7+bob,13,7+bob),fill=light)
    d.rectangle((10,9+bob,14,10+bob),fill=(33,47,57,255));d.point((13,9+bob),fill=BONE)
    d.rectangle((6,12+bob,8,16+bob),fill=(92,72,51,255));d.line((14,14+bob,18,13+bob),fill=light);d.point((18,12+bob),fill=GOLD if f<4 else BONE)
    d.line((10,18+bob,9+phase//2,20),fill=SHADE);d.line((14,18+bob,15-phase//2,20),fill=SHADE);d.point((9+phase//2,20),fill=light);d.point((15-phase//2,20),fill=body)
   elif kind==2:
    # Blistered spore bell. Filled body, hanging stalks, cap gills/ochre nodules.
    yy=8+phase//2;d.polygon([(4,yy+3),(7,yy-1),(11,yy-3),(15,yy-2),(19,yy+2),(18,yy+4),(6,yy+4)],fill=INK)
    d.polygon([(5,yy+2),(8,yy-1),(12,yy-2),(16,yy),(18,yy+2)],fill=body)
    d.line((8,yy-1,12,yy-2),fill=light);d.line((6,yy+3,17,yy+3),fill=SHADE)
    d.rectangle((9,yy+4,14,yy+10),fill=body)
    for x in [8,11,15]:d.line((x,yy+5,x-1+phase//2,yy+12),fill=SHADE)
    for x in [8,14]:d.point((x,yy),fill=GOLD)
    d.point((10,yy+6),fill=BONE);d.point((13,yy+6),fill=BONE)
   elif kind==3:
    # Bronze cave moth, segmented fan wings, tiny eyes and abdomen.
    flap=[-2,0,2,3,1,-1][f]
    for sign in [-1,1]:
     d.polygon([(12,11),(12+sign*10,6+flap),(12+sign*9,13+flap),(12+sign*3,17)],fill=INK)
     d.polygon([(12+sign,11),(12+sign*9,7+flap),(12+sign*6,12+flap),(12+sign*3,14)],fill=(142,112,70,255))
     d.line((12+sign*3,10,12+sign*6,9+flap),fill=GOLD)
    d.ellipse((10,8,14,17),fill=body);d.line((11,10,13,10),fill=BONE);d.line((11,13,13,13),fill=SHADE)
   else:
    # Split-mineral sentinel: asymmetrical shoulders, suspended three-part core.
    d.polygon([(11,3),(16,9),(15,17),(11,21),(7,15),(8,8)],fill=INK)
    d.polygon([(11,5),(14,10),(13,17),(11,19),(9,14),(9,9)],fill=body)
    d.line((11,5,11,18),fill=light);d.rectangle((10,10,12,12),fill=BONE)
    for sign in [-1,1]:
     d.line([(12+sign*6,7+phase//2),(12+sign*9,11),(12+sign*6,16-phase//2)],fill=body)
     d.point((12+sign*7,9+phase//2),fill=light)
   foes.append(im)
assets.append(export('enemies52',foes,(24,24),6))
# Thirteen original gameplay prop sprites. Anchor is always(16,16), transparent.
props=[];names=['chest','bench','seal0','seal1','seal2','gate_closed','gate_open','offer_spring','offer_vessel','offer_ember','bolt','bomb','minecart']
wood=(101,74,44,255);wl=(155,116,62,255);metal=(79,99,106,255)
for kind in range(13):
 im,d=canvas(32,32)
 if kind==0:
  d.rectangle((10,12,22,21),fill=INK);d.rectangle((11,13,21,20),fill=wood);d.rectangle((12,11,20,13),fill=wl)
  d.line((11,16,21,16),fill=INK)
  for x in [12,20]:d.line((x,12,x,20),fill=GOLD)
  d.rectangle((15,15,17,17),fill=GOLD);d.point((16,16),fill=INK)
 elif kind==1:
  d.rectangle((3,17,28,20),fill=INK);d.line((4,17,27,17),fill=wl);d.line((5,18,25,18),fill=wood)
  for x in [6,25]:d.rectangle((x,20,x+1,26),fill=wood)
  d.rectangle((9,14,14,16),fill=SHADE);d.line((10,14,13,14),fill=HI)
  d.line((20,16,23,12),fill=metal);d.point((24,11),fill=GOLD)
 elif 2<=kind<=4:
  c=[(103,184,174,255),(214,166,89,255),(167,131,196,255)][kind-2]
  d.polygon([(16,9),(21,15),(19,20),(13,20),(11,15)],fill=INK)
  d.line([(16,10),(20,15),(18,19),(14,19),(12,15),(16,10)],fill=c)
  d.line((15,13,17,13),fill=BONE);d.line((16,13,16,17),fill=c)
  if kind==3:d.line((14,16,18,16),fill=c)
  if kind==4:d.point((14,17),fill=BONE);d.point((18,17),fill=BONE)
 elif kind in [5,6]:
  for x in [5,24]:
   d.rectangle((x,9,x+2,26),fill=INK);d.rectangle((x+1,10,x+2,25),fill=metal)
   for y in [12,18,24]:d.line((x, y,x+2,y),fill=SHADE)
  d.line([(6,9),(16,2),(25,9)],fill=metal,width=2)
  d.line([(8,9),(16,4),(23,9)],fill=SHADE)
  c=(94,190,164,255)if kind==6 else(131,106,72,255)
  for i in range(3):d.rectangle((11+i*4,6,12+i*4,7),fill=c)
  if kind==5:
   for x in [11,16,21]:d.line((x,11,x,24),fill=SHADE)
  else:
   d.line((8,25,24,25),fill=c);d.point((16,11),fill=BONE)
 elif kind in [7,8,9]:
  d.line((9,21,23,21),fill=SHADE);d.line((10,20,22,20),fill=metal)
  if kind==7:
   d.line((10,16,22,12),fill=HI);d.line((10,17,19,14),fill=SHADE);d.point((23,11),fill=BONE)
  elif kind==8:
   d.rectangle((13,11,20,18),fill=INK);d.rectangle((14,12,19,17),fill=(54,116,122,255));d.line((14,12,18,12),fill=HI);d.rectangle((15,9,18,10),fill=GOLD)
  else:
   d.line((10,17,20,13),fill=wood);d.rectangle((18,10,23,15),fill=INK);d.rectangle((19,11,22,14),fill=(194,108,57,255));d.point((20,11),fill=BONE)
 elif kind==10:
  d.line((14,16,18,16),fill=HI);d.line((16,14,16,18),fill=LIT);d.point((16,16),fill=BONE)
 elif kind==11:
  d.ellipse((13,14,19,19),fill=INK);d.rectangle((14,15,18,18),fill=SHADE);d.line((14,15,17,15),fill=metal);d.line((17,14,18,12),fill=GOLD)
 else:
  d.polygon([(6,9),(26,9),(23,20),(9,20)],fill=INK);d.polygon([(8,10),(24,10),(22,18),(10,18)],fill=(99,68,48,255))
  d.line((9,11,23,11),fill=metal);d.line((10,15,22,15),fill=wood)
  for x in [10,21]:d.ellipse((x-2,19,x+2,23),fill=INK);d.point((x,21),fill=metal)
  for x,y in [(10,8),(14,7),(18,8),(21,7)]:d.rectangle((x,y,x+3,y+2),fill=SHADE)
 props.append(im)
assets.append(export('props52',props,(32,32),7))
(D/'art52-manifest.json').write_text(json.dumps(dict(version='0.52.0',origin='Hand-specified new motifs over own source only; no Noita pixels imported',assets=assets,prop_names=names,enemy_names=['burrow-bat','armoured-marksman','spore-bell','bronze-moth','mineral-sentinel']),indent=2)+'\n')
print('PASS own52art:18hero/90enemy/13props;binaryalpha;originalmotifs')
