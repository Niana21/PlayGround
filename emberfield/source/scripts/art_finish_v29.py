"""Material-specific pixel edits for existing silhouettes and loops.
Not a claim that all anatomies are new. No blur, resampling gradients or noise.
Rim selection is silhouette-aware; structural marks are authored per material.
"""
from PIL import Image,ImageDraw,ImageColor
from pathlib import Path
import math,json
from art_actors import ENEMIES
from art_materials_v29 import P,export,leaves

def mix(a,b,k):return tuple(round(x*(1-k)+y*k) for x,y in zip(a,b))
def fire(f):
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 d.polygon([(3,26),(7,22),(25,22),(29,26),(24,29),(8,29)],fill='#3b2734')
 d.line((7,28,23,28),fill='#714043')
 for n,(x,peak,w) in enumerate([(7,15,3),(13,7,4),(20,11,4),(26,19,2)]):
  phase=(f+n*2)%6;lean=[-2,-1,1,2,1,-1][phase];y=peak+[1,0,-2,-1,0,1][phase]
  d.polygon([(x-w,26),(x-w,21),(x-1,y+5),(x+lean,y),(x+2,y+5),(x+w,22),(x+w-1,26)],fill='#975047')
  d.polygon([(x-w+1,25),(x,y+6),(x+lean,y+3),(x+1,y+8),(x+w-1,24)],fill='#d88b55')
  d.polygon([(x-1,25),(x,y+10),(x+2,24)],fill='#efd39a')
 for n in range(3):
  x=8+n*8+[-1,0,1,1,0,-1][(f+n)%6];y=15-(f+n*2)%7
  d.line((x,y,x,y+1),fill='#edb576' if n%2 else '#c47a50')
 return export(im)
