"""Authored 32x40 pixel silhouettes. Independent shapes, not hue-shifted clones."""
from PIL import Image, ImageDraw
import math
HEROES=['player','seer','reaver']
ENEMIES=['husk','stalker','brute','warden','bat','spitter','charger','wisp','splitter','necromancer','sentinel','reaper','leech','thorn','shade','bellkeeper','siren','regent','briarling','spore_archer','glass_scarab','dune_oracle','rime_moth','ice_hunter','mire_pod','blood_leech','ossuary_guard','grave_scribe','reef_ray','tide_stalker','cinder_hound','ash_bloom','spark_wraith','coil_acolyte','glass_matriarch','mire_heart','ossuary_king','tide_leviathan','storm_archon']
O='#090e1b';BONE='#d9d6c1'
def actor(kind,f,pose='walk'):
 from art_core_enemies import KINDS as CORE,enemy
 if kind in CORE:return enemy(kind,f,pose)
 if kind in HEROES:
  from art_heroes_v27 import hero
  return hero(kind,f,pose)
 from art_creatures import KINDS,creature
 if kind in KINDS:return creature(kind,f,pose)
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im);idx=ENEMIES.index(kind)
 bob=[0,0,-1,-1,0,1][f%6];step=[-1,0,1,1,0,-1][f%6] if pose=='walk' else 0
 attack=pose=='attack'; y=bob; a=f*math.tau/6
 palettes=[('#163238','#31584f','#71a788','#b9e4b4'),('#3c293c','#775365','#bd8b83','#ffcb82'),('#172b45','#365d76','#82bdce','#d5ffff'),('#392235','#713d60','#be6993','#f59dcb'),('#252737','#514e65','#a097a1','#e0d2bc'),('#113343','#276776','#63c4c3','#c0ffff'),('#322632','#704144','#be7053','#ffe0a0'),('#24283f','#514c80','#9690d5','#e8dfff')]
 b=(idx-18)//2 if 18<=idx<34 else {3:0,16:2,17:6,34:1,35:3,36:4,37:5,38:7}.get(idx,idx%8)
 dark,mid,light,accent=palettes[b]
 def poly(pts,c):d.polygon([(x,yy+y) for x,yy in pts],fill=c)
 def rect(box,c):x1,y1,x2,y2=box;d.rectangle((x1,y1+y,x2,y2+y),fill=c)
 def line(pts,c,w=1):d.line([(x,yy+y) for x,yy in pts],fill=c,width=w)
 def eye(x,yy,c=accent):rect((x,yy,x+1,yy+1),c)
 def mask(x=13,yy=10):
  poly([(x,yy),(x+7,yy),(x+7,yy+6),(x+4,yy+9),(x,yy+7)],BONE);rect((x+1,yy+2,x+2,yy+3),O);rect((x+5,yy+2,x+6,yy+3),O);line([(x+3,yy+5),(x+3,yy+7)],mid)
 # Grounded feet animate independently from silhouette; no filtered rotations.
 if kind=='spore_archer':
  # A squat fungus marksman, no longer a recoloured briarling with a bow.
  for x,off in [(11,step),(20,-step)]:line([(x,28),(x+off,35)],light,3)
  poly([(9,18),(22,18),(25,29),(19,33),(10,30),(7,25)],O)
  poly([(11,19),(21,19),(22,28),(17,30),(10,27)],mid)
  poly([(2,17),(4,10),(12,5),(23,6),(29,12),(30,18),(23,21),(7,21)],O)
  poly([(4,16),(7,11),(13,7),(22,8),(27,13),(28,17)],mid)
  line([(5,18),(27,18)],accent,2)
  rect((10,10,13,12),light);rect((20,12,23,13),light)
  eye(12,22);eye(18,22)
  line([(25,20),(29,23),(29,30),(25,33)],light,2);line([(25,20),(25,33)],accent)
  line([(22,27),(31,27)],BONE)
 elif kind=='coil_acolyte':
  # Floating induction cage: silhouette is a machine, not another skull robe.
  poly([(11,8),(21,8),(25,29),(21,34),(11,34),(7,29)],O)
  rect((14,10,18,31),dark)
  for yy,w in [(12,8),(18,11),(24,12),(30,9)]:
   rect((16-w,yy,16+w,yy+3),mid);line([(17-w,yy),(15+w,yy)],light)
  poly([(16,2),(21,7),(16,12),(11,7)],accent)
  line([(6,31),(4,34),(10,37)],light);line([(25,31),(28,34),(22,37)],light)
  if f%3!=0:line([(3,17),(6,20),(3,23)],accent);line([(29,12),(26,15),(29,18)],accent)
 elif kind=='cinder_hound':
  # Four readable articulated legs, long muzzle and ember tail; no crown slug.
  for x,off in [(7,step),(13,-step),(21,-step),(26,step)]:
   line([(x,27),(x+off,35)],O,3);line([(x,28),(x+off,34)],light)
   line([(x+off-1,35),(x+off+2,35)],mid)
  line([(7,24),(3,18),(1,12)],mid,3)
  poly([(4,21),(10,17),(19,18),(22,12),(27,12),(28,18),(31,21),(30,26),(24,29),(11,29),(5,27)],O)
  poly([(6,22),(11,19),(20,20),(23,16),(26,16),(27,21),(30,22),(29,24),(23,26),(11,26)],mid)
  line([(10,20),(19,21)],light);eye(25,19)
  poly([(22,16),(21,8),(26,13)],light);rect((28,24,30,25),BONE)
  for x in [8,14,18]:poly([(x,20),(x-1,14+(f+x)%3),(x+2,16),(x+3,12),(x+4,21)],accent)
 elif kind in ('bat','rime_moth','reef_ray'):
  tip=[6,10,15,19,14,8][f%6]
  poly([(14,19),(8,tip),(1,tip-1),(3,27),(9,23),(14,29)],O);poly([(18,19),(24,tip),(30,tip-1),(28,27),(22,23),(18,29)],O)
  for mirror in [False,True]:
   pts=[(13,20),(7,tip+2),(3,tip+2),(5,24),(9,21),(14,26)]
   poly([(31-x if mirror else x,yy) for x,yy in pts],mid);line([(31-x if mirror else x,yy) for x,yy in [(4,tip+3),(11,20)]],light)
  poly([(14,15),(18,15),(21,26),(16,32),(12,25)],dark);eye(14,20);eye(18,20)
  if kind=='bat':poly([(12,18),(12,10),(16,16),(20,10),(20,18)],mid)
  if kind=='rime_moth':
   for x in [6,23]:poly([(x,15),(x+2,21),(x-1,24),(x-3,19)],accent)
   line([(14,16),(11,11)],light);line([(18,16),(21,11)],light)
  if kind=='reef_ray':poly([(14,27),(16,37),(19,30),(18,25)],light);line([(9,18),(23,18)],accent)
 elif kind in ('glass_scarab','glass_matriarch'):
  for n in range(3):
   yy=19+n*5;off=step if n%2 else -step
   line([(10,yy),(5,yy-3+off),(2,yy+off)],O,3);line([(22,yy),(27,yy-3-off),(30,yy-off)],O,3)
   line([(10,yy),(5,yy-3+off),(2,yy+off)],light);line([(22,yy),(27,yy-3-off),(30,yy-off)],light)
  poly([(11,13),(20,13),(25,23),(23,31),(16,35),(8,30),(6,22)],O);poly([(12,15),(19,15),(23,23),(20,31),(15,32),(9,28),(8,22)],mid);poly([(12,16),(15,17),(14,30),(10,27),(10,20)],light);line([(16,17),(16,32)],dark)
  poly([(11,12),(12,7),(19,7),(21,12),(18,17),(13,16)],dark);eye(12,10);eye(18,10)
  if kind=='glass_matriarch':
   line([(20,29),(28,30),(30,19),(28,7),(23,5)],O,4);line([(21,29),(28,29),(29,18),(27,8),(23,6)],mid,2);poly([(22,3),(27,4),(23,12)],accent)
 elif kind in ('leech','blood_leech','tide_stalker','tide_leviathan'):
  for n in range(6):
   xx=16+round(math.sin(a+n*.7)*4);yy=32-n*3
   if kind.startswith('tide'):
    line([(xx,yy),(xx+(-1 if n%2 else 1)*(7+n%3),yy+5),(xx+(-1 if n%2 else 1)*12,yy+3)],mid,2)
   d.ellipse((xx-4,yy-3+y,xx+4,yy+4+y),fill=O);d.ellipse((xx-3,yy-2+y,xx+3,yy+2+y),fill=mid);line([(xx-2,yy-2),(xx+1,yy-2)],light)
  poly([(10,14),(13,7),(20,6),(24,14),(21,22),(12,22)],dark);eye(13,13);eye(19,13);rect((14,17,19,19),O);rect((16,17,17,18),accent)
  if kind=='tide_leviathan':
   poly([(11,13),(3,5),(10,8),(11,0),(16,6),(22,0),(21,8),(29,5),(23,16)],light);mask(13,12)
 elif kind in ('thorn','spore_archer','ash_bloom','mire_pod','mire_heart','splitter','briarling'):
  for n in range(5):
   x=3+n*6;line([(16,28),(x,34+((n+f)%3))],dark,3);line([(16,28),(x,33+((n+f)%3))],light)
  line([(16,32),(16+step,18)],mid,4)
  if kind in ('splitter','mire_pod','mire_heart'):
   poly([(2,23),(5,12),(11,8),(23,9),(29,15),(30,23),(22,26),(9,26)],O);poly([(4,21),(7,13),(13,10),(22,11),(27,16),(28,22)],mid);line([(7,14),(12,12),(21,13)],light);rect((13,21,21,24),dark)
   for x,yy in [(10,16),(19,13),(23,19)]:rect((x,yy,x+2,yy+1),accent)
   if kind=='mire_heart':
    poly([(10,9),(7,1),(14,6),(16,0),(20,6),(27,2),(24,12)],light);poly([(13,15),(18,11),(22,17),(17,22)],accent)
  else:
   for n in range(6):
    angle=n*math.tau/6;xx=16+round(math.cos(angle)*11);yy=17+round(math.sin(angle)*9)
    poly([(16,20),(xx-3,yy),(xx,yy-5),(xx+3,yy),(18,22)],mid);line([(16,19),(xx,yy-1)],light)
   rect((12,14,20,21),dark);eye(13,16);eye(18,16)
   if kind=='briarling':poly([(10,11),(6,2),(13,8),(16,1),(20,8),(25,3),(22,13)],light)
   if kind=='spore_archer':line([(23,17),(29,20),(29,29),(23,32)],accent);line([(24,16),(24,32)],light)
   if kind=='ash_bloom':
    for x in [9,17,24]:poly([(x,13),(x-2,3+(f+x)%4),(x+1,7),(x+3,1+(f+x)%3),(x+4,13)],'#bd6b57')
 elif kind=='spitter':
  for x in [6,24]:poly([(x,25),(x-3,33),(x+3,36),(x+5,32)],mid)
  d.ellipse((5,18+y,27,33+y),fill=dark);d.ellipse((7,19+y,25,29+y),fill=mid)
  for x in [10,22]:
   d.ellipse((x-4,12+y,x+3,22+y),fill=light);eye(x-1,16,O)
  poly([(11,24),(23,22),(25,26),(20,30),(11,29)],O);line([(15,25),(22,25)],accent,2)
 elif kind in ('charger','cinder_hound'):
  for x in [6,12,21,26]:line([(x,28),(x+step*(1 if x%2 else -1),36)],O,3)
  poly([(3,22),(6,17),(19,17),(22,13),(29,17),(31,25),(26,29),(10,31),(4,28)],O);poly([(5,23),(8,19),(20,19),(23,15),(28,19),(29,25),(24,27),(10,28)],mid);line([(8,20),(18,20)],light);eye(25,20);poly([(27,24),(31,23),(28,27)],BONE)
  if kind=='cinder_hound':
   for x in [7,12,17]:poly([(x,19),(x-1,12+(f+x)%3),(x+2,15),(x+4,10),(x+4,19)],accent)
 else:
  # Distinct humanoid families with equipment, head geometry and pose differences.
  for x,off in [(11,step),(20,-step)]:rect((x,29+off,x+3,37+off),O);rect((x,32+off,x+2,35+off),mid)
  poly([(10,16),(22,16),(27+step,33),(19,30),(16,35),(12,31),(5+step,33)],O);poly([(11,18),(21,18),(24+step,31),(18,28),(16,32),(12,29),(8+step,31)],dark);poly([(11,19),(14,21),(12,28),(9,30)],mid);line([(20,20),(22,28)],light)
  rect((12,20,21,26),mid);rect((11,27,22,28),light);eye(16,23)
  poly([(8,16),(10,8),(16,4),(23,8),(25,17),(19,20),(11,19)],O);poly([(10,15),(12,9),(17,6),(14,12),(13,18)],mid)
  mask(14,10) if kind not in ('spark_wraith','wisp','shade','brute','stalker') else None
  if kind in ('spark_wraith','wisp','shade'):
   poly([(14,11),(20,9),(22,16),(17,23),(12,18)],light);eye(14,15,O);eye(19,15,O)
   for n in range(4):
    xx=16+round(math.cos(a+n*math.pi/2)*13);yy=20+round(math.sin(a+n*math.pi/2)*10);line([(xx-1,yy),(xx+1,yy)],accent);line([(xx,yy-1),(xx,yy+1)],accent)
  if kind in ('brute','sentinel','ossuary_guard','ossuary_king'):
   rect((4,18,10,24),light);rect((23,18,29,24),mid);poly([(3,23),(10,22),(11,34),(5,36),(2,32)],O);poly([(4,25),(8,24),(9,32),(5,34)],mid);line([(6,26),(6,32)],accent)
   poly([(13,7),(14,3),(21,4),(23,11),(18,10)],light)
  if kind in ('warden','siren','regent','ossuary_king','storm_archon'):
   if kind=='warden':
    for xx,sgn in [(10,-1),(23,1)]:line([(xx,13),(xx+sgn*3,7),(xx+sgn*2,1)],light,2);line([(xx+sgn*2,8),(xx+sgn*6,4)],light,2)
   elif kind=='siren':poly([(8,14),(5,4),(12,10),(16,0),(20,9),(27,3),(24,16)],light)
   elif kind=='regent':
    for xx in [9,15,21]:poly([(xx,10),(xx-2,2+(f+xx)%3),(xx+2,5),(xx+4,0),(xx+4,12)],accent)
   elif kind=='storm_archon':
    poly([(10,18),(6,11),(11,4),(16,1),(23,4),(27,11),(22,18)],light);poly([(12,15),(10,10),(16,5),(22,10),(20,15)],dark);eye(15,9);line([(16,20),(16,30)],accent)
   else:poly([(8,9),(8,2),(13,6),(17,0),(21,6),(26,2),(24,11)],light)
  if kind in ('dune_oracle','necromancer','grave_scribe','coil_acolyte','bellkeeper'):
   if kind=='dune_oracle':d.ellipse((6,2+y,26,8+y),outline=accent,width=2)
   if kind=='bellkeeper':poly([(13,19),(20,19),(24,29),(10,29)],light);rect((9,29,25,31),mid);eye(16,32)
   elif kind=='grave_scribe':poly([(2,21),(9,19),(16,22),(23,19),(29,21),(27,29),(16,31),(4,28)],BONE);line([(16,23),(16,29)],mid)
   elif kind=='coil_acolyte':
    for yy in [7,12,17]:line([(23,yy),(29,yy),(29,yy+2),(23,yy+2)],light)
   else:line([(26,32),(26,12)],light);poly([(26,7),(30,12),(26,17),(22,12)],accent)
  if kind in ('reaper','ice_hunter','ossuary_guard','stalker'):
   line([(27,35),(27,9)],light);poly([(26,11),(25,5),(31,10)],BONE)
   if kind=='reaper':poly([(19,9),(27,4),(31,7),(31,10),(27,7),(22,13)],BONE)
 from art_volume_v27 import enemy_finish
 return enemy_finish(im.resize((64,80),Image.Resampling.NEAREST),kind,f,pose)
