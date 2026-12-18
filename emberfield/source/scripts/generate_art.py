#!/usr/bin/env python3
"""Original EMBERFIELD 0.20.0 pixel art. Deterministic, Pillow-only. No extracted assets."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageOps
import random, math, json
ROOT=Path(__file__).resolve().parents[1]
ATLAS=Image.new('RGBA',(2048,1728));frames={};count=0
O='#070b17';BONE='#e5ddd0'
def reg(key,im):
 global count
 x=count%32*64;y=count//32*96
 assert im.width<=64 and im.height<=96 and y+im.height<=1728
 # Authoring and sampling share a 2-world-unit pixel grid. Every sprite is
 # reduced before packing, not blurred or filtered at runtime.
 im=im.resize((max(1,im.width//2),max(1,im.height//2)),Image.Resampling.NEAREST).resize(im.size,Image.Resampling.NEAREST)
 # Four fixed opacity levels avoid soft gradients; shadows remain stepped.
 a=im.getchannel('A').point(lambda v:0 if v<32 else 85 if v<128 else 170 if v<213 else 255);im.putalpha(a)
 ATLAS.alpha_composite(im,(x,y));frames[key]=[x,y,im.width,im.height];count+=1

from art_combat import sprite as combat_sprite
from art_actors import actor, ENEMIES
from art_environment import prop as environment_prop, generate as generate_environment, wall as connected_wall, bank as shore_tile, surface_tile, landmark as floor_landmark
from stage_art import connections as stage_connections, surface as stage_surface
# Original 0.29 material tiles replace the former environment page.
from art_world_v31 import generate_environment as generate_material_environment, wall as connected_wall, bank as shore_tile, surface as surface_tile, macro as material_tile
from art_props_v29 import prop as environment_prop
generate_material_environment(ROOT)
def region_tile(b,kind,f=0):
 return material_tile(b,kind,f).resize((64,64),Image.Resampling.NEAREST)
from art_actions import generate as generate_actions
generate_actions(ROOT)
from stage_art import region as stage_region, shot as native_shot

heroes=['player','seer','reaver']
for h in heroes:
 for pose,n in [('walk',6),('idle',4),('attack',4)]:
  for f in range(n):reg(f'{h}_{pose}_{f}',actor(h,f,pose))
kinds=ENEMIES
for k in kinds:
 for f in range(6):reg(f'{k}_{f}',actor(k,f))
for f in range(6):
 im=Image.new('RGBA',(16,16));d=ImageDraw.Draw(im);w=[3,4,4,3,2,2][f];d.polygon([(8,1),(8+w,7),(8,14),(8-w,7)],fill='#14383f');d.polygon([(8,2),(7+w,7),(8,12),(9-w,7)],fill='#38cbce');d.line((8,3,6,7),fill='#c1ffff');d.point((9,6),fill='#ffffff');reg(f'gem_{f}',im)
 reg(f'ring_{f}',combat_sprite('ring',f))
 reg(f'spark_{f}',combat_sprite('spark',f))
 from art_spellcraft import spell
 reg(f'fire_{f}',spell('fire',f))
for key in ['bolt','blade','hazard']:
 for f in range(4):
  im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
  if key in ['bolt','blade']:im=combat_sprite(key,f)
  else:d.ellipse((3,3,20,20),fill='#982b7555');d.ellipse((6-f%2,6-f%2,17+f%2,17+f%2),fill='#ce4d88');d.ellipse((9,9,14,14),fill='#ffbeca')
  reg(f'{key}_{f}',im)
from art_volume_v27 import shadow
reg('shadow',shadow('ground'));sx,sy,_,_=frames['shadow']
for i,name in enumerate(['hover','low','prop'],1):
 im=shadow(name);ATLAS.alpha_composite(im,(sx,sy+i*24));frames['shadow_'+name]=[sx,sy+i*24,64,24]
im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
# Concentric stepped octagons, no noise/dither carpet and no smooth radial alpha.
for r,a in [(30,85),(21,170),(11,255)]:
 q=r//2;d.polygon([(32-q,32-r),(32+q,32-r),(32+r,32-q),(32+r,32+q),(32+q,32+r),(32-q,32+r),(32-r,32+q),(32-r,32-q)],fill=(255,255,255,a))
reg('glow',im)
im=Image.new('RGBA',(4,4),'white');reg('solid',im)
# Reuse unused pixels inside the five existing64x96slots: no page growth.
from art_pickups import KEYS as PICKUP_KEYS,pickup,ready_badge
for name in PICKUP_KEYS:
 reg(name,pickup(name,0));x,y,w,h=frames[name]
 for f,(dx,dy) in enumerate([(24,0),(0,24),(24,24)],1):
  im=pickup(name,f);ATLAS.alpha_composite(im,(x+dx,y+dy));frames[f'{name}_{f}']=[x+dx,y+dy,24,24]
 if name=='chest':
  im=ready_badge();ATLAS.alpha_composite(im,(x+48,y));frames['pickup_ready']=[x+48,y,16,16]
# Distinct architectural silhouettes and bioluminescent growths for each biome.
# One source of prop images. Obsolete draft props/early previews were discarded
# by a later pass: remove that dead authoring work, not a runtime bug.
for b in range(8):
 for v in range(4):reg(f'prop_{b}_{v}',environment_prop(b,v))
from art_world_v31 import terrain as make_terrain
for b in range(8):make_terrain(b).save(ROOT/f'assets/maps/terrain_{b}.png')
# Transparent ground decals add non-repeating landmarks, not gameplay collisions.
for b in range(8):
 for v in range(4):
  im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im);rng=random.Random(500+b*10+v)
  dark=['#112c33','#3e2938','#1a364d','#35203b','#292239','#10404a','#48232c','#242948'][b]
  mid=['#1b4445','#6c4351','#2e556f','#673256','#47354f','#166578','#8c3e3b','#414567'][b]
  light=['#3e8d7c','#ad6c76','#63a6bf','#c35492','#965a84','#35aeb8','#f47f53','#9293dc'][b]
  if v<2:
   pts=[(3,29),(9,15),(23,10),(30,4),(43,9),(49,19),(60,24),(57,39),(48,44),(42,57),(26,54),(15,59),(8,46)]
   d.polygon(pts,fill=dark);d.line(pts+[pts[0]],fill=mid,width=1)
   for i in range(65):
    x=rng.randrange(6,58);y=rng.randrange(8,56)
    if im.getpixel((x,y))[3]:d.line((x,y,x+rng.randrange(1,5),y),fill=mid if i%4 else light)
   for i in range(5):
    x=13+i*8;y=23+(i*7)%23+v*2;d.line((x,y,x+5,y),fill=light)
  elif v==2:
   for n in range(12):
    x=rng.randrange(3,52);y=rng.randrange(3,54);w=rng.randrange(4,12)
    d.polygon([(x+2,y),(x+w,y+1),(x+w-1,y+6),(x,y+7),(x,y+2)],fill=dark);d.line((x+2,y,x+w,y+1),fill=mid)
   for x,y in [(12,21),(22,42),(41,15),(48,46)]:d.line((x,y,x-2,y-7),fill=mid);d.rectangle((x-3,y-8,x,y-6),fill=light)
  else:
   d.ellipse((10,10,54,54),outline=dark,width=4);d.ellipse((13,13,51,51),outline=mid,width=1)
   for n in range(8):
    a=n*math.pi/4;x=32+math.cos(a)*22;y=32+math.sin(a)*22;d.line((x,y,x+math.cos(a)*4,y+math.sin(a)*4),fill=light,width=1)
   d.polygon([(32,20),(44,39),(20,39),(32,20)],outline=light);d.rectangle((30,29,34,34),fill=mid)
  reg(f'ground_{b}_{v}',im)

for f in range(6):
 reg(f'ice_{f}',spell('ice',f))
 reg(f'blink_{f}',spell('blink',f))


for b in range(8):
 reg(f'architecture_{b}',region_tile(b,'wall'))
 reg(f'bridge_{b}',region_tile(b,'bridge'))
 for f in range(2):reg(f'native_shot_{b}_{f}',native_shot(b,f))
 for f in range(4):
  reg(f'water_{b}_{f}',region_tile(b,'water',f))
  reg(f'ember_{b}_{f}',region_tile(b,'ember',f))
 for f in range(2):reg(f'shrine_{b}_{f}',region_tile(b,'shrine',f))
# Four small authored meat-and-bone pieces. Same 2x2 grid as all world art.
for v in range(4):
 im=Image.new('RGBA',(24,20));d=ImageDraw.Draw(im)
 d.polygon([(4,8),(8,4),(16,4),(21,9),(18,16),(8,17),(3,13)],fill='#210f20')
 d.polygon([(5,8),(10,5),(16,6),(19,10),(17,14),(9,15),(5,12)],fill=['#8e344b','#a34354','#743345','#913c50'][v])
 d.line([(7,9),(11,7),(15,8)],fill='#d06a72',width=2)
 if v==0:
  d.line([(12,13),(19,5)],fill='#9e8e80',width=4);d.line([(12,12),(19,5)],fill='#e4d9ba',width=2);d.rectangle((17,3,20,6),fill='#e4d9ba')
 elif v==1:
  d.rectangle((6,8,17,10),fill='#daceb3');d.rectangle((5,6,8,12),fill='#e9dfc4');d.rectangle((16,7,19,11),fill='#e9dfc4')
 elif v==2:
  d.line([(8,6),(15,6),(18,10),(15,14)],fill='#d7c9a9',width=3);d.line([(8,9),(13,9),(15,12)],fill='#f1e4c7',width=2)
 else:
  d.polygon([(10,5),(17,7),(17,12),(13,15),(9,11)],fill='#ded1b5');d.rectangle((11,8,12,9),fill='#59323a');d.rectangle((15,9,16,10),fill='#59323a')
 reg(f'remains_{v}',im)

from art_landmarks import supply as supply_art, detail as detail_art
for b in range(8):
 for f in range(2):
  reg(f'supply_{b}_{f}',supply_art(b,f))
  reg(f'detail_{b}_{f}',detail_art(b,f))
# Cards use the SAME authored district, surface, neighbour-mask and orientation
# as runtime. ImageY decreases as worldY increases. No invented scene thumbnails.
for b in range(8):
 preview=Image.new('RGBA',(512,240))
 floor=Image.open(ROOT/f'assets/maps/terrain_{b}.png')
 for y in range(-2,6):
  for x in range(-2,15):
   px=(x+2)*32;py=(5-y)*32
   crop=floor.crop(((x%4)*64,(y%4)*64,(x%4)*64+64,(y%4)*64+64))
   preview.alpha_composite(crop.resize((32,32),Image.Resampling.NEAREST),(px,py))
   k=stage_region(42,b,x,y);mask=stage_connections(42,b,x,y)
   if not k:
    surf=stage_surface(42,b,x,y)
    if surf:preview.alpha_composite(surface_tile(b,surf).resize((32,32),Image.Resampling.NEAREST),(px,py))
    if x%12==0 and y%12==0:preview.alpha_composite(floor_landmark(b).resize((32,32),Image.Resampling.NEAREST),(px,py))
   else:
    tile=connected_wall(b,mask) if k==1 else region_tile(b,['','wall','water','ember','shrine','bridge'][k])
    preview.alpha_composite(tile.resize((32,32),Image.Resampling.NEAREST),(px,py))
    if k==2:preview.alpha_composite(shore_tile(b,mask).resize((32,32),Image.Resampling.NEAREST),(px,py))
 for x,y,v in [(1,2,0),(7,3,1),(10,0,2),(4,-1,3)]:
  if stage_region(42,b,x,y)==0:preview.alpha_composite(environment_prop(b,v).resize((32,40),Image.Resampling.NEAREST),((x+2)*32,(5-y)*32-20))
 from art_heroes_v30 import pose as native_hero
 preview.alpha_composite(native_hero('player',0,'walk').resize((24,36),Image.Resampling.NEAREST),(68,144));preview.save(ROOT/f'assets/maps/preview_{b}.png')

from art_items_v29 import KEYS,icon
for key in KEYS:reg(f'upgrade_{key}',icon(key))

for tier,palette in [('green',['#203b35','#79d476','#e5f5ae','#f3ffe5']),('red',['#462139','#ef6680','#ffe2b6','#fff5dd'])]:
 for f in range(6):
  x,y,w,h=frames[f'gem_{f}'];im=ATLAS.crop((x,y,x+w,y+h))
  mapping=dict(zip([(20,56,63),(56,203,206),(193,255,242),(255,255,255)],palette))
  from PIL import ImageColor
  im.putdata([(*ImageColor.getrgb(mapping.get(p[:3],'#ffffff')),p[3]) if p[3] else p for p in im.getdata()])
  reg(f'gem_{tier}_{f}',im)

# Two non-overlapping48px seals share each remaining64x96 packing slot.
# 580 named regions in576 slots: no texture-page or RGBA memory increase.
from art_vows import KEYS as VOW_KEYS, icon as vow_icon
for i in range(0,8,2):
 im=Image.new('RGBA',(48,96));im.alpha_composite(vow_icon(VOW_KEYS[i]),(0,0));im.alpha_composite(vow_icon(VOW_KEYS[i+1]),(0,48))
 key=f'vow_pair_{i}';reg(key,im);x,y,w,h=frames.pop(key)
 for n in range(2):frames[f'vow_{VOW_KEYS[i+n]}']=[x,y+n*48,48,48]

ATLAS.save(ROOT/'assets/sprites/atlas.png');(ROOT/'assets/sprites/atlas.json').write_text(json.dumps(frames,indent=2))
print(f'{len(frames)} atlas cells; {ATLAS.size}; 3 heroes, 39 enemy clips, 8 biome terrain/preview pairs')

# Launcher uses the same authored pixels, not an anti-aliased vector portrait.
icon=Image.new('RGBA',(32,32),'#090d16');di=ImageDraw.Draw(icon)
di.rectangle((1,1,30,30),outline='#304b63');di.line((2,2,20,2),fill='#54dcd2');di.line((29,12,29,29),fill='#e16da7')
x,y,w,h=frames['player_idle_0'];portrait=ATLAS.crop((x,y,x+w,y+h)).resize((24,32),Image.Resampling.NEAREST)
icon.alpha_composite(portrait,(4,0))
icon.resize((256,256),Image.Resampling.NEAREST).save(ROOT/'android/app/src/main/res/drawable/icon.png')

fixtures=[[b,seed,x,y,stage_region(seed,b,x,y)] for b in range(8) for seed in [0,1,42] for x in range(-12,13,2) for y in range(-12,13,3)]
(ROOT/'assets/data/stage-fixtures.json').write_text(json.dumps(fixtures))
# Visual semantics parity too: quadrant orientation/mask and paths must not
# drift away from runtime when one authoring rule changes.
visual=[[b,seed,x,y,stage_connections(seed,b,x,y),stage_surface(seed,b,x,y)] for b in range(8) for seed in [0,1,42,999] for x in range(-14,15,2) for y in range(-14,15,2)]
(ROOT/'assets/data/stage-visual-fixtures.json').write_text(json.dumps(visual)+'\n')

# Semantic surface / actor / item finishing before final-size heading baking.
from art_finish_v29 import packed as finish_materials
print('Authored material pass:',finish_materials(ROOT))

# Final native-grid assets, including baked directional animation frames.
from art_pixel_v28 import finish as finish_pixel_grid
print('Final pixel grid:',finish_pixel_grid(ROOT))

# Native logical-pixel authoring after packing: no fractional anatomy conversion.
from art_native_v30 import finish as finish_native
print('Native authored detail:',finish_native(ROOT))
# Launcher must display the new hero too, not a portrait from before replacement.
meta=json.loads((ROOT/'assets/sprites/atlas.json').read_text())
atlas=Image.open(ROOT/'assets/sprites/atlas.png');x,y,w,h=meta['player_idle_0']
icon=Image.new('RGBA',(32,32),'#101a24');di=ImageDraw.Draw(icon)
di.line((1,30,1,1,30,1),fill='#718b7b');di.line((30,2,30,30,2,30),fill='#304650')
portrait=atlas.crop((x,y,x+w,y+h)).resize((24,32),Image.Resampling.NEAREST)
icon.alpha_composite(portrait,(4,0));icon.resize((256,256),Image.Resampling.NEAREST).save(ROOT/'android/app/src/main/res/drawable/icon.png')

# Constructed native enemy silhouettes, after inherited material finishing.
from art_world_v31 import finish as finish_enemy_shapes
print("Native enemy construction:",finish_enemy_shapes(ROOT))
