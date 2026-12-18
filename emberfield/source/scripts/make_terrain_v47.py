#!/usr/bin/env python3
"""Three genuinely different original material structures, not recolored Voronoi."""
from pathlib import Path
from PIL import Image
import math,random
D=Path(__file__).resolve().parents[1]/'assets/cave'
for soil in [False,True]:
 data=bytearray()
 for b in range(3):
  for tile in range(8):
   rng=random.Random(47000+b*101+tile*71+soil*931);phase=rng.randrange(16)
   pores=[(rng.randrange(16),rng.randrange(16),rng.randrange(2,5))for _ in range(6)]
   for y in range(16):
    for x in range(16):
     if b==0: # folded shale and fibrous earth
      layer=(y+int(2*math.sin((x+phase)*.33))+phase)%9
      crack=(x+y//3+phase)%17
      v=1 if layer==0 or crack==0 else 3 if layer==1 else 2
      if soil:v=1 if (x+y//2+phase)%11==0 else 3 if rng.randrange(19)==0 else 2
     elif b==1: # dissolved limestone pores / damp sediment grains
      pore=min(((x-px)**2+(y-py)**2-r*r)for px,py,r in pores)
      v=1 if pore<0 else 3 if 0<=pore<4 else 2
      if soil:v=1 if rng.randrange(7)==0 else 3 if (x+phase+int(y*.4))%13==0 else 2
     else: # angular basalt cleavage / ash flakes
      joint=(x+int(y/5)+phase)%10;cross=(x-y*2+phase)%19
      v=1 if joint==0 or cross==0 else 3 if joint==1 else 2
      if soil:v=1 if (x+y//3+phase)%7==0 else 3 if (x-y+phase)%17==0 else 2
     # Nested laminations, dark pores with lit rims, fine sediment fibres.
     if soil:
      if (x*3+y+phase)%29==0: v=0
      elif (x+y*3+phase)%31==1: v=3
     else:
      seam=(y+(x//4 if b==2 else int(3*math.sin((x+phase)*.19)))+phase)%15
      if seam==0: v=0
      elif seam==1 and v==2: v=3
      if rng.randrange(91)==0: v=4
     data.append(v)
 name='soil47'if soil else'stone47';(D/(name+'.idx')).write_bytes(data)
 palette=[(25,32,36),(40,49,49),(58,68,62),(82,91,76),(111,119,94)]if not soil else[(31,29,28),(55,44,35),(78,62,43),(104,85,57),(133,112,79)]
 im=Image.new('RGB',(128,48))
 for b in range(3):
  for t in range(8):
   for y in range(16):
    for x in range(16):im.putpixel((t*16+x,b*16+y),palette[data[(b*8+t)*256+y*16+x]])
 im.save(D/(name+'.png'));assert len(data)==6144
 assert len({bytes(data[b*2048:(b+1)*2048])for b in range(3)})==3
print('PASS shale/porouslimestone/basalt+fibrousearth/dampsediment/ash;6144indices each')
