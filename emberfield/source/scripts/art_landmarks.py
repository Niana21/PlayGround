"""Small, authored ecology landmarks: no copies of reference-game pixels."""
from PIL import Image,ImageDraw
from stage_art import COLORS

def supply(b,spent):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(48,56));d=ImageDraw.Draw(im)
 d.ellipse((3,41,44,53),fill='#070b1788')
 d.polygon([(9,43),(15,35),(34,36),(40,45),(31,49),(15,48)],fill=dark)
 if spent:
  for box in [(10,37,17,43),(20,40,27,47),(31,35,37,41)]:
   d.rectangle(box,fill=mid);d.line((box[0],box[1],box[2],box[1]),fill=hi,width=2)
  return im
 if b==0: # luminous seed pod
  d.line((24,43,24,29),fill=mid,width=4)
  d.polygon([(10,29),(14,14),(23,7),(34,13),(39,28),(31,38),(18,37)],fill=dark)
  d.polygon([(14,28),(17,16),(23,12),(30,16),(34,27),(29,33),(19,32)],fill=mid)
  for x,y in [(19,17),(25,23),(18,27)]:d.rectangle((x,y,x+3,y+3),fill=accent)
 elif b in (1,4): # glazed urn / reliquary
  d.polygon([(14,12),(33,12),(31,20),(37,28),(34,42),(28,47),(17,44),(11,34),(16,22)],fill=dark)
  d.polygon([(17,17),(30,17),(27,23),(33,30),(30,40),(23,43),(16,36),(17,27),(21,21)],fill=mid)
  d.rectangle((13,9,34,14),fill=hi);d.line((17,29,30,29),fill=accent,width=3)
  if b==4:
   d.rectangle((20,22,26,29),fill=hi);d.rectangle((21,24,22,25),fill=dark);d.rectangle((25,24,26,25),fill=dark)
 elif b==2:
  for pts in [[(8,30),(14,14),(20,29),(17,43)],[(18,34),(25,4),(32,27),(27,45)],[(28,35),(39,19),(40,37),(32,45)]]:
   d.polygon(pts,fill=mid);d.line(pts[:2],fill=accent,width=2)
 elif b==3:
  for x,y in [(16,26),(25,22),(31,33)]:
   d.ellipse((x-9,y-12,x+8,y+8),fill=dark);d.ellipse((x-7,y-10,x+5,y+5),fill=mid);d.rectangle((x-2,y-5,x+1,y-2),fill=accent)
 elif b==5:
  d.polygon([(8,29),(13,15),(22,10),(33,14),(41,29),(33,42),(19,45)],fill=mid)
  for x in [13,20,28,35]:d.line((23,38,x,18),fill=hi,width=2)
  d.ellipse((19,23,30,35),fill=accent);d.rectangle((22,24,25,27),fill='#e4ffff')
 elif b==6:
  d.rectangle((12,25,36,42),fill=mid);d.line((10,26,38,26),fill=hi,width=3)
  for x in [18,25,30]:
   d.polygon([(x-5,25),(x-4,13),(x,18),(x+3,6),(x+7,23)],fill=accent)
  d.line((16,32,32,32),fill=dark,width=2)
 else:
  d.rectangle((19,13,29,44),fill=dark)
  for y in [16,23,30,37]:d.rectangle((13,y,35,y+3),fill=hi);d.line((14,y+1,34,y+1),fill=accent)
  d.polygon([(24,3),(30,9),(24,15),(18,9)],fill=accent)
 return im

def detail(b,v):
 dark,mid,hi,accent=COLORS[b];im=Image.new('RGBA',(64,48));d=ImageDraw.Draw(im)
 if b==0:
  for x,y in [(12,34),(28,27),(45,33)]:
   d.line((x,y,x-3,y-13),fill=mid,width=2);d.line((x-2,y-10,x-10,y-13),fill=hi,width=2);d.line((x-1,y-8,x+7,y-14),fill=mid,width=2)
  if v:d.rectangle((29,14,32,17),fill=accent)
 elif b==1:
  if v:
   for x,y in [(12,21),(22,26),(33,20),(43,28)]:d.line((x,y,x+5,y+1),fill=hi,width=2)
  else:
   d.arc((13,7,46,39),10,174,fill=mid,width=4);d.line((22,17,22,31),fill=hi,width=2);d.line((30,18,30,34),fill=hi,width=2)
 elif b==2:
  d.line((5,29,22,24,31,12,47,20,60,11),fill=hi,width=2)
  if v:d.line((31,12,28,34,42,40),fill=mid,width=2)
 elif b==3:
  d.ellipse((10,18,52,37),fill=dark);d.arc((14,20,48,33),5,165,fill=mid,width=2)
  for x,y in [(17,15),(38,22),(48,17)]:d.line((x,y+12,x-2,y-5),fill=mid,width=2)
  if v:d.rectangle((37,14,40,17),fill=accent)
 elif b==4:
  for x,y,w,h in [(9,19,17,8),(31,26,14,7),(28,9,12,6)]:d.rectangle((x,y,x+w,y+h),fill=mid);d.line((x,y,x+w,y),fill=hi,width=2)
  if v:d.line((17,8,38,37),fill=dark,width=3)
 elif b==5:
  for x,y in [(12,33),(25,24),(39,32),(49,27)]:
   d.line((x,y,x-3,y-13,x,y-22),fill=mid,width=2);d.line((x,y-3,x+5,y-12),fill=hi,width=2)
  if v:d.rectangle((24,12,27,15),fill=accent)
 elif b==6:
  d.line((8,33,20,24,25,11,33,21,47,19,56,9),fill=dark,width=5)
  d.line((8,32,20,23,25,10,33,20,47,18,56,8),fill=mid,width=2)
  if v:d.line((21,23,25,12,32,21),fill=hi,width=2)
 else:
  d.line((8,30,20,30,20,15,40,15,40,34,55,34),fill=mid,width=3)
  d.rectangle((16,11,23,18),outline=hi,width=2);d.rectangle((37,31,43,37),fill=hi if v else mid)
 return im
