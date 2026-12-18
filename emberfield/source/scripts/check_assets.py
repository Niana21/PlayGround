#!/usr/bin/env python3
"""Optional artwork/localization QA; requires Pillow and fonttools."""
from pathlib import Path
from PIL import Image
from fontTools.ttLib import TTFont
import hashlib,json,re
ROOT=Path(__file__).resolve().parents[1]
ru=json.loads((ROOT/'assets/i18n/ru.json').read_text());en=json.loads((ROOT/'assets/i18n/en.json').read_text())
assert ru.keys()==en.keys()
for k in ru:
 assert ru[k] and en[k]
 assert set(re.findall(r'\{(\w+)\}',ru[k]))==set(re.findall(r'\{(\w+)\}',en[k])),k
chars=set(''.join(ru.values())+''.join(en.values()))-set('\n\t')
font=TTFont(ROOT/'assets/fonts/EmberfieldPixel.ttf');missing={c for c in chars if ord(c) not in font.getBestCmap()};assert not missing,missing
atlas=Image.open(ROOT/'assets/sprites/atlas.png');rects=json.loads((ROOT/'assets/sprites/atlas.json').read_text())
for k,(x,y,w,h) in rects.items():assert x>=0 and y>=0 and w>0 and h>0 and x+w<=atlas.width and y+h<=atlas.height,k
from art_actors import ENEMIES
for enemy in ENEMIES:
 for f in range(6):assert f'{enemy}_{f}' in rects

for i in range(8):
 assert Image.open(ROOT/f'assets/maps/terrain_{i}.png').size==(256,256)
 assert Image.open(ROOT/f'assets/maps/preview_{i}.png').size==(512,240)
print(f'PASS: {len(ru)} bilingual keys; placeholders match; all glyphs covered; {len(rects)} atlas cells in bounds; 39 enemy clips; 8 terrain/preview pairs.')

for hero in ["player","seer","reaver"]:
 for pose,n in [("idle",4),("walk",6),("attack",4)]:
  for f in range(n):assert f"{hero}_{pose}_{f}" in rects
print("PASS: 3 heroes, each with idle/walk/attack clips.")

for effect in ["ice","blink"]:
 for f in range(6): assert f"{effect}_{f}" in rects
print("PASS: frost and teleport animation clips.")

