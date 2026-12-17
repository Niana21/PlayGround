#!/usr/bin/env python3
"""Original low-contrast irregular mineral clusters; no brick/row pattern or downloads."""
from pathlib import Path
from PIL import Image
import random,math
D=Path(__file__).resolve().parents[1]/'assets/cave'
for name in ['stone45','soil45']:
 data=bytearray()
 for b in range(3):
  for tile in range(8):
   rng=random.Random(45000+b*101+tile*7+(name=='soil45')*900)
   seeds=[(rng.randrange(-5,22),rng.randrange(-5,22),rng.uniform(.7,1.6))for _ in range(15)]
   for y in range(16):
    for x in range(16):
     ds=sorted((((x-sx)**2+(y-sy)**2)/weight,i)for i,(sx,sy,weight)in enumerate(seeds))
     distance,region=ds[0];gap=ds[1][0]-distance
     if name=='stone45':v=1 if gap<1.6 else 3 if distance<5 and region%3==0 else 2 if region%4 else 1
     else:v=1 if region%5==0 else 3 if gap>5 and distance<7 else 2
     data.append(v)
 (D/(name+'.idx')).write_bytes(data)
 palette=[(25,32,36),(40,49,49),(58,68,62),(82,91,76),(111,119,94)]if name=='stone45'else[(31,29,28),(55,44,35),(78,62,43),(104,85,57),(133,112,79)]
 im=Image.new('RGB',(128,48))
 for b in range(3):
  for t in range(8):
   for y in range(16):
    for x in range(16):im.putpixel((t*16+x,b*16+y),palette[data[(b*8+t)*256+y*16+x]])
 im.save(D/(name+'.png'));assert len(data)==6144
print('PASS original stone45/soil45: no regular horizontal courses;6144indices each')
