"""Eight original 24px vow seals, doubled nearest. No third-party sprites."""
from PIL import Image,ImageDraw
KEYS=['blood','stillwater','pilgrim','conductor','cinders','rime','vanguard','fusillade']
def icon(key):
 im=Image.new('RGBA',(24,24),'#101b2a');d=ImageDraw.Draw(im)
 bone='#f2dfb6';gold='#e8b45b';red='#e65d7e';mint='#50d6c0';blue='#8ec9ee'
 d.rectangle((0,0,23,23),outline='#49616e')
 if key=='blood':
  d.polygon([(12,3),(19,13),(18,19),(12,22),(6,19),(5,13)],fill=red);d.rectangle((11,12,13,19),fill=bone);d.rectangle((8,14,16,16),fill=bone)
 elif key=='stillwater':
  for y,w in [(18,8),(13,6),(8,4)]:d.rectangle((12-w,y,12+w,y+1),fill=blue)
  d.rectangle((11,2,13,8),fill=bone);d.rectangle((9,5,15,6),fill=gold)
 elif key=='pilgrim':
  for x,y in [(6,14),(15,7)]:d.polygon([(x,y-4),(x+3,y-3),(x+3,y+2),(x+1,y+5),(x-2,y+4),(x-2,y)],fill=mint)
  d.line((4,20,19,3),fill=gold)
 elif key=='conductor':
  for x in [5,18]:d.rectangle((x-2,4,x+2,18),fill=blue)
  d.line((5,11,10,8,13,15,18,11),fill=gold,width=2);d.rectangle((10,18,14,20),fill=red)
 elif key=='cinders':
  d.polygon([(11,2),(17,10),(20,7),(21,17),(15,22),(6,19),(3,13),(8,15)],fill=red)
  d.polygon([(11,10),(17,18),(12,21),(8,17)],fill=gold)
  d.rectangle((3,3,6,5),fill=bone)
 elif key=='rime':
  for points in [(12,3,12,21),(3,12,21,12),(5,5,19,19),(5,19,19,5)]:d.line(points,fill=blue,width=2)
  d.rectangle((9,9,15,15),fill=bone);d.rectangle((11,10,13,14),fill=mint)
 elif key=='vanguard':
  d.polygon([(3,4),(12,2),(21,4),(20,14),(12,22),(4,14)],fill=gold)
  d.polygon([(13,5),(7,13),(12,12),(10,19),(18,10),(13,10)],fill='#101b2a');d.line((3,19,7,19),fill=red,width=2)
 else:
  for x,top in [(5,9),(12,3),(19,9)]:
   d.polygon([(x,top),(x-2,top+5),(x-1,top+5),(x-1,20),(x+1,20),(x+1,top+5),(x+2,top+5)],fill=bone)
   d.rectangle((x-2,19,x+2,21),fill=red)
 return im.resize((48,48),Image.Resampling.NEAREST)
