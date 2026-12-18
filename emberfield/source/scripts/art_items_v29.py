"""Original24px equipment icons. Same gameplay meaning, material-specific planes.
Steel: cool body/warm edge. Leather: dark turned edges. Glass: continuous rim
and asymmetric reflection, never an opaque white centre. No antialiasing.
"""
from PIL import Image,ImageDraw
from art_materials_v29 import step_oval,export
KEYS=['damage','haste','vitality','speed','magnet','orbit','nova','multishot','lightning','flame','armor','regen','frost','critical','mend','salvage']
def icon(key):
 im=Image.new('RGBA',(24,24),'#1b2732');d=ImageDraw.Draw(im)
 ink='#111c29';shade='#3c535c';steel='#769b9c';edge='#cad0b0';bronze='#a78c63';gold='#d3b580';red='#ab6975';rose='#d39894';teal='#6aa995'
 d.line((1,22,22,22,22,1),fill='#101a26');d.line((1,21,1,1,21,1),fill='#4a6266')
 for x,y in [(2,2),(20,2),(2,20),(20,20)]:d.point((x,y),fill=bronze)
 def sword(x,y=0):
  d.polygon([(x-2,14+y),(x-2,7+y),(x+1,3+y),(x+3,7+y),(x+2,15+y)],fill=shade)
  d.polygon([(x-1,13+y),(x-1,7+y),(x+1,5+y),(x+1,13+y)],fill=steel);d.line((x,7+y,x,13+y),fill=edge)
  d.line((x-3,15+y,x+3,15+y),fill=bronze);d.line((x,16+y,x,19+y),fill=red);d.point((x,20+y),fill=gold)
 if key in ['damage','orbit','multishot']:
  if key=='damage':sword(11)
  elif key=='orbit':
   d.line((5,6,3,11,5,17,10,20),fill=teal);sword(14);d.point((5,6),fill=edge)
  else:
   for x in [5,11,17]:
    d.line((x,17,x+2,7),fill=steel,width=2);d.line((x-2,16,x+3,17),fill=bronze);d.point((x+2,5),fill=edge)
 elif key=='haste':
  step_oval(d,(4,5,20,21),ink);step_oval(d,(5,5,19,19),bronze);step_oval(d,(7,7,17,17),'#263b43');d.line((12,8,12,12,16,13),fill=edge);d.rectangle((10,3,14,4),fill=gold)
  for x,y in [(12,6),(6,12),(12,18),(18,12)]:d.point((x,y),fill=edge)
 elif key=='vitality':
  d.polygon([(4,8),(7,5),(10,5),(12,8),(15,5),(18,6),(20,9),(19,14),(12,21),(5,15)],fill='#643c52');d.polygon([(5,9),(7,7),(10,7),(12,10),(15,7),(18,8),(18,12),(12,18),(6,13)],fill=red);d.line((7,8,9,8),fill=rose);d.line((8,14,11,17),fill='#c48686')
 elif key=='speed':
  d.polygon([(12,4),(19,4),(17,13),(21,15),(21,19),(8,20),(7,16),(11,14)],fill=shade);d.polygon([(13,5),(17,5),(15,14),(19,16),(19,17),(10,18),(10,16),(13,14)],fill=teal);d.line((8,19,20,19),fill=bronze);d.line((13,8,17,8),fill=gold);d.line((13,11,16,11),fill=gold);d.line((3,9,8,9),fill=shade);d.line((3,13,6,13),fill=steel)
 elif key=='magnet':
  d.polygon([(4,5),(9,5),(9,13),(10,16),(14,16),(15,13),(15,5),(20,5),(20,14),(17,20),(8,20),(4,15)],fill='#55354b');d.line((6,10,6,14,9,18,15,18,18,14,18,10),fill=red,width=2);d.rectangle((5,5,8,9),fill=steel);d.rectangle((16,5,19,9),fill=steel);d.line((5,5,8,5),fill=edge);d.line((16,5,19,5),fill=edge)
 elif key in ['nova','frost']:
  color=gold if key=='nova' else steel
  for pts in [[(12,4),(12,20)],[(4,12),(20,12)],[(6,6),(18,18)],[(6,18),(18,6)]]:d.line(pts,fill=color)
  if key=='frost':
   for pts in [[(9,5),(12,8),(15,5)],[(9,19),(12,16),(15,19)],[(5,9),(8,12),(5,15)],[(19,9),(16,12),(19,15)]]:d.line(pts,fill=teal)
   d.polygon([(12,9),(15,12),(12,15),(9,12)],fill=edge)
  else:
   d.polygon([(12,7),(17,12),(12,17),(7,12)],fill=red);d.polygon([(12,9),(15,12),(12,15),(9,12)],fill=gold);d.point((12,11),fill=edge)
 elif key=='lightning':
  d.polygon([(13,3),(6,13),(10,14),(9,21),(19,9),(14,9),(17,3)],fill=shade);d.polygon([(13,5),(8,12),(13,12),(11,18),(17,10),(12,10),(15,5)],fill=steel);d.line((13,6,10,10),fill=edge)
 elif key=='critical':
  d.polygon([(3,12),(7,7),(16,7),(21,12),(16,17),(7,17)],fill='#633f55');d.line((5,12,8,9,16,9,19,12),fill=rose);d.line((6,14,9,16,16,16),fill=red);d.rectangle((11,9,14,15),fill=gold);d.rectangle((12,10,13,14),fill=ink);d.point((11,9),fill=edge)
 elif key=='flame':
  d.polygon([(12,3),(15,9),(19,7),(20,15),(17,20),(9,21),(4,17),(5,11),(9,14)],fill='#70434e');d.polygon([(12,7),(13,13),(17,11),(18,15),(15,19),(9,19),(6,16),(7,14),(10,16)],fill='#c18161');d.polygon([(12,12),(15,17),(12,19),(10,17)],fill=gold);d.point((12,17),fill=edge)
 elif key=='armor':
  d.polygon([(4,5),(12,2),(20,5),(19,14),(12,21),(5,14)],fill=shade);d.polygon([(6,6),(12,4),(18,6),(17,13),(12,18),(7,13)],fill=steel);d.polygon([(12,5),(16,7),(16,12),(12,16)],fill='#4f717c');d.line((6,6,12,4,17,6),fill=edge);d.line((12,6,12,17),fill=bronze);d.point((8,8),fill=gold);d.point((16,8),fill=bronze)
 elif key=='regen':
  d.polygon([(8,5),(16,5),(16,8),(19,11),(19,18),(16,21),(8,21),(5,18),(5,11),(8,8)],fill=shade);d.rectangle((8,3,16,5),fill=bronze);d.polygon([(9,10),(15,10),(17,12),(17,18),(15,19),(9,19),(7,17),(7,12)],fill=red);d.line((7,10,7,16),fill=steel);d.line((11,12,11,17),fill=edge);d.line((9,14,14,14),fill=edge);d.point((15,11),fill=rose)
 elif key=='mend':
  d.polygon([(4,8),(8,4),(20,16),(16,20)],fill=bronze);d.polygon([(4,16),(16,4),(20,8),(8,20)],fill=steel)
  for x,y in [(7,8),(9,10),(15,14),(16,16),(7,16),(16,7)]:d.line((x,y,x+1,y+1),fill=edge)
  d.rectangle((10,10,14,14),fill=red);d.point((11,11),fill=rose)
 else:
  for x,y in [(5,13),(10,6),(15,13)]:
   d.polygon([(x,y),(x+4,y-2),(x+6,y+2),(x+5,y+7),(x+1,y+7),(x-1,y+4)],fill='#685841');d.polygon([(x,y+1),(x+3,y-1),(x+4,y+2),(x+3,y+5),(x+1,y+5)],fill=bronze);d.line((x+1,y+1,x+3,y),fill=gold)
 return export(im)
