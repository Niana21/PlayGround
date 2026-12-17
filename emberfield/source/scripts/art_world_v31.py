"""Quiet material floors with irregular construction, periodic borders.
Original integer-pixel motifs; deterministic placement, no white-noise filter.
Keeps semantic wall/bank masks and atlas dimensions unchanged.
"""
from PIL import Image,ImageDraw
from pathlib import Path
import json,random
import art_materials_v30 as previous
from art_materials_v30 import P,rgb,blend,export,stamp
wall=previous.wall
bank=previous.bank
macro=previous.macro

def terrain(b):
 c=P[b];rng=random.Random(310073+b);base=rgb(c[2]);dark=blend(base,c[1],1,5);mid=blend(base,c[3],1,4);hi=blend(base,c[4],1,5)
 im=Image.new('RGBA',(256,256),base)
 def paste(tile,x,y):
  for dx in [-256,0,256]:
   for dy in [-256,0,256]:im.alpha_composite(tile,(x+dx,y+dy))
 if b in [1,4,6,7]:
  # Different course height/width and irregular broken corners prevent the old
  # equal32-square stamp carpet. Channels remain gameplay-correct elsewhere.
  heights=[37,45,39,47,42,46];assert sum(heights)==256
  yy=0
  for row,h in enumerate(heights):
   widths=[43,61,37,55,60] if row%2==0 else [61,41,57,53,44]
   x=-(row*19)%256
   for n,w in enumerate(widths):
    t=Image.new('RGBA',(w,h));d=ImageDraw.Draw(t)
    if b==1:
     # Shallow wind ripples, mostly buried rock; no bright dotted sand carpet.
     if (row+n)%3==0:
      pts=[(4,13),(12,7),(w-12,9),(w-4,19),(w-10,h-8),(9,h-6),(2,h-14)]
      d.polygon(pts,fill=mid);d.line((8,13,13,10,w-16,12),fill=hi)
      d.line((w-11,21,w-14,h-12,w-20,h-10),fill=dark)
     for y in range(8,h-2,11):
      start=5+(y+row)%7;d.line((start,y,start+9,y-2,w-8,y-1),fill=mid)
      d.line((start+4,y+3,start+12,y+2),fill=dark)
    elif b==7:
     pts=[(2,3),(w-7,3),(w-3,6),(w-3,h-5),(w-8,h-2),(4,h-2),(2,h-6)]
     d.polygon(pts,fill=mid);d.line((4,4,w-10,4),fill=hi);d.line((w-4,10,w-4,h-8),fill=dark)
     # Low contrast service traces and broken inset plates, not giant rivet grid.
     if (row+n)%2==0:d.line((8,14,w//2,14,w//2,h-12,w-9,h-12),fill=dark);d.line((8,13,17,13),fill=hi)
     if row%3==0:d.line((w-12,7,w-8,7),fill=hi)
    else:
     pts=[(4,2),(w-12,2),(w-10,5),(w-4,4),(w-2,11),(w-4,h-9),(w-9,h-3),(15,h-2),(11,h-5),(4,h-4),(2,h-15),(4,h-18)]
     color=mid if (row+n)%3 else blend(mid,base,1,3)
     d.polygon(pts,fill=color);d.line(pts[:4],fill=hi);d.line(pts[5:9],fill=dark)
     # Pressure cracks branch and stop at the block edge, not across mortar.
     cx=w-13;d.line((cx,6,cx-3,12,cx-1,18,cx-6,24),fill=dark)
     if (row+n)%2:d.line((cx-2,16,cx-9,15,cx-13,19),fill=dark)
     d.line((7,11,12,9,18,10),fill=hi);d.line((10,h-11,18,h-10,22,h-12),fill=dark)
     stamp(t,8,17,'stone',[dark,hi,color],allowed={rgb(color)})
     if b==6:d.line((w//2,5,w//2+2,8),fill=dark)
    paste(t,x,yy);x=(x+w)%256
   yy+=h
 elif b==2:
  # Unequal interlocked ice sheets: authored vector contour, altered pressure
  # boundaries, split reflections. Drawing destination pixels, no raster rotate.
  forms=[[(1,11),(8,4),(20,5),(27,1),(42,4),(47,13),(43,21),(46,30),(34,39),(17,36),(10,41),(2,31)],[(1,12),(10,4),(25,2),(39,7),(43,17),(37,24),(39,36),(26,41),(13,36),(3,30)],[(2,3),(19,2),(25,8),(39,6),(46,17),(39,31),(23,36),(15,31),(2,32),(6,18)]]
  for gy in range(6):
   for gx in range(5):
    x=gx*53+rng.randrange(-9,9);y=gy*44+rng.randrange(-6,6);ww=rng.randrange(38,57);hh=rng.randrange(33,50)
    t=Image.new('RGBA',(ww+2,hh+2));d=ImageDraw.Draw(t);pts=[(round(a*ww/48),round(v*hh/43)) for a,v in forms[(gx+gy)%3]]
    d.polygon(pts,fill=mid);d.line(pts[:5],fill=hi);d.line(pts[6:10],fill=dark)
    d.polygon([(8,12),(17,8),(ww-10,10),(ww-15,15),(14,14),(10,18)],fill=blend(mid,hi,1,3))
    d.line((ww-10,12,ww-15,18,ww-13,24,ww-22,hh-6),fill=dark)
    d.line((ww-14,20,ww-23,19,ww-27,22),fill=dark);d.line((8,hh-13,12,hh-16),fill=hi)
    paste(t,x%256,y%256)
 else:
  # Soil strata: different contours and negative space, not one repeated oval.
  contours=[[(1,7),(7,3),(17,4),(22,1),(29,5),(38,4),(43,9),(37,14),(29,14),(24,19),(15,17),(9,20),(2,14)],[(2,4),(12,3),(17,7),(25,6),(30,9),(38,9),(43,14),(32,17),(26,15),(17,20),(8,17),(1,11)],[(2,9),(9,5),(18,6),(24,3),(31,7),(38,8),(39,15),(32,18),(19,16),(12,19),(4,15)]]
  for n in range(80):
   t=Image.new('RGBA',(48,26));d=ImageDraw.Draw(t);pts=contours[n%3];plane=mid if n%4 else dark
   d.polygon(pts,fill=plane)
   if b==3:
    d.line((6,11,13,10,18,13,26,11,34,12),fill=dark);d.line((11,8,18,9),fill=hi)
    stamp(t,27,7,'peat',[dark,hi,plane],allowed={rgb(plane)})
   else:
    for xx,yy in [(6,8),(19,11),(29,7)]:stamp(t,xx,yy,'moss' if b==0 else 'earth',[dark,hi,plane],allowed={rgb(plane)},flip=n%2==0)
   if n%5==0:
    d.line((4,17,12,13,19,15,25,12,34,13),fill=dark);d.line((13,14,15,20,23,22),fill=dark)
   paste(t,rng.randrange(256),rng.randrange(256))
  for n in range(55):
   t=Image.new('RGBA',(14,11));d=ImageDraw.Draw(t)
   if b in [0,5]:
    d.line((5,9,4,4,1,2),fill=mid);d.line((6,9,9,5,12,4),fill=mid);d.line((4,3,3,2),fill=hi);d.line((9,5,10,4),fill=hi)
   else:d.line((2,5,6,4,11,6),fill=dark);d.line((5,3,8,3),fill=mid)
   paste(t,rng.randrange(256),rng.randrange(256))
 return im

def surface(b,kind):
 if kind==0:return export(terrain(b).crop((80,72,144,136)))
 return previous.surface(b,kind)

def generate_environment(root):
 images={}
 from art_environment import landmark
 for b in range(8):
  for mask in range(16):images[f'wall_{b}_{mask}']=wall(b,mask);images[f'bank_{b}_{mask}']=bank(b,mask)
  for k in range(4):images[f'surface_{b}_{k}']=surface(b,k)
  images[f'landmark_{b}']=landmark(b)
  for kind,count in [('bridge',1),('water',4),('ember',4),('shrine',2)]:
   for f in range(count):images[f'tile_{kind}_{b}_{f}']=macro(b,kind,f)
 out=Image.new('RGBA',(1024,1536));meta={}
 for i,(key,im) in enumerate(sorted(images.items())):
  assert im.size==(128,128),(key,im.size)
  x=i%16*64;y=i//16*64;out.paste(im.resize((64,64),Image.Resampling.NEAREST),(x,y));meta[key]=[x,y,64,64]
 root=Path(root);out.save(root/'assets/maps/environment.png');(root/'assets/maps/environment.json').write_text(json.dumps(meta,indent=2)+'\n');previous.old.frame_image().save(root/'assets/sprites/ui-frame.png')
 return out,meta

def finish(root):
 from art_enemies_v31 import REDRAW,draw
 from art_actors import ENEMIES
 root=Path(root);report={}
 for page in ['atlas','actions']:
  path=root/f'assets/sprites/{page}.png';im=Image.open(path).convert('RGBA');meta=json.loads((root/f'assets/sprites/{page}.json').read_text());n=0
  for key,(x,y,w,h) in meta.items():
   kind=None;state='walk';f=0
   if key.startswith('enemy_'):
    _,idx,state,f=key.split('_');kind=ENEMIES[int(idx)];f=int(f)
   else:
    for name in REDRAW:
     if key.startswith(name+'_') and key[len(name)+1:].isdigit():kind=name;f=int(key[len(name)+1:]);break
   if kind in REDRAW:
    new=draw(kind,f,state,(w,h));assert new.size==(w,h),key;im.paste(new,(x,y));n+=1
  im.save(path);report[page]=n
 return report
