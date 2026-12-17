"""Final-grid semantic pixel details, not a final image filter.
Heroes are replaced by54 newly drawn poses. Props and creatures preserve their
silhouettes, with named material marks clipped to actual opaque colour planes.
"""
from PIL import Image,ImageDraw,ImageColor
from pathlib import Path
import json
from art_materials_v30 import GRAIN,stamp,blend,rgb,export,P
from art_finish_v29 import kind_family
from art_heroes_v30 import pose,shadow
from art_actors import ENEMIES

def prop_detail(im,b,v):
 small=im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST);base=small.copy();layer=Image.new('RGBA',small.size);d=ImageDraw.Draw(layer)
 w,h=small.size;c=P[b]
 def pt(p):return (round(p[0]*w/32),round(p[1]*h/40))
 def line(pts,color):d.line([pt(p) for p in pts],fill=color)
 def dot(p,color):d.point(pt(p),fill=color)
 # Exact authored materials and marked locations; no cross-material speckle pass.
 if (b,v) in [(0,0),(3,0),(3,2),(5,3)]:
  cap='#729c7f' if b in [0,5] else '#b18c95';gill='#b5b399' if b in [0,5] else '#bd9fa0';deep='#263c3c' if b in [0,5] else '#4c3447'
  coords={ (0,0):[(17,18,12),(6,26,5),(26,29,5)],(3,0):[(15,21,12),(25,30,5)],(3,2):[(7,25,5)],(5,3):[(15,18,12)] }[(b,v)]
  for x,y,r in coords:
   for pts in [[(x-r+4,y-3),(x-r+6,y-4),(x-r+8,y-3)],[(x+3,y-6),(x+6,y-5)],[(x-3,y-7),(x-2,y-8)]]:line(pts,cap)
   for xx in range(x-r+3,x+r-2,3):line([(xx,y+1),(xx+1,y+2)],gill)
   line([(x-1,y+7),(x,y+5),(x,y+9)],deep);line([(x+1,y+10),(x+1,y+12)],gill)
 elif (b,v)==(0,1):
  for x,y in [(9,24),(17,17),(24,27),(10,31),(22,32),(16,24)]:line([(x-2,y),(x,y-1),(x+1,y)],'#6e8d64');line([(x,y+1),(x+1,y+2)],'#243c31')
 elif (b,v) in [(0,2),(3,2),(6,3),(2,3)]:
  for x,y in [(12,25),(19,22),(14,31),(23,26)]:line([(x,y),(x+1,y+3),(x,y+5)],c[1]);line([(x-1,y),(x-1,y+2)],c[5])
  if b==0:
   line([(5,28),(8,27),(10,30),(9,33),(6,35),(4,32),(5,29)],'#b6a271');line([(7,30),(8,31),(7,32)],'#d0bc88')
 elif (b,v)==(0,3):
  for x,y in [(10,19),(18,9),(22,22),(12,28),(24,26)]:line([(x-3,y),(x-1,y-2),(x+2,y-1),(x+3,y+1)],'#749360');line([(x-2,y+2),(x,y+3)],'#25392c')
 elif b in [1,4,6] and v in [0,2] or (b,v) in [(2,1),(7,1)]:
  for x,y in [(12,18),(18,25),(11,30),(20,11)]:
   line([(x,y),(x+2,y-1),(x+4,y)],c[4]);line([(x+1,y+1),(x+3,y+1)],c[2])
  if v==0 and b in [1,6]:line([(11,31),(13,30),(15,31)],c[6]);line([(20,16),(19,20),(21,23)],c[2])
 elif (b,v) in [(1,1),(5,2)]:
  line([(9,24),(9,29),(11,32)],c[5]);line([(18,22),(20,25),(20,30)],c[2]);line([(13,21),(16,21)],c[4]);line([(12,32),(16,33),(18,32)],c[4]);line([(14,26),(16,27),(14,28)],c[6])
 elif (b,v)==(1,3):
  for x,y in [(16,13),(17,24),(7,20),(25,15)]:line([(x,y),(x,y+3)],'#acc08b');dot((x+1,y+3),'#354d3d')
 elif b==2:
  for x,y in [(8,24),(19,13),(25,30)]:line([(x,y),(x+1,y+5),(x,y+8)],c[4]);line([(x-1,y),(x-1,y+4)],c[6]);dot((x,y+2),c[9])
  if v==2:line([(13,17),(15,16),(18,17)],c[6]);line([(19,29),(18,32)],c[4])
 elif (b,v)==(3,1):
  for x,y in [(11,18),(19,6),(25,18)]:line([(x-4,y),(x-1,y-1),(x+1,y)],c[5]);line([(x-4,y+3),(x-1,y+2)],c[3])
 elif (b,v)==(3,3):
  for x,y in [(9,6),(22,12),(14,16)]:line([(x-1,y),(x-1,y+4)],'#bd9b8b');dot((x+1,y+5),'#483b43')
 elif (b,v)==(4,1):line([(15,7),(15,10),(14,11)],'#e1c9a0');line([(18,8),(18,10)],'#9d8b7d');line([(15,18),(15,27)],c[5]);line([(17,16),(18,29)],c[2])
 elif (b,v)==(4,3):
  line([(12,18),(15,16),(20,17)],'#d0c2a7');line([(11,26),(12,28),(14,28)],'#8f857c');line([(21,25),(20,28),(19,29)],'#8e8279');line([(18,16),(17,19),(19,21)],'#81786d')
  for x in [14,17,20]:line([(x,31),(x,34)],'#5b5557');dot((x-1,31),'#c7b99e')
 elif (b,v)==(5,0):
  for x,y in [(8,23),(16,26),(24,20)]:line([(x-1,y),(x-1,y+5)],c[5]);line([(x+1,y+3),(x+2,y+1)],c[4]);dot((x-3,y-10),c[6])
 elif (b,v)==(5,1):
  for x,y in [(11,27),(16,23),(20,29)]:line([(x,y),(x+1,y+6)],c[6]);line([(x+2,y+2),(x+2,y+5)],c[2])
 elif (b,v)==(6,1):
  for x,y in [(14,21),(21,32),(9,30)]:line([(x,y),(x+3,y-1),(x+5,y+1)],c[4]);dot((x+1,y+2),c[2]);line([(x-1,y),(x,y+2)],'#d89e67')
 elif b==7:
  for x,y in [(12,17),(14,26),(21,33)]:line([(x,y),(x+3,y)],c[6]);line([(x,y+2),(x+2,y+2)],c[2])
  if v==0 or v==2:
   for y in [14,22,30]:line([(12,y),(15,y)],'#d7c9a4');line([(21,y+1),(21,y+2)],c[1])
  elif v==3:line([(15,13),(15,21)],c[9]);line([(17,15),(18,25)],c[4])
 # Clip only material plane details. Black outlines/voids and alpha stay intact.
 for y in range(h):
  for x in range(w):
   q=base.getpixel((x,y));p=layer.getpixel((x,y))
   if p[3] and q[3]==255 and max(q[:3])>40:small.putpixel((x,y),p)
 return export(small)

