"""32 distinct original environment objects, drawn at32x40 logical pixels.
Light upper left. Footprints occupy y34..38; highlights are selective.
"""
from PIL import Image,ImageDraw
from art_materials_v29 import P,export,stone,leaves,step_oval

def prop(b,v):
 c=P[b];ink,deep,shade,body,plane,light,edge,accent,warm,pearl=c
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im)
 def oval(box,col):step_oval(d,box,col)
 def jar(x,y,scale=1):
  d.polygon([(x-5,y-13),(x+5,y-13),(x+4,y-9),(x+8,y-5),(x+7,y+4),(x+4,y+7),(x-5,y+7),(x-8,y+3),(x-8,y-5),(x-4,y-9)],fill=deep)
  d.polygon([(x-4,y-11),(x+3,y-11),(x+2,y-8),(x+6,y-4),(x+5,y+3),(x+3,y+5),(x-4,y+5),(x-6,y+2),(x-6,y-4),(x-2,y-8)],fill=body)
  d.line((x-4,y-9,x-4,y-3,x-5,y-1,x-5,y+2),fill=light);d.line((x+4,y-3,x+4,y+3),fill=shade)
  d.rectangle((x-5,y-13,x+5,y-12),fill=light);d.line((x-3,y-13,x+3,y-13),fill=deep)
  d.line((x-5,y-3,x+5,y-3),fill=plane);d.line((x-4,y+1,x+4,y+1),fill=warm)
 def mushroom(x,y,r,colors):
  a,z,h=colors
  d.polygon([(x-2,y),(x+2,y),(x+3,y+12),(x+6,y+14),(x-4,y+14),(x-2,y+10)],fill='#384c46')
  d.line((x-1,y+2,x-1,y+11,x-2,y+13),fill='#9baf88');d.line((x+2,y+5,x+2,y+12),fill='#243b3b')
  d.polygon([(x-r,y),(x-r+2,y-5),(x-4,y-r//2-3),(x+2,y-r//2-5),(x+r-2,y-4),(x+r,y+1),(x+r-3,y+3),(x-r+2,y+3)],fill=a)
  d.polygon([(x-r+2,y-1),(x-r+4,y-5),(x-3,y-r//2-2),(x+2,y-r//2-3),(x+r-3,y-3),(x+r-1,y)],fill=z)
  d.line((x-r+5,y-5,x-2,y-r//2-2,x+2,y-r//2-2),fill=h)
  for dx in [-r+4,-2,r-4]:d.line((x+dx,y+1,x+dx//2,y+3),fill='#a59f83')
  d.line((x-r+3,y+4,x+r-3,y+4),fill='#243840')
 def fern(x,y,size=12):
  d.line((x,y,x-1,y-size),fill=light)
  for n in range(4):
   yy=y-n*3-2;w=7-n
   d.line((x,yy,x-w,yy-3),fill=body,width=2);d.line((x,yy,x+w-1,yy-4),fill=plane)
   d.line((x-w+1,yy-3,x-w+3,yy-3),fill=light)
 if b==0:
  if v==0:
   mushroom(17,18,12,('#233d47','#487969','#9fbf8c'));mushroom(6,26,5,('#203d40','#588b70','#b5c79a'));mushroom(26,29,5,('#223c3c','#6a9875','#b3c8a0'))
  elif v==1:
   d.polygon([(9,35),(13,23),(22,25),(26,35),(22,38),(11,38)],fill=deep)
   fern(15,35,23);fern(22,35,15);fern(8,34,11)
  elif v==2:
   d.polygon([(4,24),(24,18),(29,22),(28,32),(10,38),(3,34)],fill='#25342f');d.polygon([(5,25),(24,20),(27,23),(9,29),(5,34)],fill='#68634a')
   d.line((7,25,23,21),fill='#a18c60');d.line((10,30,25,25),fill='#3b4435');oval((2,25,12,37),'#9b8660');oval((4,27,10,35),'#564f3d');d.line((6,29,8,29,9,31,7,33),fill='#a18c60');leaves(d,22,21,6,c)
  else:
   d.line((15,35,16,21),fill='#7c7350',width=2)
   for x,y,r in [(9,24,8),(21,25,9),(17,14,10)]:leaves(d,x,y,r,c)
   for x,y in [(12,11),(20,19),(5,24)]:d.rectangle((x,y,x+1,y+1),fill='#ba9b79');d.point((x,y),fill='#d2c59b')
 elif b==1:
  if v==0:
   stone(d,8,30,17,7,c,1);stone(d,10,12,13,18,c,1);stone(d,8,7,17,5,c,1)
   for x in [12,17,21]:d.line((x,14,x,28),fill=shade);d.line((x-1,14,x-1,27),fill=light)
   d.line((9,7,13,4,19,5,23,8),fill=plane)
  elif v==1:jar(13,28);d.polygon([(19,35),(22,30),(28,30),(30,35),(26,38),(20,38)],fill=body);d.line((23,31,27,31),fill=light)
  elif v==2:
   stone(d,5,31,23,6,c,1);d.polygon([(10,31),(10,9),(14,4),(23,8),(24,29),(21,33)],fill=deep);d.polygon([(12,29),(12,10),(15,6),(21,10),(21,29)],fill=body);d.line((13,11,13,26),fill=light);d.line((16,15,19,15,16,19,19,19),fill='#75a69b')
  else:
   d.rectangle((14,12,19,35),fill='#3b6351');d.rectangle((15,9,18,34),fill='#718260');d.line((16,12,16,32),fill='#b2a079');d.line((14,26,7,26,7,18),fill='#3e6551',width=4);d.line((18,21,25,21,25,13),fill='#55765a',width=4);d.line((6,19,6,24,12,24),fill='#8f9c71');d.point((16,10),fill='#d1be8b');d.line((12,35,23,35),fill=deep)
 elif b==2:
  if v==0:
   for x,y,r in [(9,19,6),(19,8,7),(26,27,5)]:
    d.polygon([(x-r,y+12),(x-r,y),(x,y-7),(x+r,y-1),(x+r-1,y+13),(x,y+17)],fill=shade);d.polygon([(x-r+1,y),(x,y-5),(x+1,y+13),(x-3,y+12)],fill=light);d.line((x,y-4,x,y+9),fill=pearl);d.line((x+2,y+1,x+r-2,y+1),fill=plane)
  elif v==1:
   stone(d,5,27,24,11,c,1);d.polygon([(6,27),(10,18),(19,15),(28,25),(24,30),(13,31)],fill=plane);d.line((10,21,18,18,24,24),fill=edge);d.line((13,29,16,24,20,27),fill=shade)
  elif v==2:
   stone(d,9,17,14,20,c,1);d.rectangle((12,21,19,31),fill=deep);d.line((13,23,17,29,19,25),fill=light);d.polygon([(7,17),(11,9),(19,8),(25,16)],fill=light);d.line((10,13,19,10,22,13),fill=pearl);d.line((10,17,10,23),fill=light);d.line((22,17,22,26),fill=plane)
  else:
   d.line((15,35,15,20,11,12,12,5),fill=shade,width=3);d.line((14,31,14,20,10,13),fill=light);d.line((15,22,23,16,25,9),fill=plane,width=2);d.line((10,13,5,11,4,6),fill=edge);d.line((21,17,19,9),fill=light);d.line((11,35,20,35),fill=shade)
 elif b==3:
  if v==0:mushroom(15,21,12,('#432e45','#89556a','#bd9096'));mushroom(25,30,5,('#423044','#876579','#c5aba6'))
  elif v==1:
   d.line((9,35,10,21,15,9),fill='#67555b',width=3);d.line((20,35,22,15),fill='#58434d',width=2)
   for x,y,r in [(10,24,7),(17,12,10),(24,23,6)]:
    d.polygon([(x-r,y),(x-r+4,y-6),(x+4,y-7),(x+r,y),(x+r-1,y+4),(x-r+1,y+3)],fill=deep);d.line((x-r+3,y-2,x+2,y-5,x+r-2,y-1),fill=light);d.line((x-r+2,y+2,x+r-2,y+2),fill=body)
  elif v==2:
   d.polygon([(5,35),(9,30),(9,19),(6,13),(11,11),(14,19),(18,19),(22,10),(27,12),(24,20),(24,32),(29,36)],fill='#42343a');d.line((10,16,13,23,12,32),fill='#9b7a70');d.line((21,17,20,31),fill='#6d5359');d.line((14,31,17,27,17,23),fill=ink);mushroom(7,25,5,('#3a3545','#7b697d','#b6acaa'))
  else:
   d.line((9,35,9,10),fill='#626b52');d.line((21,36,22,16),fill='#797758');d.line((15,36,14,20),fill='#555b4e')
   for x,y in [(9,9),(22,15),(14,19)]:oval((x-3,y-7,x+3,y+2),'#684855');d.line((x-1,y-5,x-1,y),fill='#a07c7a');d.point((x,y-6),fill='#c9a494')
 elif b==4:
  if v==0:
   stone(d,7,32,18,6,c,1);d.polygon([(10,32),(10,13),(13,8),(20,8),(23,13),(23,32)],fill=body);d.line((11,15,11,29),fill=light);d.line((14,12,19,12),fill=edge);d.line((16,16,16,25),fill='#c3b39b');d.line((13,19,19,19),fill='#c3b39b');d.line((15,28,20,28),fill=shade)
  elif v==1:
   stone(d,8,31,17,6,c,1);d.rectangle((14,12,19,31),fill='#83736e');oval((10,8,23,13),light);d.rectangle((15,5,18,10),fill='#c5af91');d.point((16,4),fill='#e1c88f');d.line((13,12,21,12),fill=deep)
  elif v==2:
   d.polygon([(3,33),(17,22),(28,26),(28,32),(13,39),(3,37)],fill=deep);d.polygon([(4,31),(16,21),(27,25),(15,35)],fill=plane);d.line((6,31,17,23,24,25),fill=edge);d.line((12,29,18,30),fill=shade);d.line((16,26,13,33),fill=shade)
  else:
   d.polygon([(7,34),(8,20),(12,13),(22,13),(26,20),(24,35),(20,38),(10,38)],fill='#4d4550');d.polygon([(9,20),(13,15),(20,15),(23,20),(22,29),(11,30)],fill='#b9ac97');d.rectangle((11,21,14,24),fill=ink);d.rectangle((19,21,22,24),fill=ink);d.polygon([(17,25),(15,28),(18,28)],fill=shade);d.rectangle((13,30,20,34),fill='#998d7e');d.line((15,31,15,34),fill=deep);d.line((18,31,18,34),fill=deep)
 elif b==5:
  if v==0:
   for x,y in [(8,33),(16,35),(24,31)]:
    d.line((x,y,x,y-15,x-4,y-22),fill=body,width=3);d.line((x,y-8,x+5,y-14,x+5,y-20),fill=plane,width=2);d.line((x-1,y-1,x-1,y-14),fill=light);d.point((x-4,y-22),fill=accent)
  elif v==1:
   d.polygon([(3,34),(7,22),(13,17),(20,18),(29,33),(24,38),(8,38)],fill=shade)
   for x in [8,12,16,20,24]:d.line((x,34,15,20),fill=light if x%8 else plane)
   d.line((8,35,24,35),fill=edge);d.line((13,21,17,20),fill=pearl)
  elif v==2:
   jar(16,29);d.line((14,12,12,7,14,3),fill=body,width=2);d.line((19,14,23,9,22,5),fill=plane,width=2);d.line((8,34,6,29),fill=light);d.line((22,34,26,27),fill=plane)
  else:
   d.line((17,36,16,16),fill='#657b6c',width=3);mushroom(15,18,12,('#20474c','#4b8a83','#b6d2ad'));d.line((7,18,8,26,10,30),fill=light);d.line((21,18,21,25,23,30),fill=accent)
 elif b==6:
  if v==0:
   stone(d,5,29,24,9,c,1);d.polygon([(7,28),(10,17),(22,17),(27,28),(23,31),(11,31)],fill=body);d.rectangle((11,21,22,26),fill=ink)
   for x in [13,18,22]:d.line((x,25,x+1,21),fill='#dfb878');d.point((x,21),fill='#f4d8a0')
   d.line((10,18,22,18),fill=light)
  elif v==1:
   for x,y,ww,hh in [(5,23,12,14),(16,29,14,8),(12,13,12,16)]:stone(d,x,y,ww,hh,c,1)
   d.line((14,15,15,23,19,27,18,34),fill='#cc855c');d.line((15,17,16,23),fill='#e3b47d')
  elif v==2:
   stone(d,7,32,18,6,c,1);stone(d,10,13,13,19,c,1);stone(d,7,8,19,5,c,1);d.line((15,15,13,21,17,26,15,31),fill=shade);d.line((12,8,14,4,20,6),fill=plane)
  else:
   d.line((8,35,12,24,10,16,12,7),fill='#665350',width=3);d.line((12,24,24,17,25,10),fill=body,width=3);d.line((11,17,5,12,5,8),fill=plane,width=2);d.line((9,33,13,25),fill=light);d.point((12,7),fill='#d39b6f');d.point((25,10),fill='#c28159')
 else:
  if v==0:
   stone(d,8,31,18,7,c,1);d.rectangle((13,13,20,31),fill=shade);d.line((14,14,14,30),fill=light)
   for yy in [12,18,24]:d.rectangle((10,yy,23,yy+2),fill=body);d.line((11,yy,21,yy),fill=edge)
   d.line((16,12,16,5,19,2),fill='#b1a988',width=2);d.point((19,2),fill=pearl)
  elif v==1:
   d.polygon([(5,16),(21,12),(28,18),(28,33),(12,38),(5,33)],fill=deep);d.polygon([(7,17),(21,14),(25,18),(12,22)],fill=light);d.polygon([(7,19),(12,24),(12,35),(7,32)],fill=body);d.polygon([(14,24),(26,20),(26,32),(14,36)],fill=shade);d.line((16,26,23,24),fill=plane);d.line((16,30,23,28),fill=plane)
  elif v==2:
   d.line((6,35,25,35),fill=shade,width=3)
   for i in range(3):
    y=31-i*8;d.line((8,y,22,y),fill='#a29276',width=2);d.line((10,y-2,24,y-2),fill='#c0b496');d.line((8,y,10,y-2),fill='#d1c6a7');d.line((22,y,24,y-2),fill=deep)
   d.line((15,10,15,5,19,3),fill=light,width=2)
  else:
   stone(d,7,32,19,6,c,1);d.polygon([(13,31),(11,11),(16,5),(22,12),(20,30)],fill=body);d.polygon([(13,12),(16,8),(17,28),(14,26)],fill=light);d.line((16,10,16,24),fill=pearl);d.line((19,14,20,27),fill=shade);d.line((6,24,9,27),fill=accent);d.line((24,15,27,18),fill=accent)
 return export(im)
