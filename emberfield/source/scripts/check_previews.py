#!/usr/bin/env python3
"""Verify final illustrated cards use real artwork, not an intermediate draft.
Cards share district grammar but authored prop locations are illustrative,
not a screenshot/minimap or a full collision-map proof.
"""
from pathlib import Path
import json,sys
from PIL import Image
from stage_art import region,connections,surface
R=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]
a=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');m=json.loads((R/'assets/sprites/atlas.json').read_text())
e=Image.open(R/'assets/maps/environment.png').convert('RGBA');em=json.loads((R/'assets/maps/environment.json').read_text())
def crop(k,env=False):
 x,y,w,h=(em if env else m)[k];return (e if env else a).crop((x,y,x+w,y+h))
for b in range(8):
 im=Image.new('RGBA',(512,240));floor=Image.open(R/f'assets/maps/terrain_{b}.png').convert('RGBA')
 for y in range(-2,6):
  for x in range(-2,15):
   px=(x+2)*32;py=(5-y)*32
   tile=floor.crop(((x%4)*64,(y%4)*64,(x%4)*64+64,(y%4)*64+64));im.alpha_composite(tile.resize((32,32),Image.Resampling.NEAREST),(px,py))
   k=region(42,b,x,y);mask=connections(42,b,x,y)
   if k==0:
    surf=surface(42,b,x,y)
    if surf:im.alpha_composite(crop(f'surface_{b}_{surf}',True).resize((32,32),Image.Resampling.NEAREST),(px,py))
    if x%12==0 and y%12==0:im.alpha_composite(crop(f'landmark_{b}',True).resize((32,32),Image.Resampling.NEAREST),(px,py))
   else:
    key=f'wall_{b}_{mask}' if k==1 else (f'bridge_{b}' if k==5 else f'{["","","water","ember","shrine"][k]}_{b}_0')
    im.alpha_composite(crop(key,k==1).resize((32,32),Image.Resampling.NEAREST),(px,py))
    if k==2:im.alpha_composite(crop(f'bank_{b}_{mask}',True).resize((32,32),Image.Resampling.NEAREST),(px,py))
 for x,y,v in [(1,2,0),(7,3,1),(10,0,2),(4,-1,3)]:
  if region(42,b,x,y)==0:im.alpha_composite(crop(f'prop_{b}_{v}').resize((32,40),Image.Resampling.NEAREST),((x+2)*32,(5-y)*32-20))
 im.alpha_composite(crop('player_walk_0').resize((24,36),Image.Resampling.NEAREST),(68,144))
 assert Image.open(R/f'assets/maps/preview_{b}.png').convert('RGBA').tobytes()==im.tobytes(),f'biome{b}: final illustrated card mismatches runtime artwork'
print('PASS: all8 final cards use current embedded artwork. Illustrated prop positions, not runtime screenshots or collision proof.')