def ground(b,v):
 c=P[b];im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 if v<2:
  # Thin low-contrast growth/cast-free decals, not noisy opaque round plates.
  for x,y,r in [(8,15,6),(17,11,8),(23,21,6)]:
   if b in (0,3,5):
    d.polygon([(x-r,y),(x-2,y-r//2),(x+r,y-1),(x+r-2,y+3),(x-3,y+4)],fill=(*ImageColor.getrgb(c[3]),170))
    d.line((x-r+2,y,x+1,y-1),fill=(*ImageColor.getrgb(c[4]),170))
   else:
    d.line((x-r,y,x-2,y-3,x+r,y),fill=(*ImageColor.getrgb(c[3]),170));d.line((x-2,y+2,x+r-2,y+2),fill=(*ImageColor.getrgb(c[1]),170))
 elif v==2:
  for x,y in [(7,12),(19,8),(24,24),(11,25)]:
   d.polygon([(x-2,y),(x,y-1),(x+3,y),(x+2,y+2),(x-2,y+2)],fill=c[2]);d.line((x-1,y,x+1,y),fill=c[4])
   if b in (0,3,5):d.line((x,y-1,x-1,y-5),fill=c[4])
 else:
  pts=[(16,4),(25,7),(28,16),(24,25),(15,28),(6,24),(4,15),(8,7),(16,4)]
  d.line(pts,fill=(*ImageColor.getrgb(c[3]),170));d.line((12,10,21,16,13,23,12,10),fill=(*ImageColor.getrgb(c[4]),170))
 return export(im)
def kind_family(k):
 if any(k.startswith(h+'_') for h in ['player','seer','reaver']):return 'hero',0
 if k.startswith('enemy_'):i=int(k.split('_')[1])
 else:
  matches=[i for i,n in enumerate(ENEMIES) if k.startswith(n+'_')]
  if not matches:return None,None
  i=matches[0]
 if i in [2,10,20,26,34,36]:return 'plate',i
 if i in [3,18,31]:return 'bark',i
 if i in [4,7,16,22,28,32,37]:return 'wing',i
 if i in [5,6,8,12,24,25,30,35]:return 'flesh',i
 if i in [33,38]:return 'metal',i
 return 'cloth',i

def finish(key,im):
 if key.startswith('prop_'):return im
 if key.startswith('ground_'):
  _,b,v=key.split('_');return ground(int(b),int(v))
 if key.startswith('fire_'):return fire(int(key.rsplit('_',1)[1]))
 if key in ['solid','glow','shadow','shadow_hover','shadow_low','shadow_prop'] or key.startswith(('danger_','player_hurt_')) or key=='player_ward':return im
 if key.startswith(('nova_wave_','supernova_wave_')):return im # production contour owns their final mask
 small=im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST).convert('RGBA');base=small.copy();w,h=small.size
 family,idx=kind_family(key)
 prop=key.startswith('prop_')
 if prop:
  _,biome,variant=key.split('_');biome=int(biome);variant=int(variant)
  family=['bark','stone','ice','cloth','stone','shell','stone','metal'][biome];idx=biome
 ramp=P[(max(0,idx-18)//2)%8 if family and not prop and idx is not None and 18<=idx<34 else idx%8 if prop else 0]
 # Selective coloured contour and cool ambient underside. Preserve alpha exactly.
 for y in range(h):
  for x in range(w):
   p=base.getpixel((x,y))
   if not p[3]:continue
   a=p[3];rgb=p[:3]
   top=(y==0 or base.getpixel((x,y-1))[3]==0)
   left=(x==0 or base.getpixel((x-1,y))[3]==0)
   bottom=y==h-1 or base.getpixel((x,y+1))[3]==0
   if (top or left) and x<w*.7 and y<h*.82:
    if max(rgb)<55:rgb=mix(rgb,ImageColor.getrgb(ramp[3]),.30)
    elif max(rgb)<215:rgb=mix(rgb,(205,204,168),.16)
   elif bottom and max(rgb)>55:rgb=mix(rgb,(27,33,47),.20)
   small.putpixel((x,y),(*rgb,a))
 layer=Image.new('RGBA',(w,h));d=ImageDraw.Draw(layer)
 def line(points,c):d.line([(round(x*w/32),round(y*h/40)) for x,y in points],fill=c)
 if family=='hero':
  hero=key.split('_')[0];pose=key.split('_')[1];f=int(key.rsplit('_',1)[1])
  bob=[0,-1,0,0,-1,0][f%6] if pose=='walk' else [0,0,-1,0][f%4]
  lean=[-1,-1,1,0][f%4] if pose=='attack' else [1,2,2,1][f%4] if pose=='dash' else 0
  def hl(points,c):line([(x+lean,y+bob) for x,y in points],c)
  trim={'player':('#778f85','#b0b997','#273c43'),'seer':('#9d91a3','#c1b6b6','#3b334c'),'reaver':('#a2838d','#c9b19d','#422c3c')}[hero]
  hl([(10,12),(11,9),(14,7)],trim[0]);hl([(8,18),(10,17),(11,18)],trim[1])
  hl([(21,20),(23,21)],trim[0]);hl([(12,27),(14,27)],'#c8ad7d')
  hl([(8,29),(10,30),(10,32)],trim[0]);hl([(20,28),(21,30)],trim[2])
  for x,y in [(12,21),(14,23),(16,25)]:hl([(x,y),(x,y)],'#b2a282')
  if hero=='seer':
   # Printed leaves of the spellbook, not bright undifferentiated pages.
   yy=27-([0,2,4,1][f%4] if pose=='attack' else 0)+bob
   line([(7,yy-2),(10,yy-2)],'#716b76');line([(18,yy-1),(21,yy-2)],'#776775')
 elif family in ['plate','metal']:
  line([(10,20),(14,18),(17,20)],ramp[6]);line([(11,22),(15,23),(18,22)],ramp[4])
  line([(19,24),(20,28),(19,30)],ramp[1]);line([(12,28),(15,29)],'#b0a28b')
 elif family=='bark':
  line([(10,19),(12,22),(11,26),(13,29)],ramp[4]);line([(19,20),(18,24),(20,28)],ramp[1]);line([(12,21),(12,23)],ramp[5])
 elif family=='cloth':
  line([(10,22),(12,25),(10,30)],ramp[4]);line([(20,23),(18,27),(20,30)],ramp[1]);line([(11,29),(13,30)],ramp[5])
 elif family=='flesh':
  line([(10,20),(12,18),(15,19)],ramp[5]);line([(19,22),(21,25),(20,27)],ramp[1]);line([(11,28),(14,29),(17,28)],ramp[4])
 elif family=='wing':
  line([(5,19),(9,21),(12,19)],ramp[4]);line([(20,19),(23,22),(27,20)],ramp[3]);line([(13,25),(15,27)],ramp[5])
 elif prop:
  line([(9,21),(12,19),(15,20)],ramp[5]);line([(20,25),(19,29),(22,31)],ramp[2])
 # Fixed semantic details are clipped to existing opaque material, never cutouts.
 for y in range(h):
  for x in range(w):
   p=layer.getpixel((x,y));q=base.getpixel((x,y))
   if p[3] and q[3]==255 and max(q[:3])>24:small.putpixel((x,y),p)
 return export(small)
def packed(root):
 root=Path(root);changed={}
 for page in ['atlas','actions']:
  path=root/f'assets/sprites/{page}.png';im=Image.open(path).convert('RGBA');meta=json.loads((root/f'assets/sprites/{page}.json').read_text());n=0
  for key,(x,y,w,h) in meta.items():
   old=im.crop((x,y,x+w,y+h));new=finish(key,old)
   assert new.size==old.size,key
   if new.tobytes()!=old.tobytes():n+=1
   im.paste(new,(x,y))
  im.save(path);changed[page]=n
 return changed
