"""Original 12px pickup materials/closed-chest glints. Four frames packed in old slots."""
from PIL import Image,ImageDraw
DARK='#101b2a';EDGE='#596d76';BONE='#e9dfbd';GOLD='#e7b76b';MINT='#68d7c4';RED='#dc7086'
KEYS=['heal','magnet','chest','hourglass','bomb']
def pickup(key,f):
 im=Image.new('RGBA',(12,12));d=ImageDraw.Draw(im)
 if key=='heal':
  d.rectangle((4,0,7,2),fill=GOLD);d.polygon([(3,3),(8,3),(10,6),(9,10),(7,11),(3,10),(2,7)],fill=DARK)
  d.polygon([(4,4),(7,4),(8,6),(8,9),(4,9),(3,7)],fill=RED)
  d.line((3,5,3,7),fill=BONE);d.point([(6,8),(6,7),(6,6),(5,6)][f],fill='#f3bdac')
 elif key=='magnet':
  d.arc((1,1,10,10),0,180,fill=DARK,width=4);d.arc((2,1,9,9),0,180,fill=RED,width=2)
  d.rectangle((1,1,3,6),fill=EDGE);d.rectangle((8,1,10,6),fill=EDGE)
  d.rectangle((1,1,3,3),fill=BONE);d.rectangle((8,1,10,3),fill=MINT)
  d.point([(4,0),(6,1),(7,0),(5,2)][f],fill=GOLD)
 elif key=='chest':
  # Closed lid throughout. Readiness is a separate truthful state badge.
  d.polygon([(1,3),(3,1),(8,1),(10,3),(10,10),(1,10)],fill=DARK)
  d.rectangle((2,4,9,9),fill='#714653');d.rectangle((3,2,8,3),fill='#a36a5b')
  d.line((2,5,9,5),fill=GOLD);d.rectangle((3,3,3,9),fill=GOLD);d.rectangle((8,3,8,9),fill=GOLD)
  d.rectangle((5,5,6,7),fill=GOLD);d.point((5,6),fill=DARK)
  d.point([(3,2),(8,3),(8,8),(3,7)][f],fill=BONE)
 elif key=='hourglass':
  d.rectangle((2,0,9,1),fill=GOLD);d.rectangle((2,10,9,11),fill=GOLD)
  d.polygon([(3,2),(8,2),(8,4),(6,6),(8,8),(8,9),(3,9),(3,8),(5,6),(3,4)],fill='#306073')
  d.line((3,2,3,4),fill=MINT);d.line((8,7,8,9),fill=MINT)
  d.line((4,2+f//2,7,2+f//2),fill=BONE);d.rectangle((4,9-f//2,7,9),fill=GOLD)
  d.point((5,4+f),fill=BONE)
 else:
  d.ellipse((1,3,10,11),fill=DARK);d.ellipse((2,4,9,10),fill='#465967')
  d.line((3,5,3,7),fill='#a8c0c4');d.rectangle((5,3,7,4),fill=EDGE)
  d.line((6,3,6,1,8,1),fill=GOLD);d.point([(9,0),(9,1),(10,0),(8,0)][f],fill=RED)
 return im.resize((24,24),Image.Resampling.NEAREST)
def ready_badge():
 im=Image.new('RGBA',(8,8));d=ImageDraw.Draw(im)
 d.polygon([(3,0),(4,0),(7,3),(7,4),(4,7),(3,7),(0,4),(0,3)],fill=DARK)
 d.line((1,3,3,1,4,1,6,3),fill=GOLD);d.line((1,4,3,6,4,6,6,4),fill=GOLD)
 d.line((2,4,3,3,4,3,5,4),fill=MINT);d.point((3,4),fill=MINT)
 return im.resize((16,16),Image.Resampling.NEAREST)
