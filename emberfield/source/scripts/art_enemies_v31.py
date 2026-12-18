"""Original enemy silhouettes drawn directly into final logical pixel cells.
No raster anatomy stretch: all polygons/lines land on integer destination pixels.
19 constructed designs; the others intentionally retain their existing anatomy.
"""
from PIL import Image,ImageDraw
from art_materials_v30 import export
REDRAW=['husk','stalker','brute','warden','wisp','necromancer','sentinel','reaper','shade','bellkeeper','siren','regent','ice_hunter','ossuary_guard','grave_scribe','spark_wraith','ossuary_king','tide_leviathan','storm_archon']
PALETTES={
 'husk':['#101e26','#243a3d','#3d5753','#6c8070','#a4ac8b','#d0c7a5'],
 'stalker':['#201d2d','#342d40','#534354','#7b6374','#a0848b','#bca9a0'],
 'brute':['#1d222c','#343640','#53515a','#7b7477','#aca293','#cabb9d'],
 'warden':['#122329','#293b34','#46573d','#6a7f55','#9ba278','#c9c3a2'],
 'wisp':['#152a39','#2d4758','#4c6e7b','#83a4a1','#b1c7b2','#d5d8bc'],
 'necromancer':['#1d2231','#30364b','#4b5064','#74778a','#a4a5aa','#c8c4b1'],
 'sentinel':['#192a34','#304654','#506c76','#83989a','#adbaad','#d3ceb0'],
 'reaper':['#231f30','#3c3048','#5c4763','#80687f','#aa94a2','#c7b8ad'],
 'shade':['#292135','#47334c','#69495f','#92687e','#b08a96','#d1b3af'],
 'bellkeeper':['#242532','#3e3c4a','#625a65','#8e7c80','#b5a697','#d1c4a6'],
 'siren':['#152b3b','#2b4859','#496e7d','#7d9ea5','#adc0b4','#cdd3b8'],
 'regent':['#29222c','#49363c','#705047','#9b7460','#baa08a','#d5c6a3'],
 'ice_hunter':['#1a2c40','#30485f','#4c6b7d','#809da8','#aec5c2','#d1d9c1'],
 'ossuary_guard':['#232735','#3b4050','#615e69','#8b8488','#b6ae9a','#d1c6a5'],
 'grave_scribe':['#272735','#44414f','#6b606a','#95828a','#b6a89e','#d0c6ab'],
 'spark_wraith':['#232b40','#3b4361','#60688b','#8f96b3','#b6bdc9','#d4d9ca'],
 'ossuary_king':['#222837','#3d4252','#64616b','#91848b','#b7aa9d','#d3c7a5'],
 'tide_leviathan':['#102c39','#214853','#3c6b70','#6d9b96','#a7beb0','#cbd3b4'],
 'storm_archon':['#252b42','#3f4663','#626b8d','#909bb7','#b5c0cd','#d4d8c5'],
}

