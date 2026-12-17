"""Four authored8x8 impact poses and a static ward, packed at2xnearest.
Only dark wine / muted coral / warm sand. No white flash or opaque center.
"""
from PIL import Image,ImageDraw

def impact(frame):
 assert 0<=frame<4
 im=Image.new('RGBA',(8,8));d=ImageDraw.Draw(im)
 edge='#472c40';shade='#83515c';light='#c18179';tip='#dfb08c'
 # Deliberately asymmetric chips, not a spinning whole-image star.
 chips=[
  [(2,2),(5,1),(6,5),(2,6)],
  [(1,1),(6,0),(7,5),(1,7)],
  [(0,1),(7,0),(7,6),(0,7)],
  [(0,0),(7,1),(6,7)],
 ][frame]
 for n,(x,y) in enumerate(chips):
  d.point((x,y),edge)
  if frame<3:
   dx=1 if x<4 else -1;dy=1 if y<4 else -1
   d.point((x+dx,y),shade);d.point((x,y+dy),light)
   if frame<2 and n%2==0:d.point((x+dx,y+dy),tip)
  else:d.point((min(7,x+1),y),shade)
 return im.resize((16,16),Image.Resampling.NEAREST)

def ward():
 im=Image.new('RGBA',(8,8));d=ImageDraw.Draw(im)
 # Four open, quiet corners leave the walking footprint and terrain visible.
 for pts in [[(0,2),(0,0),(2,0)],[(5,0),(7,0),(7,2)],[(7,5),(7,7),(5,7)],[(2,7),(0,7),(0,5)]]:
  d.line(pts,fill='#47787d')
 for p in [(1,0),(7,1),(6,7),(0,6)]:d.point(p,fill='#92b8ad')
 return im.resize((16,16),Image.Resampling.NEAREST)

def pack(page,rects):
 # Unused bottom16px of existing64x80 warning slots. No new page or dimensions.
 x,y,w,h=rects['danger_charge'];assert (w,h)==(64,64)
 for frame in range(4):
  page.alpha_composite(impact(frame),(x+frame*16,y+64))
  rects[f'player_hurt_{frame}']=[x+frame*16,y+64,16,16]
 x,y,w,h=rects['danger_fan'];page.alpha_composite(ward(),(x,y+64))
 rects['player_ward']=[x,y+64,16,16]
