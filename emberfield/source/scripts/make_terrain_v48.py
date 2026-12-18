#!/usr/bin/env python3
"""Original 32x32 geological atlas: 16 variants x3 zones x2 substrates."""
from pathlib import Path
from PIL import Image
import math,random
D=Path(__file__).resolve().parents[1]/'assets/cave'
for soil in [False,True]:
 data=bytearray()
 for b in range(3):
  for tile in range(16):
   rng=random.Random(48000+b*199+tile*271+soil*991);phase=rng.randrange(50)
   pores=[(rng.randrange(32),rng.randrange(32),rng.randrange(2,6))for _ in range(9)]
   for y in range(32):
    for x in range(32):
     if soil:
      fibre=(x+y//3+phase+int(3*math.sin(y*.13)))%19
      clod=(y+int(3*math.sin((x+phase)*.19))+phase)%13
      v=1 if fibre==0 or clod==0 else 3 if clod==1 else 2
      if rng.randrange(70)==0:v=0
      if b==1 and fibre==1:v=3
      if b==2 and (x-y+phase)%23==0:v=1
     elif b==0:
      bed=(y+int(3*math.sin((x+phase)*.12))+phase)%15;fault=(x+y//5+phase)%31
      v=0 if fault==0 else 1 if bed==0 else 3 if bed==1 else 2
     elif b==1:
      pore=min((x-px)**2+(y-py)**2-r*r for px,py,r in pores)
      v=0 if pore< -12 else 1 if pore<0 else 3 if pore<5 else 2
     else:
      joint=(x+y//5+phase)%18;cross=(x-y*2+phase)%37
      v=0 if joint==0 else 1 if cross==0 else 3 if joint==1 else 2
     if rng.randrange(170)==0:v=4
     data.append(v)
 name='soil48'if soil else'stone48';(D/(name+'.idx')).write_bytes(data)
 palette=[(14,23,31),(32,48,51),(57,74,68),(92,103,82),(145,143,108)]if not soil else[(24,22,29),(56,38,34),(93,62,43),(132,94,58),(178,139,87)]
 im=Image.new('RGB',(512,96))
 for b in range(3):
  for t in range(16):
   for y in range(32):
    for x in range(32):im.putpixel((t*32+x,b*32+y),palette[data[(b*16+t)*1024+y*32+x]])
 im.save(D/(name+'.png'));assert len(data)==49152
print('PASS original32px/16variants/3zones/2substrates,49152indices each')
