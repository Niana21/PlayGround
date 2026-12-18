"""Final-world-grid raster authoring pass. No runtime fractional actor transforms.
All output pixels are authored on the 2-world-unit grid; centres and bounds align.
Scale conversion is offline nearest rasterisation, not a claim of hand-redrawn poses.
Directional frames are rasterised at logical resolution BEFORE 2x export.
"""
from PIL import Image, ImageDraw
from pathlib import Path
import json, math
from art_actors import ENEMIES

SCALES={2:1.35,3:1.9,4:.8,6:1.1,8:1.2,10:1.2,15:1.35,16:1.9,17:1.9}
def enemy_scale(i):return SCALES.get(i,1.75 if i>=34 else 1.)
def target_size(size,s):return tuple(max(4,round(v*s/4)*4) for v in size)
def raster(im,s):
 size=target_size(im.size,s)
 return im.resize((size[0]//2,size[1]//2),Image.Resampling.NEAREST).resize(size,Image.Resampling.NEAREST)
def shadow(kind):
 # Explicit scanline clusters, not an ellipse, blur or diagonal polygon fill.
 # Light comes from upper-left; cast recedes down-right. Local y grows down.
 im=Image.new('RGBA',(32,12));d=ImageDraw.Draw(im)
 rows={
 'ground':[(4,9,18),(5,8,20),(6,10,22),(7,13,24),(8,16,25),(9,20,24)],
 'hover':[(4,11,19),(5,8,22),(6,7,24),(7,9,25),(8,12,23),(9,16,21)],
 'low':[(4,6,22),(5,4,25),(6,5,27),(7,8,28),(8,13,28),(9,20,26)],
 'prop':[(4,8,20),(5,6,23),(6,8,25),(7,12,27),(8,17,28),(9,23,27)]}[kind]
 for y,x0,x1 in rows:d.line((x0,y,x1,y),fill=(18,24,32,85))
 if kind=='ground':
  for box in [(10,4,14,5),(19,4,22,5)]:d.rectangle(box,fill=(12,18,26,170))
 elif kind=='low':d.rectangle((8,4,21,5),fill=(12,18,26,170))
 elif kind=='prop':
  d.line((10,4,19,4),fill=(12,18,26,170));d.line((9,5,20,5),fill=(12,18,26,170))
 return im.resize((64,24),Image.Resampling.NEAREST)
def hero_shadow(pose,f):
 im=shadow('ground').resize((32,12),Image.Resampling.NEAREST);d=ImageDraw.Draw(im)
 # Clear generic contact rows while retaining the short cast lobe.
 d.rectangle((0,4,31,5),fill=(0,0,0,0))
 d.line((8,5,20,5),fill=(18,24,32,85))
 stride=[-2,-1,1,2,1,-1][f] if pose=='walk' else [-2,-1,1,2][f] if pose=='dash' else 0
 for x in [11+stride,20-stride]:
  toe=round(16+(x-16)*1.125)
  d.rectangle((toe-2,4,toe+2,5),fill=(12,18,26,170))
 return im.resize((64,24),Image.Resampling.NEAREST)
def scale_for(k):
 if k.startswith('enemy_'):return enemy_scale(int(k.split('_')[1]))
 if any(k.startswith(h+'_'+p+'_') for h in ['player','seer','reaver'] for p in ['walk','idle','attack','dash']):return 1.1
 for i,n in enumerate(ENEMIES):
  if k.startswith(n+'_'):return enemy_scale(i)
 if k.startswith('prop_'):return 1.25
 return 1.
def pack(images,width,height):
 out=Image.new('RGBA',(width,height));meta={};x=y=rh=0
 for k,im in sorted(images.items(),key=lambda kv:(-kv[1].height,kv[0])):
  if x+im.width>width:y+=rh;x=0;rh=0
  assert y+im.height<=height,(k,y+im.height,height)
  out.paste(im,(x,y));meta[k]=[x,y,*im.size];x+=im.width;rh=max(rh,im.height)
 return out,meta
def directional(im,s,angle):
 # Work on final logical pixels. Padding gives every orientation an even centre.
 im=raster(im,s);im=im.resize((im.width//2,im.height//2),Image.Resampling.NEAREST)
 im=im.rotate(angle,resample=Image.Resampling.NEAREST,expand=True)
 w=im.width+(im.width%2);h=im.height+(im.height%2)
 out=Image.new('RGBA',(w,h));out.paste(im,((w-im.width)//2,(h-im.height)//2))
 return out.resize((w*2,h*2),Image.Resampling.NEAREST)
def finish(root):
 root=Path(root);pages={}
 for page in ['atlas','actions']:
  im=Image.open(root/f'assets/sprites/{page}.png').convert('RGBA');meta=json.loads((root/f'assets/sprites/{page}.json').read_text())
  pieces={k:im.crop((x,y,x+w,y+h)) for k,(x,y,w,h) in meta.items()}
  images={k:raster(v,scale_for(k)) for k,v in pieces.items()}
  if page=='atlas':
   for pose,n in [('idle',1),('walk',6),('dash',4)]:
    for f in range(n):images[f'pixel_hero_shadow_{pose}_{f}']=hero_shadow(pose,f)
   for i,n in enumerate(['ground','hover','low','prop']):images['shadow' if i==0 else 'shadow_'+n]=shadow(n)
   for i,s in enumerate([.8,1.,1.1,1.2,1.35,1.75,1.9]):
    for n in ['ground','hover','low','prop']:images[f'pixel_shadow_{n}_{i}']=raster(shadow(n),s)
   for key,count,scale,steps in [('bolt',4,1.25,2),('blade',4,1.4,4),('blade_evolved',4,1.82,4)]+[(f'native_shot_{b}',2,1.3,2) for b in range(8)]:
    for f in range(count):
     src=pieces[f'{"blade" if key=="blade_evolved" else key}_{f}']
     for n in range(steps):images[f'pixel_{key}_{f}_{n}']=directional(src,scale,n*90/steps)
   # Purpose-made status snowflake instead of a 0.15x distorted large frost wave.
   icon=Image.new('RGBA',(8,8));d=ImageDraw.Draw(icon)
   for a,b in [((1,3),(6,3)),((3,1),(3,6)),((1,1),(5,5)),((1,5),(5,1))]:d.line([a,b],fill='#9dd9df')
   d.point((3,3),fill='#e1f1e6');images['pixel_chill']=icon.resize((16,16),Image.Resampling.NEAREST)
  width,height=(2048,1792) if page=='atlas' else (1024,1152)
  out,m=pack(images,width,height);out.save(root/f'assets/sprites/{page}.png');(root/f'assets/sprites/{page}.json').write_text(json.dumps(m,indent=2)+'\n')
  pages[page]={'regions':len(m),'size':[width,height],'rgba_bytes':width*height*4}
 return pages
