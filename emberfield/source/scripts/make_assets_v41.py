"""Idempotent original terrain clusters and variants of our own existing enemy art.
No downloads, borrowed game pixels, AI-generated assets, or source-asset mutation.
"""
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1];D=R/'assets/cave'
rock=bytearray();soil=bytearray()
for biome in range(3):
 for tile in range(8):
  for y in range(16):
   for x in range(16):
    if biome==0:
     line=(y+(x//6+tile)%3)//5
     seam=(y+(x//6+tile)%3)%5
     v=0 if seam==0 else 3 if seam==1 else 1+(line+tile+x//8)%2
    elif biome==1:
     seeds=[(3,3),(12,5),(5,13),(14,14)]
     ds=sorted(((min(abs(x-sx),16-abs(x-sx))**2+min(abs(y-sy),16-abs(y-sy))**2,i)for i,(sx,sy)in enumerate(seeds)))
     dist,j=ds[0];v=0 if ds[1][0]-dist<5 else 3 if (x+y+tile)%16<5 else 1+(j+tile)%2
    else:
     facet=(x+(y//5)*(tile%3-1)+tile*3)%11
     v=0 if facet==0 else 3 if facet==1 else 1 if facet>8 else 2
     if (y+x//4+tile)%13==0:v=max(0,v-1)
    rock.append(v)
    band=(y+(x//5+tile)%2+biome*2)%7
    s=1 if band==0 else 3 if band==1 else 2
    if (x+tile*3)%13==0 and band in (3,4):s=0
    soil.append(s)
(D/'stone41.idx').write_bytes(rock);(D/'soil41.idx').write_bytes(soil)
base=(D/'foes33.rgba').read_bytes();atlas=bytearray()
for biome in range(3):
 for frame in range(18):
  raw=bytearray(base[frame*1024:(frame+1)*1024])
  for i in range(0,1024,4):
   if not raw[i+3]:continue
   r,g,b=raw[i:i+3]
   if biome==1:r=max(0,r-14);g=min(255,g+13);b=min(255,b+14)
   elif biome==2:r=min(255,r+23);g=min(255,g+6);b=max(0,b-16)
   raw[i:i+3]=bytes((r,g,b))
  if biome>0:
   # Sparse silhouette marks, not different collision bodies/species rules.
   for x,y in ([(6,3),(5,2),(10,3),(11,2)]if biome==2 else[(6,3),(6,2),(10,3),(10,2)]):
    i=(y*16+x)*4;raw[i:i+4]=bytes((142,112,79,255)if biome==2 else(79,135,139,255))
  atlas.extend(raw)
(D/'foes41.rgba').write_bytes(atlas)
# Human-readable views of our assets; production uses the compact raw/index data.
for name,data,pal in [('stone41',rock,[(20,29,35),(34,44,48),(53,64,62),(80,89,77),(110,118,92)]),('soil41',soil,[(28,26,30),(47,38,36),(72,56,43),(101,80,56),(130,107,77)])]:
 im=Image.new('RGB',(128,48))
 for b in range(3):
  for t in range(8):
   for y in range(16):
    for x in range(16):im.putpixel((t*16+x,b*16+y),pal[data[(b*8+t)*256+y*16+x]])
 im.save(D/(name+'.png'))
im=Image.new('RGBA',(96,144))
for b in range(3):
 for f in range(18):
  pic=Image.frombytes('RGBA',(16,16),bytes(atlas[(b*18+f)*1024:(b*18+f+1)*1024]));im.paste(pic,((f%6)*16,b*48+(f//6)*16))
im.save(D/'foes41.png')
assert len(rock)==len(soil)==6144 and len(atlas)==55296
print('PASS original3-biome rock/soil clusters +3x18enemy frames; deterministic, no downloads')
