"""Original bounded combat sprites authored directly on the logical pixel grid."""
from PIL import Image, ImageDraw
import math
DARK='#101b2a'; STEEL='#65bfc5'; EDGE='#d6f0d9'; PINK='#e575a1'; GOLD='#eec88c'
def sprite(key,f):
 size=32 if key=='ring' else 12
 im=Image.new('RGBA',(size,size));d=ImageDraw.Draw(im)
 if key=='bolt':
  # A stable readable arrowhead and four genuinely travelling tail notches.
  d.polygon([(3,4),(8,3),(11,5),(11,6),(8,8),(3,7)],fill=DARK)
  d.polygon([(5,4),(8,4),(10,5),(8,7),(5,7),(7,5)],fill=GOLD)
  d.line((7,5,10,5),fill=EDGE)
  for n in range(3):
   x=(n*3+f)%7;d.point((x,4 if n%2 else 7),fill=PINK)
  d.line((max(0,f-1),5,3+f,5),fill=PINK)
 elif key=='blade':
  d.polygon([(2,9),(4,5),(9,0),(11,0),(10,3),(6,8)],fill=DARK)
  d.polygon([(3,8),(5,5),(10,1),(9,4),(6,7)],fill=STEEL)
  d.line((4,7,9,2),fill=EDGE)
  d.line((2,8,5,11),fill=PINK,width=2);d.line((2,10,1,11),fill=GOLD)
  # Moving specular cut, not four identical packed frames.
  x,y=[(5,6),(6,5),(7,4),(8,3)][f]
  d.line((x,y,x+1,y),fill='#ffffff')
 elif key=='spark':
  # Contact star opens into directional chips and then dissipates.
  r=[1,2,3,4,4,5][f];c=6
  for n in range(4):
   a=n*math.pi/2+math.pi/4
   x=round(c+math.cos(a)*r);y=round(c+math.sin(a)*r)
   d.line((x,y,x+int(math.cos(a)),y+int(math.sin(a))),fill=PINK if f<3 else GOLD)
  if f<4:
   d.line((c-r,c,c+r,c),fill=GOLD);d.line((c,c-r,c,c+r),fill=GOLD)
  if f<3:d.rectangle((5,5,6,6),fill=EDGE)
  else:d.point((6,5),fill=PINK)
 else:
  c=16;r=10+f//2
  pts=[(round(c+math.cos(n*math.pi/4)*r),round(c+math.sin(n*math.pi/4)*r)) for n in range(8)]
  d.line(pts+[pts[0]],fill=STEEL,width=1)
  for n in range(8):
   a=n*math.pi/4
   x=round(c+math.cos(a)*(r+2));y=round(c+math.sin(a)*(r+2))
   d.point((x,y),fill=PINK)
   if (n+f)%3!=0:
    xx=round(c+math.cos(a)*(r-2));yy=round(c+math.sin(a)*(r-2))
    d.line((xx,yy,x,y),fill=EDGE if (n+f)%2 else GOLD)
 return im.resize((size*2,size*2),Image.Resampling.NEAREST)
