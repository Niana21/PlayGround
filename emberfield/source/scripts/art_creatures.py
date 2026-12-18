"""0.15 original enemy silhouettes/poses on a32x40 logical pixel grid.
24 regional species/bosses: shapes are authored separately, never palette swaps.
"""
from PIL import Image,ImageDraw
import math
KINDS=['briarling','spore_archer','glass_scarab','dune_oracle','rime_moth','ice_hunter','mire_pod','blood_leech','ossuary_guard','grave_scribe','reef_ray','tide_stalker','cinder_hound','ash_bloom','spark_wraith','coil_acolyte','warden','glass_matriarch','siren','mire_heart','ossuary_king','tide_leviathan','regent','storm_archon']
PAL=[('#152b28','#3b6550','#83a86c','#d5e5a2'),('#372d29','#84644a','#c8a875','#8ee4df'),('#17283e','#416984','#96c7d9','#e4f6f0'),('#2c2030','#74485e','#c8839d','#f5c0b7'),('#24212e','#61596b','#b4a99c','#f0dbc0'),('#12303a','#307586','#88bcb9','#d4f6cf'),('#2d2029','#7c4540','#d8885d','#ffe0a0'),('#1e2940','#535c8b','#a1a7ce','#e3eac1')]
O='#090e1b';BONE='#e0d9c4'
def creature(kind,f,pose='walk'):
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im)
 i=KINDS.index(kind);b=i//2 if i<16 else [0,1,2,3,4,5,6,7][i-16]
 dark,mid,hi,ac=PAL[b];step=[-1,0,1,1,0,-1][f%6];bob=[0,0,-1,-1,0,1][f%6]
 from art_native_detail import PALETTES as BASE_PALETTES,details as base_details
 from art_regional_v20 import PALETTES as NEW_PALETTES,details as new_details
 PALETTES={**BASE_PALETTES,**NEW_PALETTES}
 details=new_details if kind in NEW_PALETTES else base_details
 if kind in PALETTES:
  dark,mid,hi,ac=PALETTES[kind];step=[-2,-1,1,2,1,-1][f%6]
 wind=pose=='windup';release=pose=='release';dash=pose=='dash';active=release or dash
 if wind:step=-1 if f%2==0 else 1;bob=1
 if active:bob=-1
 def p(pts,c):d.polygon([(x,y+bob) for x,y in pts],fill=c)
 def l(pts,c,w=1):d.line([(x,y+bob) for x,y in pts],fill=c,width=w)
 def r(box,c):x,y,xx,yy=box;d.rectangle((x,y+bob,xx,yy+bob),fill=c)
 def eye(x,y,c=ac):r((x,y,x+1,y+1),c)
 if kind=='briarling':
  for x,off in [(9,step),(21,-step)]:l([(15,27),(x,32),(x+off-3,36)],O,4);l([(15,27),(x,32),(x+off-3,36)],mid,2)
  p([(8,14),(9,7),(4,2),(12,6),(16,1),(20,7),(29,3),(24,12),(26,27),(21,32),(10,31),(5,24)],O)
  p([(10,14),(11,9),(16,7),(22,11),(24,25),(20,29),(10,27),(8,22)],mid)
  l([(13,10),(12,18),(15,25),(12,28)],hi);l([(20,14),(18,21),(21,26)],dark,2)
  for x,y in [(5,19),(25,16),(23,26)]:p([(x,y+4),(x-4,y-3),(x+2,y)],hi)
  eye(12,16);eye(19,16);r((15,22,17,24),dark)
 elif kind=='spore_archer':
  for x,off in [(11,step),(20,-step)]:l([(x,27),(x+off,35)],O,4);l([(x,27),(x+off,35)],hi,2)
  p([(9,18),(22,18),(24,29),(17,32),(8,28)],O);p([(11,19),(20,19),(21,28),(16,30),(10,26)],mid)
  p([(2,17),(5,9),(13,4),(23,6),(30,14),(29,19),(21,21),(8,21)],O)
  p([(4,16),(8,10),(14,6),(22,8),(27,13),(28,17)],mid);l([(5,18),(27,18)],hi,2)
  for x,y in [(10,10),(19,9),(23,14)]:r((x,y,x+2,y+1),ac)
  eye(12,22);eye(17,22)
  # Hand pulls the string toward the body, not a bobbed duplicate pose.
  bow=28 if not release else 30;pull=19-f%2*2 if wind else 25
  l([(26,20),(bow,24),(bow,30),(26,34)],hi,2);l([(26,20),(pull,27),(26,34)],ac)
  l([(20,27),(31 if release else 29,27)],BONE);r((pull-1,26,pull+1,28),mid)
 elif kind in ('glass_scarab','glass_matriarch'):
  boss=kind=='glass_matriarch'
  for n in range(3):
   y=18+n*5;off=step*(1 if n%2 else -1)
   for x,sg in [(10,-1),(21,1)]:l([(x,y),(x+sg*5,y-2+off),(x+sg*8,y+3+off)],O,3);l([(x,y),(x+sg*5,y-2+off),(x+sg*8,y+3+off)],hi)
  p([(10,12),(21,12),(26,23),(23,31),(16,35),(8,31),(5,23)],O)
  p([(11,14),(20,14),(23,23),(20,30),(15,32),(9,28),(8,21)],mid)
  p([(11,16),(15,17),(14,29),(10,26)],hi);p([(18,17),(21,21),(19,27),(17,29)],dark)
  l([(16,16),(16,31)],ac);p([(12,10),(11,5),(15,8),(19,5),(21,11),(18,16),(13,15)],O);eye(12,10);eye(18,10)
  if wind:p([(10,18),(5,11-f%2*2),(2,16),(6,24)],hi);p([(21,18),(27,10-f%2*2),(30,16),(25,25)],hi)
  if dash:l([(8,15),(3,11)],ac,2);l([(23,15),(29,11)],ac,2)
  if boss:
   l([(22,30),(29,28),(30,16),(27,5),(22,4)],O,4);l([(22,30),(28,27),(28,16),(25,7),(22,6)],hi,2)
   p([(20,2),(25,3),(23,10),(21,7)],ac)
   for x in [11,17,22]:p([(x,16),(x-2,10),(x+2,13)],ac)
 elif kind=='dune_oracle':
  # Suspended hourglass vessel with broad ceramic shoulders; no skull robe.
  p([(7,11),(12,7),(20,7),(26,12),(23,20),(20,24),(25,31),(23,35),(9,35),(7,31),(12,23),(8,18)],O)
  p([(9,12),(13,10),(19,10),(23,13),(20,20),(16,24),(11,18)],mid)
  p([(12,27),(16,23),(20,27),(22,32),(10,32)],hi);r((13,11,19,13),hi);l([(15,16),(16,21),(17,16)],ac)
  l([(6,7),(10,3),(22,3),(26,7)],hi,2);l([(9,5),(23,5)],ac)
  for x,sg in [(7,-1),(25,1)]:l([(x,15),(x+sg*3,22),(x,27)],hi,2)
  if wind or active:
   radius=3+f%2;p([(16,20-radius),(16+radius,20),(16,20+radius),(16-radius,20)],ac);eye(15,18,'#fff5d5')
 elif kind=='rime_moth':
  spread=3 if wind else [0,2,4,2,0,-1][f%6]
  for sg in [-1,1]:
   p([(16,16),(16+sg*(11+spread//2),5),(16+sg*15,18),(16+sg*11,27),(16+sg*3,25)],O)
   p([(16+sg*2,16),(16+sg*(10+spread//2),8),(16+sg*12,18),(16+sg*9,24),(16+sg*3,22)],mid)
   l([(16+sg*3,17),(16+sg*9,13),(16+sg*8,20)],hi,2);r((16+sg*9,17,17+sg*9,18),ac)
  p([(14,12),(18,12),(20,25),(16,32),(12,25)],O);l([(16,14),(16,27)],hi,3)
  l([(14,13),(11,7),(10,8)],ac);l([(18,13),(21,7),(22,8)],ac)
 elif kind=='ice_hunter':
  # Low broad tusked predator with one long ice lance; different from guard.
  for x,off in [(7,step),(23,-step)]:l([(x,26),(x+off,35)],O,4);l([(x,26),(x+off,35)],mid,2)
  p([(6,18),(9,8),(16,4),(23,8),(26,21),(22,30),(11,31),(5,25)],O)
  p([(8,19),(11,10),(16,7),(21,10),(23,22),(20,28),(11,28)],mid)
  p([(11,12),(16,9),(22,15),(18,21),(11,19)],hi);eye(12,15,O);eye(18,15,O)
  p([(10,19),(9,26),(14,21)],BONE);p([(21,19),(23,25),(18,21)],BONE)
  tip=6-f%2*2 if wind else 1 if dash else 10;l([(27,36),(27,tip)],O,3);l([(27,35),(27,tip)],hi)
  p([(27,tip),(23,tip+7),(27,tip+5),(31,tip+7)],ac)
 elif kind in ('mire_pod','mire_heart'):
  boss=kind=='mire_heart';open_=active or (not wind and f%6 in [2,3])
  for n in range(5):
   x=3+n*6;l([(16,27),(x,32),(x+step,36)],O,3);l([(16,27),(x,32),(x+step,36)],mid)
  p([(3,23),(4,14),(10,8),(22,7),(28,13),(30,24),(23,30),(10,30)],O)
  p([(5,22),(7,14),(12,10),(21,10),(26,15),(27,23),(21,27),(11,27)],mid)
  if open_:
   p([(8,17),(12,13),(22,13),(25,18),(20,24),(12,23)],dark)
   for x in [11,16,21]:p([(x,15),(x+2,19),(x+3,14)],BONE)
  else:l([(8,20),(14,23),(23,20)],dark,2)
  for x,y in [(8,14),(19,11),(25,20)]:r((x,y,x+2,y+2),hi)
  if boss:
   for x,y in [(6,10),(15,6),(24,9)]:l([(x+2,y+6),(x,y-4)],hi,3);p([(x,y-4),(x+3,y-7),(x+6,y-3),(x+3,y)],ac)
   p([(12,16),(17,12),(22,17),(17,23)],ac);l([(17,14),(17,20)],BONE)
 elif kind=='blood_leech':
  for n in range(7):
   x=15+round(math.sin(f*.7+n*.7)*4);y=32-n*3
   d.ellipse((x-5,y-3+bob,x+5,y+4+bob),fill=O);d.ellipse((x-3,y-2+bob,x+3,y+2+bob),fill=mid);l([(x-2,y-2),(x,y-2)],hi)
  p([(8,13),(12,7),(22,7),(26,14),(22,22),(12,22)],O);p([(11,13),(14,10),(21,10),(23,14),(20,19),(13,19)],hi)
  r((14,12,21,17),dark)
  for x in [14,18,21]:l([(x,12),(x-1,15)],BONE)
 elif kind=='ossuary_guard':
  for x,off in [(10,step),(20,-step)]:r((x,28+off,x+3,36+off),O);r((x,29+off,x+2,34+off),hi)
  p([(10,14),(22,14),(26,29),(19,33),(10,29),(7,20)],O);r((11,16,22,27),mid)
  for y in [18,22,26]:l([(12,y),(20,y+1)],hi)
  p([(10,12),(11,5),(21,4),(24,12),(20,17),(13,16)],O);r((13,7,21,12),BONE);eye(14,10,O);eye(19,10,O)
  p([(2,18),(11,17),(14,29),(8,35),(2,31)],O);p([(4,20),(10,20),(12,28),(8,32),(4,29)],mid);l([(8,22),(8,28)],BONE)
  l([(27,35),(27,6)],hi,2);p([(27,3),(23,11),(31,10)],BONE)
 elif kind=='grave_scribe':
  p([(8,16),(10,7),(15,3),(22,6),(25,15),(21,20),(26,34),(7,35),(10,24)],O)
  p([(11,14),(12,9),(16,6),(15,13),(14,21),(11,30),(21,31)],mid)
  r((15,11,21,16),BONE);eye(16,13,O);eye(20,13,O)
  by=19-f%2*2 if wind else 24+f%2 if release else 22
  p([(1,by),(9,by-3),(16,by),(23,by-3),(30,by),(28,by+8),(16,by+10),(3,by+7)],O)
  p([(3,by),(9,by-1),(15,by+2),(15,by+7),(5,by+5)],BONE);p([(17,by+2),(23,by-1),(28,by),(26,by+5),(17,by+7)],hi)
  l([(16,by+1),(16,by+9)],dark)
  for y in [by+2,by+4]:l([(6,y),(11,y+1)],mid);l([(20,y+1),(25,y)],dark)
 elif kind=='reef_ray':
  flap=[0,2,3,1,-1,-2][f%6]
  p([(16,10),(9,12),(1,6+flap),(3,22),(12,27),(16,24),(20,27),(29,22),(31,6-flap),(23,12)],O)
  p([(15,13),(10,15),(3,11+flap),(6,21),(13,24),(16,21),(20,24),(26,21),(29,11-flap),(22,15),(17,13)],mid)
  l([(4,12+flap),(11,20),(16,19),(22,20),(28,12-flap)],hi,2)
  p([(14,24),(17,24),(20,34),(17,31),(15,38),(14,32)],O);l([(16,25),(17,33)],hi)
  eye(12,16);eye(20,16)
 elif kind=='tide_stalker':
  # Sideways crab, not a crowned worm; articulated claws open to teleport.
  for sg in [-1,1]:
   for n in range(3):l([(16+sg*7,23+n*2),(16+sg*12,25+n*3+step),(16+sg*14,30+n*2)],O,3);l([(16+sg*7,23+n*2),(16+sg*12,25+n*3+step)],hi)
   y=9-f%2*2 if wind else 15+step
   l([(16+sg*7,21),(16+sg*12,y+5)],mid,3)
   p([(16+sg*10,y+7),(16+sg*15,y+4),(16+sg*14,y-2),(16+sg*11,y+1),(16+sg*9,y-2),(16+sg*8,y+4)],O)
   l([(16+sg*13,y+3),(16+sg*11,y+4)],ac,2)
  p([(8,17),(13,13),(21,14),(25,20),(23,27),(11,29),(6,24)],O);p([(10,18),(14,16),(20,16),(23,21),(20,25),(11,26),(9,23)],mid)
  l([(11,20),(15,18),(20,19)],hi);eye(12,14);eye(20,14)
 elif kind=='cinder_hound':
  crouch=2+f%2 if wind else 0
  for x,off in [(6,step),(12,-step),(21,-step),(26,step)]:l([(x,26+crouch),(x+off,35)],O,3);l([(x,28+crouch),(x+off,34)],hi)
  p([(3,20+crouch),(10,16+crouch),(19,17+crouch),(23,12+crouch),(29,15+crouch),(31,23+crouch),(25,28+crouch),(9,29+crouch),(3,25+crouch)],O)
  p([(5,21+crouch),(11,19+crouch),(20,19+crouch),(24,15+crouch),(28,18+crouch),(28,23+crouch),(23,25+crouch),(10,26+crouch)],mid)
  for x in [8,14,19]:p([(x,20+crouch),(x-1,12+f%3),(x+3,16),(x+4,10+f%2),(x+5,20+crouch)],hi)
  eye(25,19+crouch);l([(26,24+crouch),(30,22+crouch)],BONE)
  l([(4,22),(1,16),(4,9+f%3)],hi,2)
 elif kind=='ash_bloom':
  for x in [5,13,23,28]:l([(16,29),(x,35),(x-2,37)],mid,2)
  l([(16,34),(16,20)],O,5);l([(16,32),(16,21)],hi,2)
  for n in range(6):
   a=n*math.tau/6;rad=7-f%2 if wind else 12+step
   x=16+round(math.cos(a)*rad);y=18+round(math.sin(a)*rad)
   p([(16,22),(x-3,y+2),(x,y-6),(x+3,y),(18,23)],O);l([(16,21),(x,y-2)],mid,3);l([(16,20),(x,y-4)],hi)
  p([(12,16),(17,12),(22,18),(18,24),(12,23)],dark);eye(15,17);eye(19,18)
 elif kind=='spark_wraith':
  p([(11,12),(8,6),(14,9),(18,3),(22,11),(27,14),(23,24),(27,31),(20,29),(17,36),(12,31),(5,32),(9,24),(6,19)],O)
  p([(12,14),(14,10),(18,8),(20,14),(24,16),(20,23),(22,28),(17,27),(15,32),(12,26),(8,28),(12,22),(9,18)],mid)
  p([(13,14),(19,12),(21,18),(17,23),(12,19)],hi);eye(13,16,O);eye(18,16,O)
  for x,y in [(3,9+step),(27,6-step),(4,27-step)]:l([(x,y),(x+2,y+3),(x,y+5)],ac)
 elif kind=='coil_acolyte':
  p([(11,9),(21,9),(25,28),(21,34),(11,34),(7,28)],O);r((13,10,19,31),dark)
  for yy,w in [(12,7),(18,10),(24,11),(30,8)]:
   r((16-w,yy,16+w,yy+3),mid);l([(17-w,yy),(15+w,yy)],hi)
  core=3+f%2 if wind else 4-f%2 if release else 2+f%2
  p([(16,17-core),(16+core,18),(16,22+core),(16-core,18)],ac)
  p([(16,1),(21,6),(16,11),(11,6)],hi);l([(16,3),(16,8)],ac)
  for sg in [-1,1]:l([(16+sg*10,30),(16+sg*12,34),(16+sg*7,37)],hi)
 elif kind=='warden':
  # Eight-point antler canopy, wooden cage chest, heavy roots; not a large hero.
  for x,off in [(9,step),(22,-step)]:l([(x,27),(x+off,34),(x-3,37)],O,4);l([(x,27),(x+off,34)],mid,2)
  p([(7,17),(11,12),(22,12),(27,20),(25,29),(18,33),(8,28)],O);p([(10,18),(13,15),(20,15),(24,21),(22,27),(17,30),(11,26)],mid)
  for x in [12,17,21]:l([(x,18),(x-1,26)],hi)
  p([(12,12),(12,7),(21,7),(22,13),(17,19)],BONE);eye(13,11,O);eye(19,11,O)
  for sg in [-1,1]:
   l([(16+sg*4,9),(16+sg*9,6),(16+sg*10,1)],O,3);l([(16+sg*4,9),(16+sg*9,6),(16+sg*10,1)],hi)
   l([(16+sg*8,6),(16+sg*14,3)],hi);l([(16+sg*10,6),(16+sg*14,9)],hi)
  if wind:p([(12,21),(17,17-f%2),(21,21),(17,26+f%2)],ac)
 elif kind=='siren':
  # Winged ice cantor, crown/head and arms separated by negative space.
  for sg in [-1,1]:
   p([(16+sg*5,17),(16+sg*13,10+step),(16+sg*15,25+step),(16+sg*9,23),(16+sg*5,30)],O)
   l([(16+sg*6,18),(16+sg*12,14),(16+sg*12,22)],hi,2)
  p([(11,12),(10,5),(14,8),(16,1),(19,8),(23,5),(22,13),(19,18),(22,31),(17,36),(10,31),(13,19)],O)
  p([(13,12),(16,10),(20,12),(19,18),(18,26),(20,31),(16,33),(12,30),(15,21)],mid)
  r((13,12,20,17),hi);eye(14,14,O);eye(19,14,O);l([(14,7),(16,4),(19,9)],ac)
  if wind or release:l([(10,22),(6,18-f%2*2 if wind else 12+f%2*2)],ac,2);l([(22,22),(26,18-f%2*2 if wind else 12+f%2*2)],ac,2)
 elif kind=='ossuary_king':
  # A walking funerary throne carried by bone legs, not a guard recolour.
  for x,off in [(6,step),(13,-step),(21,step),(27,-step)]:l([(x,28),(x+off,36)],O,3);l([(x,28),(x+off,35)],BONE)
  p([(4,8),(27,8),(29,31),(3,31)],O);r((6,10,25,29),mid)
  for x in [7,24]:r((x,10,x+1,27),hi)
  p([(11,12),(12,7),(21,7),(22,14),(19,19),(22,27),(10,27),(13,18)],O);r((13,10,20,15),BONE);eye(14,12,O);eye(19,12,O)
  p([(10,7),(9,1),(14,5),(17,0),(20,5),(25,1),(23,8)],hi)
  r((3,22,9,25),hi);r((24,22,29,25),hi)
  if wind or release:l([(10,25),(16,21-f%2*2),(23,25)],ac,2)
 elif kind=='tide_leviathan':
  for n in range(5):
   y=29-n*3;xx=16+round(math.sin(f*.7+n*.9)*3)
   p([(xx-6,y-3),(xx+6,y-3),(xx+9,y+1),(xx,y+5),(xx-9,y+1)],O);l([(xx-5,y-2),(xx,y),(xx+5,y-2)],mid,3)
  for sg in [-1,1]:p([(16+sg*5,20),(16+sg*14,13),(16+sg*11,27),(16+sg*5,28)],hi)
  p([(9,14),(8,5),(13,9),(16,1),(20,8),(26,4),(24,15),(20,21),(12,20)],O)
  p([(11,14),(13,11),(21,11),(23,15),(20,18),(13,18)],hi);eye(12,13,O);eye(20,13,O)
  p([(12,18),(16,23+f%2 if wind else 21+f%2),(21,18)],ac)
  l([(16,31),(13+step,37),(20,35)],hi,2)
 elif kind=='regent':
  # Horned furnace with shoulder chimneys and a hammer arm.
  for x,off in [(10,step),(21,-step)]:r((x,28+off,x+3,36+off),O);r((x,29+off,x+2,34+off),mid)
  p([(7,15),(24,15),(27,29),(20,33),(10,31),(5,24)],O);r((9,17,23,28),mid)
  for x in [10,16,22]:l([(x,20),(x,26)],hi)
  p([(11,12),(10,5),(14,7),(16,1),(21,6),(24,2),(23,14),(19,18),(13,17)],O);r((13,9,21,14),hi);eye(14,11,O);eye(19,11,O)
  for x in [5,24]:r((x,10,x+3,19),dark);p([(x,10),(x-1,3+f%3),(x+2,6),(x+4,1+f%2),(x+3,11)],hi)
  hammer_y=11-f%2*2 if wind else 24 if dash else 18+step;l([(27,hammer_y),(27,34)],BONE,2);r((23,hammer_y,31,hammer_y+5),mid)
 elif kind=='storm_archon':
  # Four induction arms orbit a suspended engine; cross-shaped boss silhouette.
  for sg in [-1,1]:
   for y in [12+step,26-step]:
    l([(16+sg*5,20),(16+sg*11,y)],O,4);l([(16+sg*5,20),(16+sg*11,y)],hi,2)
    r((16+sg*11-2,y-4,16+sg*11+2,y+3),mid);l([(16+sg*11-1,y-3),(16+sg*11+1,y-3)],ac)
  p([(11,10),(16,4),(22,10),(24,24),(16,34),(8,25)],O)
  p([(12,12),(16,8),(20,12),(21,24),(16,29),(11,24)],mid)
  for y in [14,20,26]:l([(12,y),(20,y)],hi)
  p([(16,12-f%2 if wind else 15),(21,20),(16,27+f%2 if release else 25+f%2),(11,20)],ac);l([(16,17),(16,22)],'#f3f7dc')
  p([(16,0),(20,4),(16,8),(12,4)],hi);l([(16,31),(16,37)],hi,2)
 if kind in PALETTES:details(kind,f,pose,p,l,r)
 from art_volume_v27 import enemy_finish
 return enemy_finish(im.resize((64,80),Image.Resampling.NEAREST),kind,f,pose)
