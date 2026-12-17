"""0.18 cohesive elemental loops:low-saturation shadows and sparse warm/cool edges.
32logical pixels,stepped shapes only;spell collision/timing remains in sim.
"""
from PIL import Image,ImageDraw
import math
INK='#172334';PLUM='#514054';EMBER='#a46569';ROSE='#c18b83';GOLD='#d5b58a'
DEEP='#294657';BLUE='#527a8a';ICE='#91b3b7';PEARL='#d6d6bc'
def spell(key,f):
 assert key in ['fire','ice','blink'] and 0<=f<6
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 if key=='fire':
  # Overlapping rooted tongues; travelling bends transfer energy from left to right.
  d.polygon([(4,25),(7,21),(24,21),(28,25),(24,28),(9,28)],fill=INK)
  d.polygon([(6,24),(10,21),(23,22),(26,25),(22,27),(10,26)],fill=PLUM)
  for n,(x,base,peak,w) in enumerate([(8,24,12,3),(14,26,5,4),(21,25,10,4),(26,25,17,2)]):
   phase=(f+n*2)%6;lean=[-1,0,1,2,1,0][phase];rise=[1,0,-1,-2,-1,0][phase]
   tip=peak+rise
   d.polygon([(x-w,base),(x-w,base-4),(x-1,tip+5),(x+lean,tip),(x+2,tip+5),(x+w,base-3),(x+w-1,base)],fill=PLUM)
   d.polygon([(x-w+1,base-1),(x-1,tip+7),(x+lean,tip+3),(x+1,tip+8),(x+w-1,base-2)],fill=EMBER)
   d.polygon([(x-1,base-2),(x,tip+8),(x+2,base-3)],fill=ROSE)
   if n in [1,2]:d.line((x,base-3,x,base-5),fill=GOLD)
  # Two sparse embers,not a screen-filling random glitter carpet.
  for n in range(2):
   x=11+n*10+[0,1,1,0,-1,-1][(f+n)%6];y=12+n*2-(f+n)%6
   d.point((x,y),fill=GOLD)
 elif key=='ice':
  # Thin continuous octagonal danger/area edge;growing facets leave the centre clear.
  r=10+f//2;c=16
  pts=[(round(c+math.cos(n*math.pi/4)*r),round(c+math.sin(n*math.pi/4)*r)) for n in range(8)]
  d.line(pts+[pts[0]],fill=BLUE)
  for n in range(8):
   a=n*math.pi/4;length=[2,3,4,3,2,1][(f+n)%6]
   x=round(c+math.cos(a)*r);y=round(c+math.sin(a)*r)
   xx=round(c+math.cos(a)*(r-length));yy=round(c+math.sin(a)*(r-length))
   d.line((xx,yy,x,y),fill=ICE)
   d.point((x,y),fill=PEARL if (n+f)%3==0 else ICE)
   if n%2==0:d.line((x-1,y-1,x+1,y+1),fill=BLUE)
 else:
  # Six orbit phases use integer stepped arc segments,not image filtering.
  c=16;r=11
  for n in range(6):
   a=(n*6+f)*math.tau/36
   pts=[(round(c+math.cos(a+j*.1)*r),round(c+math.sin(a+j*.1)*r)) for j in range(5)]
   d.line(pts,fill='#7e7194',width=1)
   x,y=pts[0];d.polygon([(x,y-2),(x+1,y),(x,y+2),(x-1,y)],fill='#b0a1b6')
   d.point(pts[-1],fill=PEARL)
 return im.resize((64,64),Image.Resampling.NEAREST)
