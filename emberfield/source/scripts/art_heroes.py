"""0.18 hand-authored32x40 hero poses. Stepped hue ramps, no blur or rotations.
Stable face/feet anchors; cloth follows the gait instead of translating a whole cutout.
"""
from PIL import Image, ImageDraw
HEROES=['player','seer','reaver']
PALETTES=[
 ['#101b28','#20333f','#36525b','#658185','#a7b7ad','#ddccaa','#c38d65','#a65954'],
 ['#1c1a2c','#312c44','#51435e','#82718e','#b6a4b6','#ddd0b7','#83b4a8','#517f83'],
 ['#211c2b','#392e40','#604657','#94707d','#c1a3a2','#dfcfb4','#b77d85','#79516c'],
]
def hero(kind,f,pose):
 assert kind in HEROES and pose in ['walk','idle','attack','dash']
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im)
 edge,shade,mid,light,hi,bone,accent,secondary=PALETTES[HEROES.index(kind)]
 walk=pose=='walk';cast=pose=='attack';dash=pose=='dash'
 stride=[-2,-1,1,2,1,-1][f%6] if walk else 0
 bob=([0,-1,-1,0,1,1][f%6] if walk else [0,0,-1,0][f%4])
 lean=([0,-1,1,0][f%4] if cast else 0)
 hem=([-1,0,1,2,1,0][f%6] if walk else [0,1,0,-1][f%4])
 def p(pts,c):d.polygon(pts,fill=c)
 def l(pts,c,w=1):d.line(pts,fill=c,width=w)
 def r(box,c):d.rectangle(box,fill=c)
 def body(pts,c):p([(x+lean,y+bob) for x,y in pts],c)
 if dash:
  stride=[-2,-1,1,2][f%4];bob=[1,2,2,1][f%4];lean=[1,2,2,1][f%4];hem=[0,1,2,1][f%4]
 # Grounded opposed legs. Belt stays above the stride, boots do not float with bob.
 for x,s in [(11,stride),(20,-stride)]:
  p([(x,27),(x+3,27),(x+3+s//2,34),(x+2+s,37),(x-2+s,37),(x-1+s//2,33)],edge)
  l([(x+1,29),(x+1+s//2,34)],mid,2)
  r((x-1+s,35,x+3+s,37),shade);l([(x+s,35),(x+2+s,35)],light)
 # Weighted coat with a delayed asymmetric hem and clustered fold shadows.
 body([(9,15),(22,15),(25+hem,29),(25,33),(21,31+hem),(18,35),(14,32),(8,34),(5-hem,30)],edge)
 body([(10,17),(21,17),(23+hem,29),(21,29+hem),(18,32),(14,29),(9,31),(7-hem,29)],shade)
 body([(10,18),(13,19),(12,26),(10,30),(8,30),(9,25)],mid)
 body([(20,18),(21,22),(22+hem,28),(20,27),(18,22)],mid)
 l([(9+lean,23+bob),(8+lean,27+bob)],light)
 body([(14,24),(17,24),(18,30),(16,28)],edge)
 body([(11,17),(20,17),(22,21),(20,27),(12,27),(10,22)],edge)
 body([(12,18),(19,18),(20,21),(18,25),(13,24)],mid)
 l([(12+lean,19+bob),(17+lean,19+bob),(19+lean,21+bob)],light)
 l([(13+lean,21+bob),(16+lean,23+bob)],hi)
 body([(11,26),(21,26),(21,28),(11,28)],shade)
 r((16+lean,26+bob,18+lean,27+bob),accent)
 # Layered shoulder pieces: warm lit upper edges, cool undersides.
 body([(7,17),(10,15),(14,17),(12,21),(7,20)],edge)
 body([(8,17),(10,16),(12,18),(11,19),(8,19)],light)
 body([(20,17),(23,16),(25,19),(23,22),(20,20)],edge)
 body([(21,18),(23,17),(24,19),(22,20)],mid)
 # Face is a stable value landmark. Eyes never blink into transparency.
 def mask(x,y):
  p([(x,y),(x+7,y),(x+7,y+5),(x+5,y+8),(x+2,y+7),(x,y+5)],bone)
  p([(x+5,y+1),(x+7,y+1),(x+7,y+5),(x+5,y+7),(x+4,y+6)],hi)
  r((x+1,y+2,x+2,y+3),edge);r((x+5,y+2,x+6,y+3),edge)
  l([(x+3,y+4),(x+3,y+6)],mid)
  d.point((x+1,y+1),accent)
 if kind=='seer':
  body([(3,12),(9,8),(13,2),(17,0),(20,6),(22,9),(29,12),(25,15),(8,15)],edge)
  body([(7,11),(12,8),(15,3),(17,3),(18,8),(23,12)],mid)
  body([(13,8),(16,3),(17,7),(18,10)],light)
  l([(8+lean,12+bob),(16+lean,13+bob),(24+lean,12+bob)],accent)
  mask(12+lean,14+bob)
 elif kind=='player':
  body([(6,15),(8,8),(12,4),(17,3),(22,7),(25,15),(23,19),(9,19)],edge)
  body([(8,14),(10,8),(15,5),(18,5),(13,10),(12,17),(9,17)],mid)
  l([(10+lean,10+bob),(13+lean,7+bob),(16+lean,6+bob)],light)
  body([(20,8),(22,11),(23,15),(21,17),(20,13)],shade)
  mask(13+lean,10+bob)
 else:
  body([(7,16),(8,9),(12,4),(17,3),(23,7),(25,14),(22,19),(10,19)],edge)
  body([(9,14),(10,9),(15,5),(18,5),(14,10),(13,17),(10,17)],mid)
  l([(11+lean,9+bob),(15+lean,6+bob),(17+lean,6+bob)],light)
  mask(13+lean,10+bob)
  # Broad scarf folds move independently from the head and coat hem.
  body([(12,18),(8,17),(4,18+hem),(1,16+hem),(2,20+hem),(7,22),(13,20)],secondary)
  l([(3,19+hem+bob),(7,20+bob),(11,19+bob)],accent)
  l([(11+lean,17+bob),(17+lean,18+bob),(21+lean,17+bob)],accent,2)
 # Arms and equipment use semantic anticipation/release/recovery, not image rotations.
 arm=stride//2 if walk else [0,1,0,-1][f%4]
 body([(8,21),(10,22),(10+arm,25),(7+arm,25)],mid)
 r((7+arm+lean,24+bob,9+arm+lean,26+bob),bone)
 if kind=='player':
  lift=[0,2,4,1][f%4] if cast else arm
  l([(23+lean,23+bob),(27,25-lift)],edge,3)
  l([(23+lean,23+bob),(26,24-lift)],light,2)
  r((25,23-lift,27,25-lift),bone)
  l([(27,31-lift),(27,12-lift)],edge,3)
  l([(27,30-lift),(27,12-lift)],'#95735c')
  l([(26,14-lift),(28,14-lift)],accent,2)
  flick=[0,1,-1,0][f%4]
  p([(25,13-lift),(24,10-lift),(26,7-lift),(26+flick,4-lift),(29,9-lift),(29,12-lift),(27,15-lift)],secondary)
  p([(26,12-lift),(26,9-lift),(27,7-lift),(28,11-lift),(27,13-lift)],'#d8a372')
  d.point((27,11-lift),bone)
 elif kind=='seer':
  lift=[0,2,4,1][f%4] if cast else arm
  yy=25-lift+bob;opening=[0,1,2,1][f%4] if cast else 1
  p([(3,yy-3),(9,yy-4-opening),(15,yy-1),(21,yy-4-opening),(27,yy-2),(25,yy+4),(15,yy+5),(5,yy+3)],edge)
  p([(5,yy-2),(10,yy-2-opening),(14,yy),(14,yy+3),(6,yy+1)],bone)
  p([(16,yy),(21,yy-2-opening),(25,yy-1),(23,yy+2),(16,yy+3)],hi)
  l([(15,yy),(15,yy+4)],accent)
  for x in [7,18]:l([(x,yy),(x+3,yy+1)],mid)
  if cast:
   cy=16-lift;rad=[1,2,3,1][f%4]
   l([(28,cy-rad),(30,cy),(28,cy+rad),(26,cy),(28,cy-rad)],accent)
 else:
  tip=([(27,11),(31,14),(30,25),(28,30)][f%4] if cast else (29,29+arm))
  grip=(23+lean,24+bob)
  l([grip,tip],edge,4);l([grip,tip],light,2)
  l([(grip[0]+1,grip[1]),tip],bone)
  l([(grip[0]-2,grip[1]-2),(grip[0]+2,grip[1]+2)],accent,2)
  r((grip[0]-1,grip[1],grip[0],grip[1]+2),bone)
 return im.resize((64,80),Image.Resampling.NEAREST)
