#!/usr/bin/env python3
"""Original authored indexed organic motifs. Never reads third-party images.
0 transparent;1 outline;2 shade;3 body;4 light;5 muted secondary inclusion.
"""
from pathlib import Path
from PIL import Image,ImageDraw
import json,hashlib,math
R=Path(__file__).resolve().parents[1];D=R/'assets/cave';frames=[]
for family in range(4):
 for v in range(8):
  im=Image.new('L',(24,24));d=ImageDraw.Draw(im);w=5+v%4;h=3+(v//2)%3;cx=12;cy=12
  if family in (0,1):
   # Asymmetrical domed/fan cap with hanging rim, darker undercut and gills.
   if family==0:
    d.polygon([(cx-w,cy),(cx-w+2,cy-h+1),(cx-1,cy-h-1),(cx+3,cy-h),(cx+w,cy-1),(cx+w-1,cy+2),(cx-w+1,cy+2)],fill=1)
    d.polygon([(cx-w+1,cy-1),(cx-2,cy-h),(cx+2,cy-h+1),(cx+w-1,cy)],fill=3)
   else:
    d.polygon([(cx-w,cy),(cx-w+2,cy-2),(cx+1,cy-h),(cx+w,cy-1),(cx+w-1,cy+2),(cx-w+2,cy+1)],fill=1)
    d.polygon([(cx-w+2,cy-1),(cx,cy-h+1),(cx+w-1,cy-1),(cx+w-2,cy)],fill=3)
   d.line((cx-w+2,cy+1,cx+w-2,cy+1),fill=2)
   for x in range(cx-w+3,cx+w-1,3):d.point((x,cy+1),fill=5)
   d.line((cx-w+3,cy-h+2,cx-1,cy-h+1),fill=4)
   for x,y in [(cx+2,cy-2),(cx-2-v%2,cy-1)]:d.line((x,y,x+1,y),fill=5 if v&1 else 4)
   d.point((cx+w-2,cy),fill=2)
  elif family==2:
   # Ribbed spore head, not a uniformly filled circle. Dark crescent right.
   rr=4+v%3;d.ellipse((cx-rr,cy-rr*2+1,cx+rr,cy+1),fill=1)
   d.ellipse((cx-rr+1,cy-rr*2+2,cx+rr-1,cy),fill=2)
   d.polygon([(cx-rr+2,cy-rr),(cx-1,cy-rr*2+2),(cx+2,cy-rr),(cx,cy)],fill=3)
   d.line([(cx-rr+2,cy-rr),(cx-2,cy-rr*2+3),(cx,cy-rr*2+3)],fill=4)
   for j in range(3):
    x=cx-2+(j*3+v)%6;y=cy-rr*2+3+(j*3+v)%max(3,rr*2-3);d.line((x,y,x+1,y),fill=5 if j!=1 else 4)
   d.line((cx,cy+1,cx-1,cy+3),fill=2)
  else:
   # Frond fan: pinnate leaflets separated by transparent negative spaces.
   d.line((cx,cy+2,cx-2,cy-9),fill=2)
   for j in range(4):
    yy=cy-j*2;span=5-j+(v+j)%2
    d.line((cx-j//2,yy,cx-span,yy-2),fill=3)
    d.line((cx-j//2,yy,cx+span-1,yy-3),fill=2)
    d.line((cx-span,yy-2,cx-span+1,yy-3),fill=4)
    if j%2==0:d.point((cx+span-1,yy-3),fill=3)
  frames.append(im)
b=b''.join(im.tobytes()for im in frames);(D/'organic53.idx').write_bytes(b)
pal=[(0,0,0,0),(21,27,33,255),(52,77,79,255),(77,133,139,255),(139,187,178,255),(139,113,146,255)]
sheet=Image.new('RGBA',(8*24,4*24))
for i,f in enumerate(frames):
 im=Image.new('RGBA',f.size);im.putdata([pal[x]for x in f.tobytes()]);sheet.paste(im,((i%8)*24,(i//8)*24))
sheet.save(D/'organic53.png')
manifest=dict(version='0.53.0',file='organic53.idx',frames=32,size=[24,24],families=['domed-cap','bracket-cap','ribbed-spore-head','pinnate-frond'],variants_per_family=8,sha256=hashlib.sha256(b).hexdigest(),origin='Original authored geometry only; no external image input; colours supplied by living plant state')
(D/'organic53-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n');print('PASS53 authored32organic motifs/bounded6indices/noexternalinput')