def draw(kind,f,state,size):
 assert kind in REDRAW and state in ['walk','windup','release']
 W,H=size[0]//2,size[1]//2
 im=Image.new('RGBA',(W,H));d=ImageDraw.Draw(im)
 O,D,S,M,L,HIGH=PALETTES[kind]
 # A coordinate plan, not a resampled32x40image. Large enemies have proportionate
 # geometry but line widths and individual detailing stay on their own grid.
 sx=(W-2)/32;sy=(H-2)/40
 bob=[0,-1,0,0,-1,1][f%6] if state=='walk' else [1,0][f%2] if state=='windup' else [-1,0][f%2]
 step=[-2,-1,1,2,1,-1][f%6] if state=='walk' else 0
 lean=0 if state=='walk' else -1 if state=='windup' else 1
 def p(x,y,body=True):return (1+round((x+(lean if body else 0))*sx),1+round((y+(bob if body else 0))*sy))
 def poly(pts,c,body=True):d.polygon([p(x,y,body) for x,y in pts],fill=c)
 def ln(pts,c,w=1,body=True):d.line([p(x,y,body) for x,y in pts],fill=c,width=w)
 def px(x,y,c):d.point(p(x,y),fill=c)
 def rect(x,y,xx,yy,c):poly([(x,y),(xx,y),(xx,yy),(x,yy)],c)
 def legs(x1=12,x2=21,top=28):
  for x,s,near in [(x2,-step,False),(x1,step,True)]:
   poly([(x-2,top),(x+2,top),(x+s//2+2,33),(x+s+2,37),(x+s+3,39),(x+s-3,39),(x+s-3,36),(x+s//2-2,33)],O,False)
   ln([(x,top+1),(x+s//2,33),(x+s,37)],S if near else D,2,False)
   ln([(x+s-2,37),(x+s+1,37)],L if near else M,1,False)
 def skull(x,y,w=7):
  # Cheek, zygomatic notch and jaw: no oversized flat white faceplate.
  poly([(x+1,y),(x+w-2,y-1),(x+w,y+2),(x+w-1,y+5),(x+w-2,y+5),(x+w-2,y+7),(x+2,y+7),(x+2,y+5),(x,y+4)],M)
  poly([(x+1,y),(x+w-3,y),(x+w-2,y+2),(x+2,y+3),(x+1,y+2)],HIGH)
  rect(x+1,y+3,x+2,y+4,O);rect(x+w-3,y+3,x+w-2,y+4,O);px(x+3,y+5,D);ln([(x+3,y+7),(x+5,y+7)],L)
 def hood(x=10,y=7):
  poly([(x-3,y+9),(x-1,y+2),(x+4,y-1),(x+8,y),(x+12,y+6),(x+11,y+12),(x+7,y+14),(x,y+12)],O)
  poly([(x-2,y+8),(x,y+3),(x+4,y),(x+7,y+1),(x+4,y+3),(x+1,y+8),(x+1,y+12),(x-1,y+10)],S)
  ln([(x,y+4),(x+3,y+1),(x+5,y+1)],M)
  poly([(x+2,y+5),(x+7,y+3),(x+9,y+6),(x+8,y+10),(x+5,y+12),(x+2,y+10)],D)
 def robe(split=True):
  poly([(10,16),(21,15),(25,20),(23,27),(27,35),(23,36),(20,34),(17,37),(13,34),(8,36),(5,34),(9,25),(7,21)],O)
  poly([(10,18),(16,17),(15,24),(12,31),(9,34),(7,33),(10,25),(9,21)],S)
  poly([(18,17),(21,18),(22,24),(21,28),(24,34),(20,32),(17,34),(16,29)],D)
  ln([(10,20),(12,22),(11,26),(9,31)],M);ln([(19,21),(19,26),(21,30)],S)
  ln([(10,32),(12,30)],L);ln([(20,32),(22,34)],M)
  if split:ln([(15,26),(14,31),(16,34)],O)
 def hand(x,y):
  poly([(x,y),(x+2,y-1),(x+3,y+1),(x+2,y+3),(x,y+2)],M);ln([(x,y),(x+1,y)],L)
 def belt():
  ln([(10,26),(16,28),(22,26)],D,3);ln([(11,26),(16,27),(21,26)],M);rect(15,26,17,28,L);px(16,27,O)
 def staff(x=28,top=8):
  ln([(x,top),(x-1,38)],O,3);ln([(x,top+1),(x-1,37)],M);ln([(x,top+5),(x,top+7)],L)
 if kind=='husk':
  legs(12,21)
  poly([(9,15),(17,14),(23,18),(25,27),(22,31),(16,29),(11,32),(7,27),(6,20)],O)
  poly([(9,17),(15,16),(17,23),(15,29),(10,29),(8,24)],S)
  poly([(17,17),(21,19),(22,27),(18,28),(17,23)],D)
  ln([(10,17),(12,21),(11,26)],M);ln([(17,20),(20,21),(20,24)],M)
  # Ribbed cavity is enclosed by torn cloth, not a circular chest ornament.
  poly([(12,19),(17,18),(20,23),(17,27),(13,26),(11,23)],D)
  for y in [20,22,24]:ln([(13,y),(16,y+1),(18,y)],L if y==20 else M)
  hood(9,5);skull(12,10,6);ln([(20,20),(24,24),(25,29)],D,3);hand(24,29)
  ln([(8,19),(5,24),(6+step//2,29)],S,2);hand(5+step//2,28)
 elif kind=='stalker':
  legs(12,21,27);robe();hood(10,3)
  poly([(14,10),(19,8),(21,12),(18,17),(15,15)],M);ln([(15,10),(17,10)],L);px(19,12,O)
  ln([(10,19),(7,23),(4,28),(6,31)],S,2);ln([(21,18),(25,21),(27,27),(25,30)],M,2)
  for x,y in [(5,30),(25,29)]:ln([(x,y),(x-1,y+3)],L);ln([(x+1,y),(x+2,y+2)],M)
  ln([(15,19),(13,23),(14,28)],L);ln([(19,20),(18,26)],O)
 elif kind=='brute':
  legs(10,23,28)
  poly([(6,14),(12,13),(22,14),(26,19),(26,29),(21,33),(10,32),(5,27),(4,20)],O)
  poly([(9,16),(16,15),(20,18),(19,27),(14,30),(8,27),(6,21)],S)
  poly([(20,18),(23,19),(24,27),(21,30),(18,29)],D)
  ln([(8,18),(14,17),(17,19)],L);ln([(9,23),(14,25),(18,23)],M);ln([(10,27),(15,29),(18,27)],M)
  # Asymmetric battered shoulder and bracer; rivets grouped at joins.
  poly([(4,16),(8,14),(12,16),(11,20),(5,22),(3,20)],D);ln([(5,16),(8,15),(10,16)],L)
  poly([(23,19),(28,20),(29,28),(25,31),(22,28)],D);ln([(25,21),(26,27)],M);px(26,22,L)
  poly([(11,6),(18,5),(22,8),(22,14),(18,17),(12,15),(10,11)],O)
  poly([(12,7),(18,6),(20,9),(12,10)],M);poly([(12,11),(20,10),(19,14),(16,15),(12,13)],D)
  ln([(12,10),(20,10)],L);px(17,12,O);ln([(7,31),(12,32),(19,31)],M)
 elif kind=='warden':
  # Asymmetric branching trunk with hanging bark strips and an embedded skull.
  for x,s in [(10,step),(22,-step)]:
   ln([(x,27),(x-2,33),(x+s,38)],O,4,False);ln([(x,28),(x-1,33),(x+s,37)],S,2,False);ln([(x+s,37),(x+s-3,39)],M,1,False)
  poly([(10,13),(20,12),(25,20),(24,29),(20,35),(16,33),(12,36),(8,31),(6,24)],O)
  poly([(10,16),(14,14),(16,20),(13,28),(13,33),(9,30),(8,24)],S)
  poly([(17,15),(20,15),(23,23),(21,30),(18,33),(16,27)],D)
  for x,y in [(10,21),(13,25),(19,22),(21,28)]:ln([(x,y),(x+1,y+3),(x,y+6)],M);ln([(x-1,y+2),(x-1,y+4)],L)
  ln([(8,19),(4,23),(4,29),(2,32)],O,4);ln([(8,20),(5,23),(5,28),(3,31)],M,2)
  ln([(23,19),(27,24),(26,29)],S,3);ln([(25,22),(29,20),(30,16)],M)
  skull(11,8,9)
  for pts in [[(12,10),(8,8),(7,4),(4,3),(3,0)],[(8,7),(4,7),(1,4)],[(20,9),(24,5),(24,1)],[(23,6),(28,6),(30,2)]]:
   ln(pts,S,2);ln(pts[:2],L)
  ln([(15,17),(17,20),(16,23)],O);px(13,13,O)
 elif kind in ['necromancer','reaper','ice_hunter','grave_scribe','bellkeeper']:
  if kind!='reaper':legs(12,20)
  robe();hood(9,4 if kind!='bellkeeper' else 3)
  skull(12,10,7)
  if kind=='necromancer':
   ln([(11,18),(16,22),(21,17)],M);rect(15,20,17,22,L)
   # Closed dark cover and cream page block in foreshortening.
   yy=26-(3 if state=='release' else 0)
   poly([(9,yy-3),(15,yy-2),(20,yy-4),(22,yy+2),(16,yy+5),(9,yy+3)],O)
   poly([(10,yy-2),(15,yy-1),(15,yy+3),(10,yy+1)],M);poly([(16,yy-1),(20,yy-3),(21,yy+1),(16,yy+3)],L)
   ln([(17,yy),(19,yy-1)],D);hand(8,yy+1)
   ln([(22,20),(25,18),(26,14 if state=='release' else 22)],S,2);hand(25,13 if state=='release' else 22)
  elif kind=='reaper':
   # Floating ragged lower body; a solid connected iron sickle.
   poly([(12,29),(20,27),(24,33),(21,32),(20,37),(17,35),(14,39),(14,35),(10,36)],D)
   ln([(13,31),(15,34),(14,37)],M)
   staff(26,5);poly([(26,5),(20,3),(14,4),(9,8),(7,13),(12,9),(17,7),(23,8),(26,10)],O)
   poly([(25,6),(20,4),(14,5),(10,8),(8,11),(14,7),(20,6)],L);ln([(15,5),(20,5),(23,6)],HIGH)
   ln([(20,20),(25,23)],S,2);hand(24,22)
  elif kind=='ice_hunter':
   ln([(10,19),(13,20),(12,23),(10,24),(8,22)],L,2);ln([(19,18),(22,21)],M,2)
   staff(27,8);poly([(27,2),(30,10),(27,8),(24,11)],L);ln([(27,4),(27,8)],HIGH)
   ln([(22,21),(26,25)],S,2);hand(25,24)
   for x,y in [(10,17),(12,18),(20,17),(23,20)]:px(x,y,HIGH)
  elif kind=='grave_scribe':
   # Wide open scroll crosses sleeves, distinct from necromancer's bound book.
   yy=25-(2 if state=='release' else 0)
   poly([(5,yy-4),(10,yy-5),(14,yy-2),(22,yy-4),(25,yy-2),(24,yy+4),(18,yy+3),(14,yy+5),(8,yy+2),(5,yy+2)],D)
   poly([(6,yy-3),(10,yy-4),(14,yy-1),(21,yy-3),(23,yy-2),(22,yy+2),(17,yy+2),(14,yy+3),(8,yy+1)],L)
   for x in [9,17,20]:ln([(x,yy-1),(x+2,yy)],M)
   ln([(24,24),(28,17),(29,14)],M);hand(24,24);ln([(28,16),(27,13),(29,11)],HIGH)
  else:
   # Cowl, shoulder yoke, rope and a cast bell with visible mouth, not mask-body.
   ln([(8,18),(15,21),(23,17)],M,2);ln([(9,19),(12,24),(11,28)],L)
   by=28-(3 if state=='release' else 0)
   ln([(23,20),(25,by-5)],S,2);hand(24,by-6)
   poly([(22,by-5),(26,by-5),(27,by),(30,by+3),(28,by+5),(20,by+5),(19,by+3),(21,by)],O)
   poly([(23,by-4),(25,by-4),(26,by+1),(28,by+3),(21,by+3),(22,by)],M)
   ln([(22,by+1),(24,by-2)],L);ln([(21,by+4),(28,by+4)],D);px(25,by+5,HIGH)
 elif kind in ['sentinel','ossuary_guard']:
  legs(12,21)
  poly([(9,15),(20,14),(24,19),(22,28),(18,31),(11,29),(8,23)],O)
  poly([(11,16),(17,16),(20,19),(18,24),(12,25),(10,21)],M)
  poly([(12,26),(20,25),(21,29),(17,32),(11,30)],S)
  ln([(11,17),(16,17),(18,19)],L);ln([(12,23),(16,24),(19,22)],D);ln([(12,27),(17,28),(19,27)],L)
  poly([(8,17),(10,16),(12,20),(9,22),(6,21)],S);ln([(7,18),(9,17)],HIGH)
  hood(9,4)
  if kind=='ossuary_guard':skull(12,9,7)
  else:
   poly([(12,8),(18,7),(21,11),(20,16),(13,17),(11,12)],S)
   ln([(12,9),(17,8),(19,10)],L);ln([(12,12),(19,11)],O);ln([(16,13),(16,15)],D)
  # Shield has upper plane, rim, crack and lower bevel, not a rounded rectangle.
  poly([(3,20),(8,18),(13,21),(12,30),(8,34),(3,30)],O)
  poly([(4,21),(8,20),(11,22),(10,29),(8,32),(4,29)],S)
  ln([(4,22),(7,21),(9,22)],L);ln([(8,23),(8,29)],M);ln([(5,29),(7,31)],M)
  staff(27,5);poly([(27,1),(30,8),(27,6),(24,9)],HIGH if kind=='ossuary_guard' else L);hand(25,23)
 elif kind in ['wisp','shade','spark_wraith']:
  # Torn floating cloth channels wind into the silhouette, not round glow discs.
  flow=[-1,0,1,2,1,0][f%6]
  poly([(13,15),(21,14),(24,20),(22,26),(25+flow,30),(21,31),(20,36),(17,33),(12+flow,38),(13,32),(8,33),(11,27),(8,23),(10,18)],O)
  poly([(13,18),(16,18),(15,25),(13,29),(14,33),(11,33),(12,27),(10,23)],S)
  poly([(18,17),(21,17),(22,22),(20,26),(22+flow,30),(18,29),(18,33),(16,30)],M)
  ln([(13,20),(14,23),(13,26)],L);ln([(18,25),(18,28)],L)
  hood(10,3)
  poly([(14,8),(19,7),(21,10),(19,15),(16,17),(13,13)],S)
  poly([(14,9),(17,8),(18,11),(16,14),(14,12)],L);px(19,11,O)
  if kind=='spark_wraith':
   for pts in [[(7,8),(4,11),(6,14),(3,17)],[(25,4),(27,7),(25,10),(28,13)]]:ln(pts,M);ln(pts[:2],HIGH)
   ln([(15,17),(17,20),(15,24)],HIGH)
  elif kind=='shade':
   ln([(9,20),(6,23),(4,21)],M);ln([(22,21),(25,24),(28,22)],S)
   if state!='walk':ln([(5,22),(8,18),(11,22)],L);ln([(23,21),(26,18),(29,21)],L)
  else:
   for x,y in [(7,16),(25,18),(20,3)]:ln([(x,y),(x+1,y-1)],M);px(x,y+1,L)
 elif kind=='regent':
  legs(11,23,29)
  # Horned executioner, not a flat cartoon mask on a rectangular breastplate.
  poly([(7,14),(13,12),(22,13),(26,18),(25,29),(21,34),(12,34),(6,29),(4,21)],O)
  poly([(8,16),(14,15),(18,18),(17,25),(13,30),(8,28),(6,21)],S)
  poly([(19,16),(23,17),(24,23),(22,30),(18,31),(18,23)],D)
  ln([(8,17),(13,16),(16,19)],L);ln([(9,23),(13,25),(16,23)],M);ln([(9,28),(13,30),(16,28)],M)
  belt();hood(9,3)
  poly([(13,9),(19,8),(22,11),(20,15),(16,17),(12,14)],D);ln([(13,10),(19,9)],M);ln([(14,12),(16,12)],O);px(19,11,O)
  for pts in [[(11,9),(7,6),(6,1)],[(20,8),(24,5),(24,0)],[(7,6),(4,5),(3,2)]]:ln(pts,M,2);ln(pts[:2],L)
  # Heavy asymmetric cleaver with tang and worn cutting edge.
  tx=27 if state!='release' else 28;ty=18 if state=='windup' else 24
  ln([(23,21),(tx,ty+4)],S,3);hand(tx-1,ty+3)
  ln([(tx,ty-3),(tx,ty+13)],D,3);ln([(tx,ty-2),(tx,ty+12)],L)
  poly([(tx-1,ty-5),(tx+3,ty-7),(tx+3,ty+2),(tx-1,ty+3)],M);ln([(tx+3,ty-6),(tx+3,ty+1)],HIGH)
 elif kind=='siren':
  # Segmented carapace, wing membranes and curled tail. Native-sized body.
  spread=-2 if state=='windup' else 2 if state=='release' else [0,-1,-2,0,1,1][f%6]
  for flip in [False,True]:
   def wing(pts,c):poly([(32-x if flip else x,y) for x,y in pts],c)
   wing([(13,17),(8,13),(2,7+spread),(4,21),(1,29),(8,27),(12,31),(14,25)],O)
   wing([(12,18),(8,17),(4,12+spread),(6,22),(4,26),(8,24),(11,28)],S)
   wing([(5,14+spread),(8,20),(11,22)],M);wing([(7,20),(6,24),(10,25)],D)
   ln([((24 if flip else 8),18),((22 if flip else 10),23)],L)
  poly([(13,17),(20,16),(23,23),(20,29),(21,33),(18,37),(13,39),(10,36),(15,36),(17,32),(13,29),(11,24)],O)
  poly([(14,19),(19,18),(21,23),(18,28),(19,33),(16,36),(12,37),(17,33),(15,29),(13,24)],M)
  for y in [22,26,30]:ln([(14,y),(17,y+1),(19,y)],L if y==22 else S)
  poly([(12,16),(10,11),(14,6),(15,2),(18,4),(19,9),(23,12),(20,17)],O)
  poly([(13,13),(15,10),(17,8),(20,12),(19,16),(15,17)],S);ln([(14,13),(18,12)],L);px(18,14,O)
 elif kind=='ossuary_king':
  # A broken ceremonial chair, bent cloth and small receded skull, not white box.
  poly([(4,6),(10,4),(24,5),(28,9),(27,34),(23,38),(7,38),(3,34)],O)
  poly([(5,8),(9,6),(9,30),(6,33)],M);poly([(24,7),(26,10),(25,32),(22,32)],S)
  ln([(5,10),(5,29)],L);ln([(25,12),(25,26)],M)
  poly([(9,7),(22,7),(23,27),(19,32),(10,30)],D)
  # Crown has one broken tine and a shadowed inner band.
  poly([(8,8),(7,2),(12,5),(15,0),(19,4),(24,1),(23,8),(20,10),(12,10)],O)
  poly([(9,7),(9,4),(12,6),(15,2),(17,5),(20,6),(23,3),(22,8),(13,9)],M)
  ln([(10,7),(14,8),(20,7)],L)
  skull(12,12,8)
  poly([(10,19),(20,18),(24,24),(23,32),(19,34),(13,32),(9,34),(7,29)],O)
  poly([(11,21),(15,20),(16,26),(13,31),(10,31),(9,27)],S)
  poly([(19,20),(21,22),(22,29),(19,32),(17,29)],D)
  ln([(11,23),(12,26),(10,29)],L);ln([(19,24),(19,29)],M)
  ln([(7,22),(7,29),(11,29)],M,2);ln([(23,22),(24,28),(20,29)],S,2)
  hand(10,27);hand(18,27)
  # Thin sceptre passes behind hands; tiny central seal, not bright torso disc.
  ln([(10,29),(21,26)],D,2);px(16,27,L)
  ln([(5,33),(4,39)],L);ln([(25,33),(27,39)],M)
  ln([(6,33),(24,33)],S,2);ln([(7,34),(22,34)],M)
 elif kind=='tide_leviathan':
  # Coiled aquatic body with side fins, split crest and overlapping scale bands.
  flow=[-2,-1,0,2,1,0][f%6]
  poly([(10,13),(21,11),(26,18),(23,25),(18,30),(22+flow,33),(19,38),(12,39),(16,36),(16,33),(10,29),(7,23)],O)
  poly([(11,15),(16,14),(15,21),(12,25),(16,30),(19+flow,33),(17,36),(13,38),(17,34),(14,31),(10,28),(9,22)],S)
  poly([(18,14),(21,14),(24,19),(21,25),(16,28),(14,25),(17,21)],M)
  for y,xx in [(18,11),(22,10),(26,12),(30,16)]:ln([(xx,y),(xx+3,y+1),(xx+6,y-1)],L);ln([(xx+1,y+2),(xx+4,y+2)],D)
  for pts in [[(9,18),(3,13),(2,21),(6,27),(10,25)],[(22,18),(30,13),(29,22),(25,28),(20,26)]]:
   poly(pts,O);ln(pts[:3],M);ln(pts[2:4],L)
  poly([(10,14),(7,8),(5,3),(12,7),(15,2),(18,6),(25,1),(23,10),(25,13),(20,18),(13,18)],O)
  poly([(11,12),(10,8),(14,10),(17,6),(19,10),(22,6),(21,13),(18,16),(13,15)],M)
  ln([(12,12),(15,11)],L);ln([(18,11),(20,11)],O);ln([(14,15),(17,16),(20,14)],D)
  if state=='release':ln([(3,25),(6,28),(9,27)],HIGH);ln([(24,28),(27,27),(29,24)],L)
 elif kind=='storm_archon':
  # Floating conductor with hinged asymmetrical arms, segmented core and ribbons.
  fold=-2 if state=='windup' else 2 if state=='release' else [0,1,2,1,0,-1][f%6]
  poly([(11,12),(21,10),(25,17),(23,27),(18,32),(14,31),(8,26),(7,20)],O)
  poly([(10,16),(14,14),(15,21),(13,28),(10,25),(9,20)],S)
  poly([(19,13),(22,16),(23,22),(20,28),(17,30),(16,25),(18,20)],D)
  for y in [17,21,25]:ln([(13,y),(16,y+1),(20,y-1)],M);ln([(14,y),(16,y)],L)
  poly([(14,4),(19,3),(22,7),(19,11),(15,12),(12,8)],O)
  poly([(15,5),(18,4),(20,7),(17,10),(14,8)],M);ln([(15,5),(17,5)],HIGH)
  for flip in [False,True]:
   xx=24 if flip else 8;end=29 if flip else 3
   ln([(xx,18),(end,17+fold),(end,9+fold)],O,4)
   ln([(xx,18),(end,17+fold),(end,10+fold)],S,2)
   ln([(end,10+fold),(end+2,10+fold)],L);px(end,13+fold,M)
  for x,off in [(11,-1),(20,1)]:
   poly([(x,28),(x+3,29),(x+off*3,34),(x+off,37),(x+off*4,39),(x+off*4-2,39),(x+off-2,35)],D)
   ln([(x+1,30),(x+off*2,34)],M)
  ln([(15,30),(17,33),(15,36)],L);px(16,38,M)
 # Surface articulation is bound to named planes of the newly drawn figure.
 # Keep eyes, outlines and negative space intact; no material scatter/noise.
 layer=Image.new('RGBA',(W,H));q=ImageDraw.Draw(layer)
 def mark(pts,c):q.line([p(x,y) for x,y in pts],fill=c)
 def patch(pts,c):q.polygon([p(x,y) for x,y in pts],fill=c)
 if kind=='warden':
  for x,y in [(10,20),(12,26),(20,19),(21,26)]:
   mark([(x,y),(x-1,y+3),(x,y+6)],D);mark([(x+1,y+1),(x+1,y+3)],L)
  mark([(11,23),(13,22),(14,24),(13,26),(11,25),(11,23)],M)
 elif kind in ['brute','regent','sentinel','ossuary_guard']:
  for pts in [[(9,18),(13,18),(16,20)],[(10,25),(14,27),(17,25)],[(20,20),(21,23),(20,26)]]:mark(pts,M)
  mark([(10,19),(12,19)],HIGH);mark([(10,21),(12,23),(14,23)],D)
  mark([(18,18),(17,22),(18,25)],D)
  for x,y in [(10,18),(17,25),(20,22)]:mark([(x,y),(x,y)],L)
  if kind=='regent':
   mark([(14,11),(14,14)],M);mark([(18,10),(20,10)],M)
 elif kind in ['siren','tide_leviathan']:
  for pts in [[(5,17),(8,22),(11,24)],[(26,17),(24,21),(21,23)],[(7,22),(7,25)],[(24,22),(24,25)]]:mark(pts,M)
  for pts in [[(14,20),(16,22),(19,20)],[(13,24),(16,26),(19,24)],[(16,30),(18,31)]]:mark(pts,D)
  mark([(16,12),(17,12)],O);mark([(19,12),(20,12)],O)
  mark([(14,10),(16,9)],L);mark([(16,15),(18,15)],D)
 elif kind=='ossuary_king':
  for x,y in [(5,11),(6,24),(25,15),(24,27)]:
   mark([(x,y),(x+1,y+3),(x,y+5)],D);mark([(x,y),(x,y+1)],L)
  mark([(11,22),(13,24),(12,27),(11,29)],M);mark([(20,22),(19,25),(20,28)],S)
  mark([(10,8),(12,9),(15,8)],D);mark([(17,7),(18,7)],HIGH)
  for x,y in [(11,28),(19,28)]:mark([(x,y),(x+1,y)],L)
 elif kind=='storm_archon':
  for x,y in [(10,17),(19,16),(12,24),(20,24)]:
   patch([(x,y),(x+2,y),(x+3,y+3),(x+1,y+4)],S);mark([(x,y),(x+2,y)],L)
  mark([(14,18),(17,19),(19,17)],D);mark([(14,22),(17,23),(19,21)],D)
  mark([(16,6),(17,6)],HIGH)
 else:
  # Directed cloth folds and collar seams, not a universal rim-light filter.
  for pts in [[(10,21),(11,24),(10,28)],[(19,22),(18,26),(20,29)],[(11,32),(13,31)]]:mark(pts,M)
  mark([(12,18),(14,19)],L)
 for yy in range(H):
  for xx in range(W):
   old=im.getpixel((xx,yy));v=layer.getpixel((xx,yy))
   if v[3] and old[3]==255 and old[:3] in [tuple(int(c[i:i+2],16) for i in (1,3,5)) for c in [D,S,M]]:im.putpixel((xx,yy),v)
 # Floating figures have individually placed trailing cloth/root tips in each
 # walking phase, so6 animation frames aren't just3 repeated bob positions.
 if state=='walk' and kind in ['reaper','wisp','shade','spark_wraith','siren','ossuary_king','tide_leviathan','storm_archon']:
  flutter=[-2,-1,0,2,1,-1][f%6]
  if kind=='ossuary_king':ln([(11,31),(12+flutter,33),(14+flutter,35)],S);px(14+flutter,34,M)
  elif kind in ['siren','tide_leviathan']:ln([(16,35),(13+flutter,38),(12+flutter,39)],S);px(13+flutter,38,M)
  else:ln([(14,30),(12+flutter,34),(11+flutter,37)],S);px(12+flutter,35,L)
 return export(im)
