"""Hand-structured32px spell clips. Muted jade/copper/plum, transparent centers.
No gradients, rotated-frame shortcuts, randomness or change to actor/terrain art.
Packed into one additional64x80 row of the existing action page (+320KiB RGBA).
"""
from PIL import Image,ImageDraw
import math

def nova(frame,evolved=False):
 assert 0<=frame<6
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 shade='#39404f' if evolved else '#24454a'
 middle='#80647e' if evolved else '#527d78'
 light='#c3a0b0' if evolved else '#a1b9a5'
 hot='#dfc9a2'
 # Separate advancing crests. Outer perimeter stays near the real impact radius;
 # the inner crest opens rather than scaling the whole bitmap through the hero.
 outer=[13,14,15,15,15,15][frame];inner=[8,10,11,12,13,14][frame]
 for n in range(96):
  a=n*math.tau/96
  if (n//3+frame)%8==0:continue
  x=round(15.5+math.cos(a)*outer);y=round(15.5+math.sin(a)*outer)
  d.point((x,y),middle if n%5 else light)
  if frame<4 and n%4!=0:
   d.point((round(15.5+math.cos(a)*inner),round(15.5+math.sin(a)*inner)),shade)
 # Eight asymmetric carved teeth, thinning into fragments as the pulse dies.
 for n in range(8):
  a=n*math.tau/8
  r=outer-1
  x=round(15.5+math.cos(a)*r);y=round(15.5+math.sin(a)*r)
  if frame<4:
   dx=round(math.cos(a)*2);dy=round(math.sin(a)*2)
   d.line((x-dx,y-dy,x,y),fill=light)
   if (n+frame)%3==0:d.point((x,y),hot)
  elif n%2==frame%2:d.point((x,y),light)
 if evolved:
  # Four detached inward rune crescents distinguish the evolution geometrically.
  for n in range(4):
   a=(n*math.pi/2)+math.pi/4
   x=round(15.5+math.cos(a)*(inner-2));y=round(15.5+math.sin(a)*(inner-2))
   if frame<4:d.line((x-1,y,x,y-2,x+1,y),fill=light)
   else:d.point((x,y),shade)
 return im.resize((64,64),Image.Resampling.NEAREST)

def seal(frame):
 assert 0<=frame<4
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 shadow='#4b3647';copper='#896050';ember='#bc9068';glint='#d6b38a'
 # Low, broken perimeter: never an opaque floor disk hiding a hostile projectile.
 d.arc((2,2,29,29),10,78,fill=shadow);d.arc((2,2,29,29),100,168,fill=shadow)
 d.arc((2,2,29,29),190,258,fill=shadow);d.arc((2,2,29,29),280,348,fill=shadow)
 for n in range(4):
  a=n*math.pi/2
  x=round(15.5+math.cos(a)*11);y=round(15.5+math.sin(a)*11)
  d.line((x-2,y,x,y-2,x+2,y,x,y+2,x-2,y),fill=copper)
  if (n+frame)%4==0:d.point((x,y-1),glint)
 # Distinct rising cinder paths without flashing the complete boundary.
 for n in range(5):
  x=8+n*4;y=21-((frame+n*2)%4)*3
  if abs(x-16)+abs(y-16)>4:
   d.point((x,y),ember);d.point((x,y+1),shadow)
 return im.resize((64,64),Image.Resampling.NEAREST)

def pack(put):
 for evolved,key in [(False,'nova_wave'),(True,'supernova_wave')]:
  for frame in range(6):put(f'{key}_{frame}',nova(frame,evolved))
 for frame in range(4):put(f'flame_seal_{frame}',seal(frame))