def creature_detail(key,im):
 family,idx=kind_family(key)
 if family is None or family=='hero':return im
 sm=im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST);base=sm.copy();w,h=sm.size
 # Local marks are clipped to a medium-value plane; emissive warnings/eyes intact.
 allowed={p[:3] for p in base.getdata() if p[3]==255 and 48<max(p[:3])<155 and max(p[:3])-min(p[:3])<80}
 if not allowed:return im
 # Material-specific texture uses colours derived from each plane, not a biome
 # palette splashed across every species. Strokes follow anatomy, not sprite grid.
 kind={'plate':'metal','metal':'metal','bark':'wood','wing':'cloth','flesh':'earth','cloth':'cloth'}[family]
 centers={'plate':[(.40,.51),(.56,.63)],'metal':[(.39,.42),(.45,.65)],'bark':[(.32,.40),(.51,.59)],'wing':[(.26,.46),(.62,.46)],'flesh':[(.36,.49),(.51,.60)],'cloth':[(.34,.52),(.56,.64)]}[family]
 for fx,fy in centers:
  xx=int(w*fx);yy=int(h*fy);p=base.getpixel((xx,yy))
  if p[:3] not in allowed:
   choices=[(x,y) for y in range(max(0,yy-2),min(h,yy+3)) for x in range(max(0,xx-2),min(w,xx+3)) if base.getpixel((x,y))[:3] in allowed]
   if not choices:continue
   xx,yy=choices[len(choices)//2];p=base.getpixel((xx,yy))
  color=p[:3];local={q for q in allowed if max(abs(a-b) for a,b in zip(q,color))<38}
  stamp(sm,xx-2,yy-2,kind,[blend(color,'#172331',1),blend(color,'#c2b99d',1,6),blend(color,'#a59b89',1,6)],allowed=local)
 return export(sm)

def finish(root):
 root=Path(root);changes={}
 for page in ['atlas','actions']:
  path=root/f'assets/sprites/{page}.png';im=Image.open(path).convert('RGBA');meta=json.loads((root/f'assets/sprites/{page}.json').read_text());counts=dict(heroes=0,props=0,creatures=0,shadows=0)
  for key,(x,y,w,h) in meta.items():
   old=im.crop((x,y,x+w,y+h));parts=key.split('_');new=old
   if parts[0] in ['player','seer','reaver'] and len(parts)==3 and parts[1] in ['walk','idle','attack','dash']:
    new=pose(parts[0],int(parts[2]),parts[1]);assert new.size==old.size,(key,new.size,old.size);counts['heroes']+=1
   elif key.startswith('prop_'):
    new=prop_detail(old,int(parts[1]),int(parts[2]));counts['props']+=new.tobytes()!=old.tobytes()
   elif key.startswith('pixel_hero_shadow_'):
    new=shadow(parts[3],int(parts[4]));counts['shadows']+=1
   else:
    new=creature_detail(key,old);counts['creatures']+=new.tobytes()!=old.tobytes()
   assert new.size==old.size,key
   im.paste(new,(x,y))
  im.save(path);changes[page]=counts
 return changes
