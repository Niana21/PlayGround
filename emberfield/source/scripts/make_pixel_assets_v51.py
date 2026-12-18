#!/usr/bin/env python3
"""Own existing hero animation, recoloured into a finite pixel-art ramp.
Keeps exact original alpha masks/poses: visual revision cannot enlarge collision.
"""
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1];D=R/'assets/cave'
source=(D/'hero33.rgba').read_bytes();out=bytearray(source)
palette={(17,29,43):(20,28,47),(23,43,54):(26,47,65),(33,53,63):(32,68,83),(58,81,86):(46,110,120),(97,123,119):(91,168,165),(129,148,134):(148,207,182),(154,171,148):(190,222,187),(176,155,112):(204,146,77),(199,177,140):(239,197,133)}
for i in range(0,len(out),4):
 if out[i+3]:out[i:i+3]=bytes(palette[tuple(source[i:i+3])])
(D/'hero51.rgba').write_bytes(out)
im=Image.new('RGBA',(288,24))
for f in range(18):im.paste(Image.frombytes('RGBA',(16,24),bytes(out[f*1536:(f+1)*1536])),(f*16,0))
im.save(D/'hero51.png')
assert source[3::4]==out[3::4] and len(set(tuple(out[i:i+3])for i in range(0,len(out),4)if out[i+3]))==9
print('PASS hero51:18poses/9opaque-colours/exact-original-alpha/own-source')
