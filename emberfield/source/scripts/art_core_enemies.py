"""0.19: six core enemy silhouettes, articulated walk and specialist actions.
Authored at32x40, nearest scaling only. No randomness or imported artwork.
"""
from PIL import Image, ImageDraw
KINDS = ['husk','stalker','brute','spitter','charger','necromancer']
O='#101925'
# shadow, body, material light, restrained focal light
PAL={
 'husk':('#283c42','#52696a','#869789','#c5c5a4'),
 'stalker':('#342e45','#65536f','#a38595','#d2b1ac'),
 'brute':('#302f39','#615a61','#9d8980','#cabb9e'),
 'spitter':('#253d3e','#536f67','#8aa58a','#c7c8a0'),
 'charger':('#39303e','#6d5361','#ac8087','#d6b7a1'),
 'necromancer':('#2c3045','#535c79','#9199ad','#cac6b2'),
}
def enemy(kind,f,state='walk'):
 assert kind in KINDS
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im)
 dark,mid,hi,ac=PAL[kind]
 wind=state=='windup';release=state=='release'
 step=[-2,-1,1,2,1,-1][f%6]
 bob=[0,0,-1,-1,0,1][f%6]
 if wind:step=0;bob=1+f%2
 if release:step=2;bob=-1
 def p(pts,c):d.polygon([(x,y+bob) for x,y in pts],fill=c)
 def l(pts,c,w=1):d.line([(x,y+bob) for x,y in pts],fill=c,width=w)
 def r(box,c):x,y,xx,yy=box;d.rectangle((x,y+bob,xx,yy+bob),fill=c)
 def limb(points,c=mid,w=2):l(points,O,w+2);l(points,c,w)
 def foot(x,y):r((x-1,y,x+3,y+1),O);r((x,y,x+2,y),hi)
 if kind=='husk':
  # Bent scavenger: separate knees, empty ribs, swinging lantern hand.
  for x,sg in [(12,1),(20,-1)]:
   off=step*sg;limb([(x,26),(x+off,31),(x+off-1,36)],dark,2);foot(x+off-1,36)
  p([(10,14),(20,13),(25,24),(22,30),(18,28),(15,32),(8,28),(7,22)],O)
  p([(11,16),(18,15),(21,23),(20,28),(16,26),(13,29),(9,26)],mid)
  p([(17,17),(20,21),(20,27),(17,24)],dark)
  for y in [20,23,26]:l([(11,y),(15,y+1)],hi)
  l([(16,18),(16,28)],dark)
  limb([(10,18),(6,23),(5-step//2,29)],mid)
  limb([(21,18),(25,23),(25+step//2,29)],dark)
  x=24+step//2;r((x-2,28,x+2,33),O);r((x-1,29,x+1,32),'#987f68');r((x,29,x,30),ac)
  p([(10,7),(14,4),(20,7),(21,13),(17,17),(11,14)],O)
  p([(12,7),(15,6),(19,8),(18,13),(15,15),(12,12)],hi)
  r((12,9,14,10),O);r((17,9,18,10),O);l([(14,13),(16,13)],dark)
  l([(10,15),(7,17),(9,21)],ac)
 elif kind=='stalker':
  # Tall narrow mask, split scarf and counter-swinging talons.
  for x,sg in [(13,1),(20,-1)]:
   off=step*sg;limb([(x,27),(x+off,32),(x+off,36)],mid);foot(x+off,36)
  p([(11,14),(21,14),(25,24),(22,32),(17,29),(12,33),(8,25)],O)
  p([(12,16),(19,16),(22,24),(19,28),(16,26),(12,29),(10,24)],dark)
  l([(12,17),(13,24),(11,28)],mid,2);l([(20,18),(21,24)],hi)
  for x,sg in [(10,-1),(22,1)]:
   tip=x+sg*3;limb([(x,18),(tip,24),(tip+step*sg//2,28)],mid)
   for n in range(3):l([(tip+n-1,28),(tip+n-2,31+n%2)],hi)
  p([(11,13),(10,7),(16,2),(22,6),(23,14),(18,18)],O)
  p([(13,7),(16,5),(20,7),(19,13),(16,16),(14,12)],hi)
  l([(14,9),(16,10),(19,8)],O);l([(17,11),(17,13)],dark)
  tail=[0,1,2,1,-1,-2][f%6]
  p([(11,15),(8,17),(3,18+tail),(6,20+tail),(13,18)],mid)
  l([(6,18+tail),(10,17)],hi)
 elif kind=='brute':
  # Asymmetric stone porter, not an enlarged robed humanoid.
  for x,sg in [(10,1),(23,-1)]:
   off=step*sg//2;limb([(x,26),(x+off,31),(x+off,36)],mid,4);foot(x+off,36)
  p([(7,12),(14,10),(25,13),(29,24),(26,31),(8,31),(3,25)],O)
  p([(8,14),(14,13),(23,15),(26,24),(23,28),(9,28),(6,24)],mid)
  p([(18,15),(24,18),(26,24),(22,27),(18,25)],dark)
  for x,y in [(8,16),(12,22),(19,18)]:r((x,y,x+3,y+2),hi)
  l([(15,14),(14,19),(17,22),(15,27)],dark)
  limb([(5,18),(3,25),(5+step//2,31)],dark,4)
  limb([(25,19),(28,25),(27-step//2,32)],hi,3)
  r((2,29,8,33),O);r((3,30,6,31),mid)
  p([(10,12),(10,6),(14,3),(21,5),(23,11),(19,16)],O)
  p([(12,7),(15,5),(20,7),(20,12),(17,14),(13,11)],hi)
  r((12,9,15,10),O);r((18,9,20,10),O);r((15,13,18,13),dark)
  l([(6,17),(12,15),(21,24),(27,23)],ac)
 elif kind=='spitter':
  # Toad-like alchemist: throat expands during windup, neck extends on release.
  spread=2+f%2 if wind else 0
  for x,sg in [(8,-1),(24,1)]:
   off=step*sg//2;limb([(x,27),(x+sg*3,31),(x+off,35)],mid,3);foot(x+off,35)
  p([(4,22),(7,15),(23,14),(28,22),(27,30),(20,33),(9,31)],O)
  p([(6,22),(9,17),(21,16),(25,22),(24,28),(18,30),(10,28)],mid)
  p([(9,24),(13,22),(21,23),(21,28),(15,29),(10,27)],hi)
  for x,y in [(7,21),(10,17),(22,19),(24,26)]:r((x,y,x+1,y+1),dark)
  cy=19+f%2 if release else 22
  d.ellipse((10-spread,cy-3+bob,23+spread,cy+5+bob),fill=O)
  d.ellipse((12-spread,cy-2+bob,22+spread,cy+3+bob),fill=hi if wind else dark)
  mouth=26-f%2 if release else 22
  p([(16,18),(24,17),(mouth+3,20),(mouth+2,24),(17,25)],O)
  p([(17,19),(23,18),(mouth+1,20),(mouth,22),(17,23)],dark)
  l([(19,19),(24,19)],ac)
  for x,y in [(9,13),(20,12)]:
   d.ellipse((x-3,y+bob,x+4,y+8+bob),fill=O);r((x-1,y+2,x+2,y+5),hi);r((x+1,y+3,x+2,y+4),O)
  if wind:l([(11,26),(17,28),(23,26)],ac)
  if release:
   for x,y in [(29,18),(30,23)]:r((x,y,x,y),ac)
 elif kind=='charger':
  # Horned quadruped: fore/hind legs have different joints and gait.
  lean=2 if release else -1 if wind else 0
  for x,sg in [(7,1),(12,-1),(21,-1),(26,1)]:
   off=(0 if wind else step*sg);limb([(x,25),(x+off,30),(x+off+lean,35)],dark if x in [7,21] else mid,2);foot(x+off+lean,35)
  p([(3,20),(7,14),(18,14),(23,10),(29,13),(31,22),(27,27),(11,28),(4,25)],O)
  p([(5,20),(9,16),(18,16),(22,13),(27,15),(29,21),(25,24),(11,25)],mid)
  p([(6,21),(13,23),(23,21),(25,24),(12,26),(6,24)],dark)
  l([(9,17),(17,17),(21,15)],hi,2)
  # Layered shoulder plates and a chipped horn, all within original cell.
  p([(19,16),(19,10),(24,8),(27,15),(25,21)],dark)
  l([(20,11),(23,10),(25,15),(23,18)],hi)
  horn=3 if wind else 0 if release else 2
  p([(25,14),(25,5+horn),(28,8+horn),(28,15)],ac)
  r((27,17,28,18),ac);l([(28,23),(30,23)],hi)
  limb([(5,20),(2,15),(2,10+(f%3))],mid,1)
  if wind:l([(7,28),(11,29)],hi)
 elif kind=='necromancer':
  # Suspended bone archivist: detached wrists and opening book, no attack glow wash.
  sway=[0,1,2,1,-1,-2][f%6]
  p([(11,14),(21,14),(24,25),(26+sway,34),(21,33),(18,37),(14,34),(8+sway,36),(9,26)],O)
  p([(12,16),(19,16),(21,25),(23+sway,32),(18,30),(16,34),(11+sway,32)],dark)
  l([(13,18),(13,25),(11+sway,31)],mid,2);l([(19,20),(19,28),(21+sway,31)],hi)
  l([(16,18),(16,29)],mid)
  lift=(3+f*2) if wind else (6-f*2) if release else 0
  limb([(10,18),(7,22-lift),(6,24-lift)],hi,1)
  limb([(22,18),(26,21-lift),(27,23-lift)],hi,1)
  by=25-lift
  p([(7,by),(13,by-2),(17,by),(22,by-2),(28,by),(27,by+6),(20,by+5),(17,by+7),(12,by+5),(7,by+6)],O)
  p([(9,by+1),(13,by),(16,by+2),(16,by+5),(12,by+3),(9,by+4)],hi)
  p([(18,by+2),(22,by),(26,by+1),(25,by+4),(21,by+3),(18,by+5)],mid)
  l([(10,by+2),(13,by+1)],dark);l([(21,by+2),(24,by+2)],ac)
  p([(10,13),(10,7),(16,2),(23,6),(24,14),(20,18),(12,17)],O)
  p([(12,8),(16,5),(21,8),(20,14),(16,17),(13,13)],mid)
  p([(14,8),(20,9),(20,13),(17,15),(14,13)],hi)
  r((14,10,15,11),O);r((18,10,19,11),O);l([(16,13),(17,13)],dark)
  if release:l([(3,8+f),(4,10+f),(3,12+f)],ac);l([(29,6+f),(28,8+f),(29,10+f)],ac)
 from art_volume_v27 import enemy_finish
 return enemy_finish(im.resize((64,80),Image.Resampling.NEAREST),kind,f,state)
