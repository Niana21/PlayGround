"""Material modelling and contact/cast shadows, 0.27.
Bounded stepped colour ramps; structural details follow anatomy, never noise.
All functions are deterministic and preserve the native two-world-unit pixel grid.
"""
from PIL import Image, ImageDraw, ImageColor
import math
# Distinct material vocabulary for every actual enemy, including all eight bosses.
SURFACES={
 'husk':('bone','#69776d','#b9b99f'),
 'stalker':('cloth','#786678','#b69a9f'),
 'brute':('armor','#807377','#b7a38e'),
 'warden':('bark','#728867','#b6bb94'),
 'bat':('wing','#66566b','#a18a9b'),
 'spitter':('sac','#718e7b','#afba96'),
 'charger':('armor','#8d6c73','#c7aa9a'),
 'wisp':('spirit','#7e8294','#c2c6bb'),
 'splitter':('sac','#7d6e8b','#b5a1b2'),
 'necromancer':('cloth','#6d7590','#b7b9b4'),
 'sentinel':('armor','#7b8190','#bbbbaa'),
 'reaper':('cloth','#806d86','#bcacb3'),
 'leech':('segment','#7e6676','#b6a39e'),
 'thorn':('bark','#806782','#bea5b5'),
 'shade':('spirit','#72758d','#b0b7b8'),
 'bellkeeper':('metal','#92806e','#bdb396'),
 'siren':('wing','#7b9aaf','#c0cbbf'),
 'regent':('armor','#a17b61','#ccba99'),
 'briarling':('bark','#6a8869','#b0b893'),
 'spore_archer':('cap','#83927a','#c1bda0'),
 'glass_scarab':('shell','#a19079','#c4cbb5'),
 'dune_oracle':('cloth','#a18b79','#c6c7b1'),
 'rime_moth':('wing','#809bac','#c0cec5'),
 'ice_hunter':('armor','#8096a4','#bfcbc0'),
 'mire_pod':('sac','#946f83','#c4a79e'),
 'blood_leech':('segment','#956f7f','#c7aea0'),
 'ossuary_guard':('bone','#8d8590','#c2b7a3'),
 'grave_scribe':('cloth','#858199','#c5b9b0'),
 'reef_ray':('wing','#6f979a','#b9c9b6'),
 'tide_stalker':('segment','#77999e','#bdc7b1'),
 'cinder_hound':('armor','#9b7460','#c9ae8c'),
 'ash_bloom':('bark','#a17b67','#cbb397'),
 'spark_wraith':('spirit','#8587a4','#c5c4ae'),
 'coil_acolyte':('metal','#8495a5','#c2c7b0'),
 'glass_matriarch':('shell','#a28c79','#c6cdb7'),
 'mire_heart':('sac','#a27b90','#cdb0a2'),
 'ossuary_king':('bone','#948795','#cbbda4'),
 'tide_leviathan':('segment','#799c9f','#c3ccb6'),
 'storm_archon':('metal','#8c95b1','#cccdb9'),
}
def mix(a,b,n,d=4):return tuple((a[i]*(d-n)+b[i]*n)//d for i in range(3))
def planes(im):
 """One-texel selective bevels on exposed material planes; no alpha/silhouette edit.
 Dark facial holes and bright focal details are excluded by luminance thresholds.
 The highlight has a single upper-left direction; lower-right edges turn cooler.
 """
 src=im.copy();out=im.copy();w,h=im.size
 for y in range(1,h-1):
  for x in range(1,w-1):
   p=src.getpixel((x,y));v=max(p[:3])
   if p[3]!=255 or not 55<=v<=165:continue
   up=src.getpixel((x,y-1));left=src.getpixel((x-1,y));right=src.getpixel((x+1,y));down=src.getpixel((x,y+1))
   if up[3]==0 and left[3]>0:
    out.putpixel((x,y),(*mix(p,(174,178,153),1),255))
   elif down[3]==0 and right[3]>0:
    out.putpixel((x,y),(*mix(p,(37,42,57),1),255))
 return out

LEGACY_SOURCE=[
 ['#163238','#31584f','#71a788','#b9e4b4'],['#3c293c','#775365','#bd8b83','#ffcb82'],
 ['#172b45','#365d76','#82bdce','#d5ffff'],['#392235','#713d60','#be6993','#f59dcb'],
 ['#252737','#514e65','#a097a1','#e0d2bc'],['#113343','#276776','#63c4c3','#c0ffff'],
 ['#322632','#704144','#be7053','#ffe0a0'],['#24283f','#514c80','#9690d5','#e8dfff']]
LEGACY_RAMPS={
 'bat':(4,['#2b2d3e','#555a71','#9293a5','#c8c6b2']),
 'wisp':(7,['#29374a','#5d7185','#a2b7b6','#d0d3bb']),
 'splitter':(0,['#263c37','#536e58','#91a17e','#c1c5a1']),
 'sentinel':(2,['#293746','#576f80','#96abb3','#c9cec2']),
 'reaper':(3,['#332c42','#675a78','#a08a9f','#ccbabd']),
 'leech':(4,['#322d3e','#67576c','#9d8797','#c7b6b0']),
 'thorn':(5,['#263d42','#4d7a7b','#91b4a8','#c4d1b6']),
 'shade':(6,['#3c3041','#7a5b75','#b18e9c','#d0b9aa']),
 'bellkeeper':(7,['#353246','#6a637e','#a49baa','#ccc3af'])}
def legacy_ramp(im,kind):
 # Exact authored material replacements, not a blanket tint over eyes/equipment.
 if kind not in LEGACY_RAMPS:return im
 source,target=LEGACY_RAMPS[kind]
 mapping={ImageColor.getrgb(a):ImageColor.getrgb(b) for a,b in zip(LEGACY_SOURCE[source],target)}
 mapping[(9,14,27)]=(20,28,39);mapping[(217,214,193)]=(198,192,169)
 out=im.copy()
 for y in range(im.height):
  for x in range(im.width):
   px=im.getpixel((x,y))
   if px[3] and px[:3] in mapping:out.putpixel((x,y),(*mapping[px[:3]],px[3]))
 return out

def enemy_finish(im,kind,f,pose):
 family,mid,hi=SURFACES[kind]
 small=planes(legacy_ramp(im.resize((32,40),Image.Resampling.NEAREST),kind));d=ImageDraw.Draw(small)
 bob=[0,0,-1,-1,0,1][f%6]
 if pose=='windup':bob=1
 if pose in ['release','dash']:bob=-1
 # Interior-only pen: all silhouette, equipment, eyes and feet remain intact.
 # These marks articulate material planes and seams rather than adding glitter.
 def l(points,c):
  layer=Image.new('RGBA',(32,40));ld=ImageDraw.Draw(layer)
  ld.line([(x,y+bob) for x,y in points],fill=c)
  for y in range(18,33):
   for x in range(3,29):
    p=layer.getpixel((x,y));base=small.getpixel((x,y))
    if p[3] and base[3]==255 and max(base[:3])>45:d.point((x,y),fill=p)
 if kind=='siren':
  # Long fin mantle, not the bat/moth wing coordinates.
  l([(16,21),(15,25),(15,29)],mid)
  l([(18,23),(18,27),(19,29)],'#4a657d')
  l([(14,29),(16,31),(18,30)],hi)
 elif family=='cloth':
  l([(11,21),(12,25),(10,29)],mid)
  l([(18,22),(18,26),(20,29)],'#353444')
  l([(10,29),(12,30),(14,29)],hi)
  l([(20,27),(21,30)],mid)
 elif family in ['armor','bone']:
  l([(10,20),(14,19),(17,21)],hi)
  l([(11,23),(14,24),(18,23)],mid)
  l([(18,22),(20,23),(19,26)],'#343340')
  if family=='bone':
   for yy in [24,27]:l([(11,yy),(15,yy+1)],hi)
  else:
   l([(12,26),(14,27),(17,26)],hi)
   l([(20,27),(21,29)],mid)
 elif family in ['bark','cap']:
  l([(11,20),(10,23),(12,26),(11,29)],mid)
  l([(18,21),(17,24),(19,27),(18,30)],'#343b3c')
  l([(12,21),(13,23)],hi)
  l([(21,25),(22,27)],mid)
 elif family in ['shell','metal']:
  l([(10,20),(13,18),(15,20),(14,24)],hi)
  l([(18,19),(21,22),(20,26)],mid)
  l([(16,23),(16,28)],'#3c3c4b')
  l([(10,27),(13,29),(15,28)],mid)
 elif family=='wing':
  for sg in [-1,1]:
   l([(16+sg*4,20),(16+sg*7,22),(16+sg*10,21)],mid)
   l([(16+sg*5,23),(16+sg*7,24)],hi)
 elif family=='segment':
  for n in range(4):
   xx=16+round(math.sin(f*math.tau/6+n*.7)*3);yy=22+n*3
   l([(xx-2,yy),(xx,yy-1),(xx+2,yy)],mid)
   l([(xx+2,yy+1),(xx+1,yy+2)],'#3b3544')
 elif family=='sac':
  l([(9,21),(10,19),(13,18)],hi)
  l([(21,21),(22,24),(20,26)],'#443649')
  l([(11,26),(14,28),(18,27)],mid)
 else:
  l([(12,20),(14,23),(13,26)],hi)
  l([(20,22),(18,26),(19,29)],mid)
 return small.resize((64,80),Image.Resampling.NEAREST)

def prop_finish(im,b,v):
 small=planes(im.resize((32,40),Image.Resampling.NEAREST));d=ImageDraw.Draw(small)
 # Material-specific secondary planes, clipped to opaque geometry. Shared shadow
 # is rendered separately, never baked into every object as a second dark puddle.
 base=small.copy()
 palettes=[('#51694e','#8e9369'),('#827b68','#b9a581'),('#66889a','#afc9c8'),('#735367','#ad8590'),('#716b79','#a69b98'),('#487d80','#8bada4'),('#6b5358','#a08068'),('#676e88','#a6a8b5')]
 mid,hi=palettes[b]
 layer=Image.new('RGBA',small.size);p=ImageDraw.Draw(layer)
 # Long structural seams, not tiled noise. Four layouts match tall, fallen,
 # branching and broad prop silhouettes in their existing authored positions.
 if v==0:
  p.line([(12,13),(11,21),(13,28),(12,33)],fill=mid)
  p.line([(13,14),(12,20)],fill=hi)
 elif v==1:
  p.line([(9,28),(15,29),(21,30)],fill=mid)
  p.line([(10,27),(15,28)],fill=hi)
 elif v==2:
  p.line([(9,21),(13,22),(17,21)],fill=hi)
  p.line([(18,29),(21,30),(23,29)],fill=mid)
 else:
  p.line([(13,24),(15,25),(19,24)],fill=mid)
  p.line([(12,23),(14,24)],fill=hi)
 for y in range(8,37):
  for x in range(3,29):
   if layer.getpixel((x,y))[3] and base.getpixel((x,y))[3]==255:
    d.point((x,y),fill=layer.getpixel((x,y)))
 return small.resize((64,80),Image.Resampling.NEAREST)

def shadow(kind):
 """64x24 stepped contact + down-right cast lobe in one draw, four alpha levels.
 Airborne shadows deliberately lack a hard contact core. No realtime light pass.
 """
 im=Image.new('RGBA',(32,12));d=ImageDraw.Draw(im)
 dark=(16,24,32,85);core=(12,19,27,170)
 if kind=='hover':
  d.polygon([(8,4),(13,2),(22,3),(27,6),(24,9),(14,10),(7,7)],fill=dark)
  d.polygon([(12,4),(20,4),(23,6),(20,8),(12,7)],fill=dark)
 elif kind=='low':
  d.polygon([(3,4),(9,2),(21,3),(29,7),(27,10),(16,10),(5,8)],fill=dark)
  d.polygon([(6,4),(20,4),(23,7),(18,8),(7,7)],fill=core)
 elif kind=='prop':
  d.polygon([(3,4),(10,2),(20,3),(29,8),(28,11),(17,11),(6,8)],fill=dark)
  d.polygon([(7,4),(19,3),(22,6),(18,8),(8,7)],fill=core)
 else:
  d.polygon([(7,3),(13,1),(19,2),(28,8),(26,10),(18,10),(8,7)],fill=dark)
  d.polygon([(9,3),(18,3),(22,6),(18,8),(9,6)],fill=core)
  d.line((12,3,18,4),fill=core,width=2)
 return im.resize((64,24),Image.Resampling.NEAREST)
