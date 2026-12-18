"""Original, hand-authored 24px inventory glyphs; never extracted from another game."""
from PIL import Image,ImageDraw
KEYS=['damage','haste','vitality','speed','magnet','orbit','nova','multishot','lightning','flame','armor','regen','frost','critical','mend','salvage']
def icon(key):
 im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
 dark='#101b2a';edge='#49616e';bone='#f2dfb6';gold='#e8b45b';red='#e65d7e';mint='#50d6c0';blue='#8ec9ee'
 d.rectangle((0,0,23,23),fill=dark,outline=edge)
 if key in ['damage','orbit','multishot']:
  count=3 if key=='multishot' else 2 if key=='orbit' else 1
  for n in range(count):
   x=6+n*5 if count>1 else 11
   d.polygon([(x-1,6),(x+1,3),(x+2,15),(x,16)],fill=bone);d.rectangle((x-3,15,x+3,16),fill=gold);d.rectangle((x,17,x+1,20),fill=red)
 elif key=='haste':
  d.ellipse((5,5,19,19),outline=gold,width=2);d.line((12,7,12,12,16,12),fill=bone,width=2);d.rectangle((9,2,15,3),fill=mint)
 elif key in ['vitality','mend']:
  if key=='vitality':d.polygon([(4,8),(7,5),(11,5),(12,8),(15,5),(19,6),(21,10),(19,14),(12,21),(4,13)],fill=red);d.line((7,8,9,7),fill=bone,width=2)
  else:d.polygon([(4,8),(8,4),(20,16),(16,20)],fill=bone);d.polygon([(4,16),(16,4),(20,8),(8,20)],fill=gold);d.rectangle((10,9,14,14),fill=red)
 elif key=='speed':
  d.polygon([(12,4),(18,4),(16,13),(21,15),(20,19),(9,19),(9,15)],fill=mint);d.line((4,8,9,8),fill=gold,width=2);d.line((3,13,7,13),fill=bone,width=2)
 elif key=='magnet':
  d.arc((4,4,20,20),0,180,fill=red,width=4);d.rectangle((4,4,7,12),fill=bone);d.rectangle((17,4,20,12),fill=bone)
 elif key in ['nova','frost']:
  c=blue if key=='frost' else gold
  d.line((12,3,12,21),fill=c,width=2);d.line((3,12,21,12),fill=c,width=2)
  for a in [(5,5,19,19),(5,19,19,5)]:d.line(a,fill=c,width=2)
  if key=='nova':d.rectangle((8,8,16,16),fill=red);d.rectangle((10,10,14,14),fill=bone)
  else:d.rectangle((9,9,15,15),fill=mint)
 elif key in ['lightning','critical']:
  d.polygon([(13,3),(6,13),(11,13),(9,21),(19,9),(13,9),(17,3)],fill=blue if key=='lightning' else red)
  d.line((12,6,10,10),fill=bone,width=2)
 elif key=='flame':
  d.polygon([(13,2),(17,9),(20,7),(21,16),(17,21),(7,20),(3,15),(6,9),(9,12)],fill=red);d.polygon([(12,10),(17,18),(12,21),(8,17)],fill=gold);d.rectangle((11,16,13,19),fill=bone)
 elif key=='armor':
  d.polygon([(4,4),(12,2),(21,4),(20,14),(12,22),(5,14)],fill=edge);d.polygon([(7,6),(12,5),(18,6),(17,13),(12,18),(8,13)],fill=blue);d.line((12,6,12,17),fill=bone,width=2)
 elif key=='regen':
  d.polygon([(12,3),(19,13),(19,18),(15,21),(9,21),(5,18),(5,13)],fill=red);d.rectangle((11,10,13,18),fill=bone);d.rectangle((8,13,16,15),fill=bone)
 elif key=='salvage':
  for x,y in [(5,12),(10,5),(15,12)]:d.polygon([(x,y),(x+4,y-2),(x+6,y+3),(x+4,y+8),(x,y+6)],fill=gold);d.line((x+1,y+1,x+3,y),fill=bone)
 return im.resize((48,48),Image.Resampling.NEAREST)