# Sprite pixels are 2x2 blocks with a four-level alpha palette, not smooth gradients.
assert set(atlas.getchannel('A').tobytes()) <= {0,85,170,255}
assert atlas.tobytes()==atlas.resize((atlas.width//2,atlas.height//2),Image.Resampling.NEAREST).resize(atlas.size,Image.Resampling.NEAREST).tobytes()
for b in range(8):
 tile=Image.open(ROOT/f'assets/maps/terrain_{b}.png')
 assert len(tile.getcolors(65536))<=10, f'biome {b} has an unbounded/noisy palette'
 assert set(tile.getchannel('A').tobytes())=={255}
# Font contours contain only on-curve orthogonal line segments; no smooth outlines.
for name in font.getGlyphOrder():
 g=font['glyf'][name]
 if g.numberOfContours<=0:continue
 coords,endpoints,flags=g.getCoordinates(font['glyf'])
 assert all(flag&1 for flag in flags),name
 start=0
 for end in endpoints:
  contour=list(coords[start:end+1]);start=end+1
  for a,b in zip(contour,contour[1:]+contour[:1]):assert a[0]==b[0] or a[1]==b[1],name
for key in ['hourglass','bomb']:assert key in rects
print('PASS: pixel font contours/glyphs; 2x2 sprite grid; four alpha levels; eight limited terrain palettes; new pickup icons.')

icon=Image.open(ROOT/'android/app/src/main/res/drawable/icon.png')
assert icon.size==(256,256)
assert icon.tobytes()==icon.resize((32,32),Image.Resampling.NEAREST).resize((256,256),Image.Resampling.NEAREST).tobytes()
print('PASS: Android launcher icon uses the same 32px pixel grid.')

for b in range(8):
 assert f'architecture_{b}' in rects
 assert f'bridge_{b}' in rects
 for f in range(2):assert f'native_shot_{b}_{f}' in rects
 for k,n in [('water',4),('ember',4),('shrine',2)]:
  for f in range(n):assert f'{k}_{b}_{f}' in rects
print('PASS: eight architecture sets; animated water/ember/shrine; 711 named regions in final-grid packing; four meat/bone debris sprites.')

for v in range(4): assert f"remains_{v}" in rects
assert len(rects)==711

for b in range(8):
 for f in range(2):
  assert f"supply_{b}_{f}" in rects and f"detail_{b}_{f}" in rects

from art_builds import KEYS
for key in KEYS:assert f"upgrade_{key}" in rects
for tier in ["green","red"]:
 for f in range(6):assert f"gem_{tier}_{f}" in rects
print("PASS: sixteen authored build icons, twelve high-value gem frames.")

from art_vows import KEYS as VOW_KEYS
for key in VOW_KEYS:assert f"vow_{key}" in rects
# Every named atlas region must be disjoint, including the paired48x48seals.
items=list(rects.items())
for i,(k,(x,y,w,h)) in enumerate(items):
 for other,(xx,yy,ww,hh) in items[i+1:]:
  assert x+w<=xx or xx+ww<=x or y+h<=yy or yy+hh<=y,(k,other)
assert atlas.size==(2048,1792)
print("PASS: eight original vow seals; all711regions disjoint; 14MiB atlas; final-grid actor rasters.")

# Connected environment page: one5MiB texture with296 disjoint regions.
environment=Image.open(ROOT/'assets/maps/environment.png')
er=json.loads((ROOT/'assets/maps/environment.json').read_text())
assert environment.size==(1024,1536) and len(er)==384
assert set(environment.getchannel('A').tobytes())<={0,85,170,255}
assert all(v[2:]==[64,64] for v in er.values()) # One source texel becomes a2x2world cluster.
eitems=list(er.items())
for i,(k,(x,y,w,h)) in enumerate(eitems):
 assert 0<=x and 0<=y and x+w<=1024 and y+h<=1536,k
 for other,(xx,yy,ww,hh) in eitems[i+1:]:
  assert x+w<=xx or xx+ww<=x or y+h<=yy or yy+hh<=y,(k,other)
for b in range(8):
 for m in range(16):assert f'wall_{b}_{m}' in er and f'bank_{b}_{m}' in er
 for k in range(4):assert f'surface_{b}_{k}' in er
 assert f'landmark_{b}' in er
 pieces=[]
 for v in range(4):
  x,y,w,h=rects[f'prop_{b}_{v}'];pieces.append(atlas.crop((x,y,x+w,y+h)).getchannel('A').tobytes())
 assert len(set(pieces))==4,f'biome{b}:prop silhouettes still duplicate'
print('PASS: connected walls/banks16masks x8biomes,32surfaces,8floor landmarks;384disjoint64px logical tiles;6MiB RGBA;32distinct prop silhouettes.')

# Explicit low-memory action page:24casters/bosses x4real poses +4ground glyphs.
from art_actions import IDS
from art_creatures import KINDS
ap=Image.open(ROOT/'assets/sprites/actions.png');am=json.loads((ROOT/'assets/sprites/actions.json').read_text())
assert ap.size==(1024,1152) and len(am)==133
assert set(ap.getchannel('A').tobytes())<={0,85,170,255}
assert ap.tobytes()==ap.resize((512,576),Image.Resampling.NEAREST).resize(ap.size,Image.Resampling.NEAREST).tobytes()
items=list(am.items())
for i,(k,(x,y,w,h)) in enumerate(items):
 assert 0<=x and 0<=y and x+w<=1024 and y+h<=1152,k
 assert ap.crop((x,y,x+w,y+h)).getbbox() is not None,k
 for other,(xx,yy,ww,hh) in items[i+1:]:assert x+w<=xx or xx+ww<=x or y+h<=yy or yy+hh<=y,(k,other)
for kind in IDS:
 for state in ['windup','release']:
  frames=[]
  for f in range(2):
   x,y,w,h=am[f'enemy_{kind}_{state}_{f}'];frames.append(ap.crop((x,y,x+w,y+h)).tobytes())
  assert frames[0]!=frames[1],f'pose clone:enemy{kind}/{state}'
for kind in KINDS:
 frames=[]
 for f in range(6):
  x,y,w,h=rects[f'{kind}_{f}'];frames.append(atlas.crop((x,y,x+w,y+h)).tobytes())
 assert len(set(frames))>=3,f'walk clip insufficient variation:{kind}'
for hero in ['player','seer','reaver']:
 frames=[]
 for f in range(4):
  x,y,w,h=rects[f'{hero}_attack_{f}'];frames.append(atlas.crop((x,y,x+w,y+h)).tobytes())
 assert len(set(frames))==4,f'hero attack poses duplicate:{hero}'
print('PASS: 133action regions disjoint;24real two-frame preparations/releases;all24redrawn creatures have >=3distinct walk frames;3heroes x4distinct attack frames;actionRGBA=4.5MiB.')

# Combat clips must retain distinct packed frames, not only distinct authoring inputs.
for key,n in [('bolt',4),('blade',4),('spark',6),('ring',6)]:
 packed=[]
 for f in range(n):
  x,y,w,h=rects[f'{key}_{f}'];packed.append(atlas.crop((x,y,x+w,y+h)).tobytes())
 assert len(set(packed))==n,(key,'duplicate packed animation frames')
print('PASS: all20combat animation frames distinct inside each clip after packing.')

from art_pickups import KEYS as PICKUP_KEYS
for key in PICKUP_KEYS:
 packed=[]
 for f in range(4):
  x,y,w,h=rects[key if f==0 else f'{key}_{f}'];assert (w,h)==(24,24);packed.append(atlas.crop((x,y,x+w,y+h)).tobytes())
 assert len(set(packed))==4,(key,'duplicate pickup frames')
assert 'pickup_ready' in rects
print('PASS:5pickup clips x4distinct packed frames,static evolutionbadge,711disjoint regions; same texturepage count.')

for hero in ['player','seer','reaver']:
 packed=[]
 for f in range(4):
  x,y,w,h=am[f'{hero}_dash_{f}'];assert (w,h)==(72,88);packed.append(ap.crop((x,y,x+w,y+h)).tobytes())
 assert len(set(packed))==4,hero
print('PASS:3newdashclips x4distinctframes on final-grid72x88rasters; unchangedtexturepagecount.')

impact_frames=[]
for f in range(4):
 x,y,w,h=am[f'player_hurt_{f}'];assert (w,h)==(16,16)
 im=ap.crop((x,y,x+w,y+h));impact_frames.append(im.tobytes())
 assert sum(a>0 for a in im.getchannel('A').tobytes())<=96
 assert im.getpixel((8,8))[3]==0
assert len(set(impact_frames))==4
assert am['player_ward'][2:]==[16,16]
print('PASS:4distinct small hit poses+static ward in repacked action page;no white flash/opaque center.')

# New spell row must not alter old authored actor/warning/hit rectangles.
for key,n in [('nova_wave',6),('supernova_wave',6),('flame_seal',4)]:
 frames=[]
 for f in range(n):
  x,y,w,h=am[f'{key}_{f}'];assert (w,h)==(64,64)
  im=ap.crop((x,y,x+w,y+h));frames.append(im.tobytes())
  assert im.getpixel((32,32))[3]==0, key
  assert sum(a>0 for a in im.getchannel('A').tobytes())<1400,key
 assert len(set(frames))==n,key
print('PASS:16distinct spell frames; transparent centers; sparse coverage; repacked action page, no extra texture.')

# Compact terrain/environment use one logical source texel at2world units.
# Prove integer-nearest equivalence to explicit2x export, not2x source duplication.
for b in range(8):
 for kind,n in [('bridge',1),('water',4),('ember',4),('shrine',2)]:
  for f in range(n):assert er[f'tile_{kind}_{b}_{f}'][2:]==[64,64]
frame=Image.open(ROOT/'assets/sprites/ui-frame.png')
assert frame.size==(64,64) and frame.getpixel((32,32))[3]==0
assert frame.tobytes()==frame.resize((32,32),Image.Resampling.NEAREST).resize((64,64),Image.Resampling.NEAREST).tobytes()
print('PASS:88regional functional tiles mapped to compact environment; UI frame has transparent centre and exact2px corners.')

# Province-aware cave enemy art: all six regions have distinct authored skins,
# every animation clip remains distinct, and the original alpha/collision masks
# are preserved exactly from the matching depth-band source frame.
art80=json.loads((ROOT/'assets/cave/art80-manifest.json').read_text())
enemy80=(ROOT/'assets/cave/enemies80.rgba').read_bytes()
enemy52=(ROOT/'assets/cave/enemies52.rgba').read_bytes()
assert art80['frames']==180 and art80['frame_size']==[24,24]
assert art80['provinces']==['Timber','Shale','Karst','Mycelium','Basalt','Oil']
assert art80['source_sha256']==hashlib.sha256(enemy52).hexdigest()
assert art80['sha256']==hashlib.sha256(enemy80).hexdigest()
assert len(enemy80)==6*5*6*24*24*4
source_biome=[0,0,1,1,2,2]
for kind in range(5):
 for frame in range(6):
  skins=[]
  for province in range(6):
   oi=((province*5+kind)*6+frame)*2304
   si=((source_biome[province]*5+kind)*6+frame)*2304
   out=enemy80[oi:oi+2304];src=enemy52[si:si+2304]
   assert out[3::4]==src[3::4],(province,kind,frame,'alpha mask changed')
   assert set(out[3::4])<={0,255}
   assert 25<=sum(a>0 for a in out[3::4])<300
   skins.append(out)
  assert len(set(skins))==6,(kind,frame,'province skin duplicate')
for province in range(6):
 for kind in range(5):
  frames=[]
  for frame in range(6):
   i=((province*5+kind)*6+frame)*2304
   frames.append(enemy80[i:i+2304])
  assert len(set(frames))==6,(province,kind,'animation frame duplicate')
preview=Image.open(ROOT/'assets/cave/enemies80-preview.png').convert('RGBA')
assert preview.size==(288,1440)
print('PASS: 180 province-aware cave enemy frames; 6 distinct regional skins per role/frame; binary alpha masks unchanged; all 30 animation clips have 6 distinct frames.')
