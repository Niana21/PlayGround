"""V30 pixel-cluster material authoring. Original assets, no sampled game art.
Shapes are authored at logical resolution, with material-specific clustered marks.
No per-pixel random noise, blur, sharpening or gradients. Quiet floor contrast.
"""
from PIL import Image,ImageDraw,ImageColor
from pathlib import Path
import random,json
import art_materials_v29 as old
P=old.P
export=old.export
# Hand-authored local clusters. Digits select a bounded material ramp; spaces are
# deliberately untouched. Patterns have direction, negative space and grouping.
GRAIN={
 'earth':['  11     ',' 12221   ','  22 110 ','      00 '],
 'moss':['  11  1  ',' 1221121 ',' 0222220 ','  0 220  '],
 'sand':['   1111    ',' 11    111 ','  000      '],
 'stone':['   111  ','  12  1 ','  2     ','     00 '],
 'ice':['     1111','   112   ',' 112     ','00   1   '],
 'peat':[' 11     1','1  11111 ','    000  ','  00     '],
 'wood':[' 1    ',' 11   ','  1   ','  2   ',' 11   ',' 1 0  ','   00 ','    0 '],
 'metal':[' 1111    ',' 2      1','    000  '],
 'bone':[' 11   ',' 121  ','  20  ','  0   '],
 'cloth':[' 1   ',' 12  ','  2  ','   0 '],
}
def rgb(c):return ImageColor.getrgb(c) if isinstance(c,str) else c
def blend(a,b,n,d=4):return tuple((x*(d-n)+y*n)//d for x,y in zip(rgb(a),rgb(b)))
def stamp(im,x,y,kind,colors,allowed=None,flip=False):
 pattern=GRAIN[kind];w,h=im.size
 for yy,row in enumerate(pattern):
  for xx,v in enumerate(row):
   if v==' ':continue
   px=x+(len(row)-1-xx if flip else xx);py=y+yy
   if not(0<=px<w and 0<=py<h):continue
   p=im.getpixel((px,py))
   if not p[3] or (allowed is not None and p[:3] not in allowed):continue
   im.putpixel((px,py),(*rgb(colors[int(v)]),p[3]))
def low_ramp(b):
 c=P[b];base=rgb(c[2]);return [blend(base,c[1],2),blend(base,c[3],2),blend(base,c[4],1)]
def terrain(b):
 c=P[b];rng=random.Random(300730+b);im=Image.new('RGBA',(256,256),c[2]);d=ImageDraw.Draw(im)
 dark,body,light=low_ramp(b)
 def periodic(p,x,y):
  for xx in [x-256,x,x+256]:
   for yy in [y-256,y,y+256]:im.alpha_composite(p,(xx,yy))
 if b==2:
  # Fractured sheets: several authored outlines, variable contact and no hex grid.
  forms=[[(1,9),(6,5),(19,5),(23,1),(39,4),(43,12),(39,20),(41,31),(30,36),(15,34),(11,38),(3,30)],[(1,13),(9,7),(24,2),(37,6),(39,17),(34,22),(37,34),(26,40),(12,36),(2,29)],[(1,4),(16,2),(24,7),(38,5),(43,18),(37,30),(21,35),(15,30),(3,31),(5,17)]]
  for gy in range(-1,6):
   for gx in range(-1,6):
    x=gx*49+rng.randrange(-7,8);y=gy*49+rng.randrange(-6,7);n=(gx+gy*3)%3;p=Image.new('RGBA',(48,46));q=ImageDraw.Draw(p);pts=forms[n]
    q.polygon(pts,fill=body);q.line(pts[:5],fill=light)
    q.line([(a,b+2) for a,b in pts[-5:]],fill=dark)
    # Reflection islands, lateral pressure fracture and trapped pale flecks.
    q.polygon([(8,13),(19,9),(29,10),(27,14),(16,15),(13,18),(8,18)],fill=blend(body,c[4],1))
    q.line((32,12,28,18,29,24,24,30),fill=dark);q.line((31,13,27,19),fill=blend(body,c[4],1))
    for sx,sy in [(8,9),(16,23),(25,8)]:stamp(p,sx,sy,'ice',[body,light,blend(body,c[5],1)],allowed={rgb(body)},flip=n==1)
    periodic(p,x%256,y%256)
 elif b in [1,4,6,7]:
  # Traversable ground contains broken, inset blocks, not wall-sized bright bevels.
  for gy in range(8):
   for gx in range(8):
    x=gx*32+(gy%2)*13;y=gy*32
    p=Image.new('RGBA',(40,40));q=ImageDraw.Draw(p)
    if b==1:
     # Sandstone chips partly buried in quiet sand.
     if (gx+gy*3)%4==0:
      q.polygon([(5,12),(14,7),(27,8),(31,15),(27,24),(10,26),(4,22)],fill=body);q.line((7,12,14,9,25,10),fill=light)
     else:
      for sx,sy in [(1,8),(9,19),(22,28)]:stamp(p,sx,sy,'sand',[dark,body,light])
    elif b==7:
     q.polygon([(1,2),(27,2),(30,5),(30,28),(5,30),(1,27)],fill=body);q.line((3,3,25,3),fill=light);q.line((29,7,29,25,24,29),fill=dark)
     if (gx+gy)%3==0:q.line((7,12,13,12,13,18,23,18),fill=dark);q.line((7,11,11,11),fill=light)
     for sx,sy in [(4,5),(22,24)]:q.point((sx,sy),fill=light);q.point((sx+1,sy+1),fill=dark)
    else:
     pts=[(3,3),(25,2),(30,5),(29,13),(31,18),(28,29),(8,31),(2,26),(3,17),(1,10)]
     q.polygon(pts,fill=body if (gx+gy)%4 else blend(body,c[1],1));q.line(pts[:4],fill=light);q.line(pts[5:8],fill=dark)
     q.line((25,5,21,9,22,12),fill=dark)
     # Worn planes: clustered scratches and chips, limited low floor contrast.
     for sx,sy in [(5,7),(16,17),(5,24)]:stamp(p,sx,sy,'stone',[dark,light,body],allowed={rgb(body)})
    periodic(p,x%256,y%256)
  if b==1:
   for n in range(170):
    p=Image.new('RGBA',(12,5));q=ImageDraw.Draw(p)
    for yy,row in enumerate(GRAIN['sand']):
     for xx,v in enumerate(row):
      if v!=' ':q.point((xx,yy),fill=[dark,body,light][int(v)])
    periodic(p,rng.randrange(256),rng.randrange(256))
 else:
  # Low, interlocking islands plus directed clusters inside their shaded plane.
  kind={0:'moss',3:'peat',5:'earth'}[b]
  for n in range(125):
   x=rng.randrange(256);y=rng.randrange(256);p=Image.new('RGBA',(38,24));q=ImageDraw.Draw(p)
   if n%3!=0:
    pts=[(1,7),(5,4),(13,4),(15,2),(26,3),(30,7),(34,8),(32,15),(25,18),(18,18),(14,21),(5,17),(4,13),(1,12)]
    q.polygon(pts,fill=body if n%5 else dark)
   for sx,sy in [(3,7),(12,4),(19,10),(8,14)]:stamp(p,sx,sy,kind,[dark,light,body],allowed={rgb(body)} if n%3!=0 else None,flip=n%2==0)
   # Tiny plant roots lie WITH the soil, not like glowing runway marks.
   if n%5==0:
    q.line((4,17,12,15,20,16,28,12),fill=dark);q.line((12,14,18,15),fill=light)
   periodic(p,x,y)
  for n in range(140):
   p=Image.new('RGBA',(10,8));q=ImageDraw.Draw(p)
   if b in [0,5]:
    q.line((4,6,3,2),fill=body);q.line((5,6,7,3),fill=light);q.point((2,2),fill=light)
   else:q.line((1,3,6,3,8,5),fill=dark);q.line((2,2,4,2),fill=body)
   periodic(p,rng.randrange(256),rng.randrange(256))
 return im

def enrich(im,b,kind,seed=0):
 """Material masks, not whole-image recolouring or random pixel sprinkling."""
 im=im.copy().convert('RGBA');c=P[b];rng=random.Random(30600+b*71+seed);base=im.copy()
 # Marks are confined to the original medium planes, keeping seams/emblems clear.
 allowed={rgb(c[i]) for i in [2,3,4]};colors=[c[2],blend(c[3],c[4],2),blend(c[4],c[5],1)]
 if kind in ['wood','moss','peat']:colors=[c[1],c[4],blend(c[4],c[5],1)]
 for y in range(3,im.height-7,8):
  for x in range(2,im.width-8,12):
   xx=x+rng.randrange(0,4);yy=y+rng.randrange(0,3)
   # Sparse, grouped strokes leave50%+ of a material plane quiet.
   if rng.randrange(5)==0:continue
   stamp(im,xx,yy,kind,colors,allowed=allowed,flip=(x+y+seed)%3==0)
 return im

def wall(b,mask):
 # Existing structural joining is retained; material planes are rebuilt/engraved.
 im=old.wall(b,mask).resize((64,64),Image.Resampling.NEAREST)
 kind=['wood','stone','ice','peat','stone','wood','stone','metal'][b]
 im=enrich(im,b,kind,mask%1)
 d=ImageDraw.Draw(im);c=P[b]
 if b==0:
  # Branch crotches and bark furrows under overlapping leaf crowns.
  for x,y in [(6,34),(24,42),(42,35),(57,45)]:
   d.line((x,y,x+1,y+7,x-1,y+13),fill='#202d28');d.line((x+2,y+1,x+3,y+7),fill='#8b7850');d.line((x+1,y+6,x+5,y+3,x+5,y),fill='#3b4432')
  for x,y in [(3,7),(18,18),(39,5),(44,27),(7,27),(55,17)]:stamp(im,x,y,'moss',[c[1],c[4],blend(c[4],c[5],2)],allowed={rgb(c[3]),rgb(c[4])})
 elif b==2:
  for x,y in [(5,14),(22,4),(41,18),(53,31)]:
   d.line((x,y,x+3,y+7,x+1,y+13),fill=c[3]);d.line((x+1,y,x+4,y+7),fill=c[5]);d.point((x+3,y+4),fill=c[6])
 elif b==4:
  # Non-emissive patina at cornices, separate from bone eyes/niche cavities.
  for x,y in [(6,2),(38,26),(5,50)]:d.line((x,y,x+7,y),fill=c[5]);d.line((x+1,y+2,x+3,y+2),fill=c[3])
 elif b==6:
  for x,y in [(3,14),(19,25),(35,9),(51,38)]:d.line((x,y,x+4,y+3,x+3,y+9),fill=c[2]);d.line((x,y-1,x+4,y+2),fill=c[4])
 # Refresh exposed edge2px: local material markings must never manufacture seams.
 border=old.wall(b,mask).resize((64,64),Image.Resampling.NEAREST)
 for bit,box in [(1,(0,0,2,64)),(2,(61,0,64,64)),(4,(0,59,64,64)),(8,(0,0,64,3))]:
  if not mask&bit:im.paste(border.crop(box),box[:2])
 return export(im)

def surface(b,kind):
 if kind==0:return export(terrain(b).crop((64,64,128,128)))
 im=old.surface(b,kind).resize((64,64),Image.Resampling.NEAREST)
 if b==2:
  # Traversable ice has split reflections, not a perfectly repeating white island.
  c=P[b];im=Image.new('RGBA',(64,64),c[3]);d=ImageDraw.Draw(im)
  d.polygon([(0,5),(9,4),(18,8),(23,7),(28,10),(23,15),(12,13),(8,17),(0,15)],fill=c[4]);d.line((2,6,8,5,18,9),fill=c[5])
  d.line((45,0,43,8,47,15,44,24,48,32,45,39,47,49,43,57,44,63),fill=c[1]);d.line((42,9,46,16,43,23),fill=c[4]);d.line((44,24,35,26,31,32),fill=c[2])
 return export(enrich(im,b,['earth','stone','ice','wood','cloth' if kind==1 else 'stone','wood','stone','metal'][b],kind))

def bank(b,mask):
 im=old.bank(b,mask).resize((64,64),Image.Resampling.NEAREST);c=P[b]
 # Sediment chips lie on a shore strip, never in the open water.
 for x,y in [(2,7),(3,28),(2,48),(12,2),(38,2),(57,3),(60,15),(59,39),(60,55),(15,60),(38,59),(52,60)]:stamp(im,x,y,'stone',[c[1],c[3],c[4]],allowed={rgb(c[3]),rgb(c[2])})
 return export(im)

def macro(b,kind,f=0):
 c=P[b]
 if kind=='water':
  im=Image.new('RGBA',(64,64),c[1]);d=ImageDraw.Draw(im)
  # Unequal short wavelets with moving crests, no wall-to-wall zigzag stripes.
  for n,(x,y,l) in enumerate([(2,7,13),(28,4,19),(12,20,18),(43,16,14),(0,35,20),(29,32,12),(47,44,17),(10,51,13),(31,58,18)]):
   shift=[0,1,2,1][(f+n)%4];yy=y+[0,0,1,1][(f+n)%4];xx=x+shift
   d.line((xx,yy,xx+4,yy-1,xx+l-5,yy-1,xx+l,yy),fill=c[3]);d.line((xx+3,yy-2,xx+7,yy-2),fill=c[4]);d.line((xx+7,yy+3,xx+l-2,yy+3),fill=blend(c[1],c[2],2))
  return export(im)
 im=old.macro(b,kind,f).resize((64,64),Image.Resampling.NEAREST)
 if kind=='bridge':
  # Real wood grain follows each plank, including tiny knot/fork clusters.
  wood=['#302e2c','#806b4d','#ad9568']
  for x,y in [(3,14),(11,35),(19,22),(27,42),(35,9),(43,29),(51,39),(59,19)]:stamp(im,x,y,'wood',wood,allowed={rgb('#64533d'),rgb('#88734f')})
 elif kind=='shrine':im=enrich(im,b,'stone',0)
 elif kind=='ember':
  # Encrusted channel lips separate the dangerous core from traversable stone.
  d=ImageDraw.Draw(im)
  for n in range(4):
   x=n*17+3
   for y,dx in [(8,1),(24,-2),(43,3),(57,2)]:d.line((x+dx-5,y,x+dx-3,y+2),fill=c[3]);d.point((x+dx+5,y+2),fill=c[2])
 return export(im)

def generate_environment(root):
 images={}
 for b in range(8):
  for mask in range(16):images[f'wall_{b}_{mask}']=wall(b,mask);images[f'bank_{b}_{mask}']=bank(b,mask)
  for k in range(4):images[f'surface_{b}_{k}']=surface(b,k)
  from art_environment import landmark
  images[f'landmark_{b}']=landmark(b)
  for kind,count in [('bridge',1),('water',4),('ember',4),('shrine',2)]:
   for f in range(count):images[f'tile_{kind}_{b}_{f}']=macro(b,kind,f)
 out=Image.new('RGBA',(1024,1536));meta={}
 for i,(key,im) in enumerate(sorted(images.items())):
  assert im.size==(128,128),(key,im.size)
  x=i%16*64;y=i//16*64;out.paste(im.resize((64,64),Image.Resampling.NEAREST),(x,y));meta[key]=[x,y,64,64]
 root=Path(root);out.save(root/'assets/maps/environment.png');(root/'assets/maps/environment.json').write_text(json.dumps(meta,indent=2)+'\n');old.frame_image().save(root/'assets/sprites/ui-frame.png')
 return out,meta
