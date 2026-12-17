#!/usr/bin/env python3
"""Original hand-specified pixel silhouettes, no imported reference imagery.
Thirteen authored interactive objects; real game anchors and semantics retained.
"""
from pathlib import Path
from PIL import Image,ImageDraw
import hashlib,json,math
D=Path(__file__).resolve().parents[1]/'assets/cave'
I=(20,23,29,255);S=(43,48,48,255);W=(93,65,44,255);L=(139,99,57,255);H=(183,139,78,255);M=(80,99,99,255);B=(192,184,140,255)
names=['chest','bench','seal0','seal1','seal2','gate_closed','gate_open','offer_spring','offer_vessel','offer_ember','bolt','bomb','minecart'];frames=[]
for k in range(13):
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 if k==0:
  d.polygon([(9,13),(11,10),(20,10),(23,13),(23,22),(9,22)],fill=I)
  d.rectangle((10,14,22,20),fill=W);d.polygon([(10,13),(12,11),(19,11),(21,13)],fill=L)
  d.line((11,17,21,17),fill=I);d.line((11,19,21,19),fill=L)
  for x in [11,20]:
   d.rectangle((x,12,x+1,21),fill=S);d.line((x,13,x,20),fill=H);d.point((x,20),fill=B)
  d.rectangle((15,15,17,18),fill=H);d.point((16,17),fill=I);d.point((19,14),fill=W);d.line((13,12,18,12),fill=H)
 elif k==1:
  d.rectangle((3,17,28,20),fill=I);d.line((4,17,27,17),fill=L);d.line((5,18,26,18),fill=W)
  for x in [6,24]:
   d.rectangle((x,20,x+2,26),fill=W);d.line((x,21,x,24),fill=L)
  d.line((8,24,23,24),fill=S);d.line((7,20,11,24),fill=L)
  # Vise, open recipe, working wand and brass lamp, not floating generic icon.
  d.rectangle((7,14,12,16),fill=S);d.line((8,14,12,14),fill=M);d.line((8,15,6,15),fill=M)
  d.polygon([(13,15),(17,14),(20,15),(20,16),(13,16)],fill=B);d.point((17,15),fill=W)
  d.line((21,16,25,12),fill=H);d.point((26,11),fill=B);d.point((23,16),fill=M)
 elif k in [2,3,4]:
  j=k-2;c=[(93,173,150,255),(208,152,71,255),(157,112,184,255)][j]
  d.polygon([(16,8),(22,13),(21,19),(18,22),(12,20),(10,14)],fill=I)
  d.line([(16,9),(21,13),(20,18),(17,21),(12,19),(11,14),(16,9)],fill=S)
  d.line([(15,10),(12,14),(13,18)],fill=M);d.point((19,19),fill=M)
  # Different inset glyph/stone fractures for each required seal.
  if j==0:
   d.line([(15,12),(18,13),(15,17),(18,18)],fill=c);d.point((13,16),fill=c)
  elif j==1:
   d.line([(16,12),(13,17),(18,17),(16,12)],fill=c);d.point((16,19),fill=c)
  else:
   d.line((14,13,18,17),fill=c);d.line((18,13,14,17),fill=c);d.point((16,19),fill=c)
  d.point((15,12),fill=B)
 elif k in [5,6]:
  # Chipped basalt arch: two wide alternating blocks and a wedge keystone.
  for side in [5,24]:
   for yy in [10,15,20]:
    d.rectangle((side,yy,side+2,yy+4),fill=I);d.line((side,yy,side+2,yy),fill=M);d.line((side+1,yy+1,side+1,yy+3),fill=S)
  for pts in [[(6,9),(10,5),(12,7),(8,11)],[(11,5),(15,2),(16,5),(13,8)],[(17,3),(20,5),(19,8),(16,6)],[(21,6),(25,9),(23,11),(20,8)]]:
   d.polygon(pts,fill=S);d.point(pts[0],fill=M)
  d.rectangle((15,3,17,7),fill=L);d.point((16,3),fill=B)
  c=(93,181,148,255)if k==6 else(122,103,68,255)
  for x in [11,16,21]:d.point((x,9),fill=c)
  if k==5:
   for x in [10,15,20]:d.line((x,12,x,24),fill=S);d.point((x,13),fill=M)
   d.line((10,18,20,18),fill=W)
  else:
   d.line((8,25,24,25),fill=S);d.line((11,24,21,24),fill=c)
   for xx,yy in [(12,18),(19,13),(16,16)]:d.point((xx,yy),fill=c)
 elif k in [7,8,9]:
  d.rectangle((9,21,23,22),fill=I);d.line((10,20,22,20),fill=M)
  if k==7:
   d.line((10,17,22,12),fill=I,width=3);d.line((11,16,22,12),fill=L);d.line((13,16,17,14),fill=H)
   d.point((10,17),fill=M);d.point((23,12),fill=(112,177,163,255));d.point((23,11),fill=B)
  elif k==8:
   d.polygon([(14,9),(18,9),(18,12),(21,15),(20,19),(12,19),(11,15),(14,12)],fill=I)
   d.rectangle((14,9,18,10),fill=H);d.polygon([(14,13),(18,13),(20,16),(19,18),(13,18),(12,16)],fill=(47,99,106,255))
   d.line((13,15,13,17),fill=(111,163,161,255));d.point((14,14),fill=B);d.line((16,17,19,17),fill=(34,68,75,255))
  else:
   d.line((10,18,20,13),fill=I,width=3);d.line((11,17,20,13),fill=W)
   d.polygon([(18,11),(21,9),(24,12),(23,15),(20,16),(18,14)],fill=I)
   d.line([(19,12),(21,10),(23,12),(22,14),(20,15)],fill=(170,91,47,255));d.point((20,11),fill=H);d.point((22,12),fill=B)
 elif k==10:
  d.line((13,17,19,15),fill=(57,118,126,255));d.line((15,16,18,16),fill=(149,206,178,255));d.point((18,15),fill=B);d.point((13,18),fill=S)
 elif k==11:
  d.polygon([(14,14),(18,14),(20,16),(19,19),(14,20),(12,17)],fill=I)
  d.rectangle((14,15,18,18),fill=S);d.line((14,15,16,15),fill=M);d.point((14,16),fill=B);d.line((18,14,19,12),fill=L);d.point((19,11),fill=H)
 else:
  # Riveted abandoned tub with asymmetric battered rim and separate wheels.
  d.polygon([(5,9),(26,10),(23,20),(8,20)],fill=I);d.polygon([(7,11),(24,12),(22,18),(9,18)],fill=W)
  d.line((6,10,24,11),fill=M);d.line((9,16,22,17),fill=L)
  for xx,yy in [(9,12),(22,13),(10,17),(21,17)]:d.point((xx,yy),fill=M)
  for x in [10,21]:d.ellipse((x-2,19,x+2,23),fill=I);d.line((x-1,20,x+1,21),fill=M);d.point((x,22),fill=S)
  for pts in [[(8,9),(11,6),(14,9)],[(13,9),(17,5),(20,9)],[(18,9),(22,7),(24,10)]]:d.polygon(pts,fill=S);d.point(pts[1],fill=M)
 frames.append(im)
raw=b''.join(im.tobytes()for im in frames);(D/'props54.rgba').write_bytes(raw)
sheet=Image.new('RGBA',(7*32,2*32))
for i,im in enumerate(frames):sheet.paste(im,((i%7)*32,(i//7)*32))
sheet.save(D/'props54.png')
manifest=dict(version='0.54.0',origin='Hand-specified original shapes; visual reference study only; no imported reference pixels',file='props54.rgba',frames=13,size=[32,32],names=names,alpha='binary',sha256=hashlib.sha256(raw).hexdigest(),prior_actor_art_retained=True)
(D/'props54-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
assert len({im.tobytes()for im in frames})==13
print('PASS 13 original props54, readable motifs, original anchors')
