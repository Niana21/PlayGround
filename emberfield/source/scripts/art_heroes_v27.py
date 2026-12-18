"""0.27: articulated cloth, layered materials and consistent upper-left key light.
Authored on 32x40; six-step gait, breathing, anticipation/release/recovery and dash.
No rotations, blur, noise, whole-sprite recolour or floating feet.
"""
from PIL import Image, ImageDraw
HEROES=['player','seer','reaver']
PALETTES=[
 ['#14232b','#233c43','#36545a','#557273','#81958c','#b3beb0','#d4c7a9','#8c6d51','#b29165','#8b5656','#50696d'],
 ['#231f32','#383147','#51465f','#75647e','#9c8b9e','#c0b2b9','#d9cbb0','#706b69','#a1ae98','#8b718b','#5a6d7c'],
 ['#291f2c','#40303f','#604455','#81616e','#a5878c','#c4aba5','#d8c7ac','#81605e','#b38b77','#a57380','#5c5264'],
]
def hero(kind,f,pose):
 assert kind in HEROES and pose in ['walk','idle','attack','dash']
 edge,deep,shade,mid,light,hi,bone,leather,metal,accent,cool=PALETTES[HEROES.index(kind)]
 im=Image.new('RGBA',(32,40));d=ImageDraw.Draw(im)
 walk=pose=='walk';cast=pose=='attack';dash=pose=='dash'
 stride=[-2,-1,1,2,1,-1][f%6] if walk else 0
 bob=([0,-1,0,0,-1,0][f%6] if walk else [0,0,-1,0][f%4])
 lean=[-1,-1,1,0][f%4] if cast else [1,2,2,1][f%4] if dash else 0
 if dash:bob=1;stride=[-2,-1,1,2][f%4]
 drag=([1,0,-1,-1,0,1][f%6] if walk else [0,1,0,-1][f%4])
 if dash:drag=-3
 def p(pts,c):d.polygon(pts,fill=c)
 def l(pts,c,w=1):d.line(pts,fill=c,width=w)
 def r(box,c):d.rectangle(box,fill=c)
 def bp(pts,c):p([(x+lean,y+bob) for x,y in pts],c)
 def bl(pts,c,w=1):l([(x+lean,y+bob) for x,y in pts],c,w)
 # Far boot precedes cloak; planted sole is independent of breathing and head bob.
 for x,s,front in [(20,-stride,False),(11,stride,True)]:
  knee=x+s//2;toe=x+s
  p([(x-2,27),(x+3,27),(knee+3,33),(toe+3,37),(toe-3,37),(knee-2,33)],edge)
  l([(x,29),(knee,33),(toe,35)],shade if not front else mid,2)
  r((toe-2,35,toe+3,37),deep);l([(toe-1,35),(toe+2,35)],light if front else shade)
  l([(toe-2,38),(toe+3,38)],edge)
 # Separate back mantle, interior opening and asymmetrical delayed panels.
 bp([(7,16),(22,16),(24,24),(25+drag,31),(22+drag,34),(18,32),(15,35),(9+drag,34),(4+drag,30)],edge)
 bp([(8,18),(20,18),(22,25),(23+drag,30),(21+drag,31),(18,29),(15,32),(10+drag,31),(6+drag,29)],deep)
 bp([(8,20),(11,19),(11,25),(9+drag,30),(6+drag,29)],shade)
 bp([(10,23),(12,23),(11+drag,30),(10+drag,32),(8+drag,31)],mid)
 bp([(19,21),(21,21),(22,26),(22+drag,30),(20+drag,29)],shade)
 bl([(8+drag,30),(11+drag,31)],leather)
 bl([(20+drag,30),(22+drag,31)],leather)
 # Torso is three material planes, not a flat bright rectangle.
 bp([(10,16),(20,16),(23,20),(21,27),(12,28),(8,22)],edge)
 bp([(11,18),(18,18),(20,21),(19,25),(13,26),(10,22)],shade)
 bp([(11,18),(15,18),(16,22),(14,25),(12,24)],mid)
 bl([(11,19),(14,19)],light)
 bp([(18,19),(21,21),(20,25),(18,25)],deep)
 bl([(10,18),(18,25)],leather,2)
 bl([(10,18),(17,24)],metal)
 bp([(11,26),(21,26),(21,28),(11,28)],leather)
 bp([(16,26),(18,26),(18,28),(16,28)],metal)
 bl([(17,27),(17,27)],bone)
 # Pauldrons have a lit bevel and cool underside; no random specular speckles.
 bp([(6,17),(9,15),(13,17),(12,21),(7,21)],edge)
 bp([(7,17),(9,16),(12,18),(11,20),(7,19)],mid)
 bl([(7,17),(9,16),(11,17)],hi)
 bl([(7,20),(11,21)],deep)
 bp([(20,17),(23,16),(25,19),(23,22),(20,21)],edge)
 bp([(21,18),(23,17),(24,19),(22,20)],shade)
 bl([(21,18),(23,17)],light)
 # Hood crown and sunken face: value hierarchy draws attention to the face.
 if kind=='seer':
  bp([(4,12),(9,9),(13,3),(16,1),(19,5),(22,10),(27,12),(26,15),(7,15)],edge)
  bp([(7,11),(11,9),(14,4),(16,3),(17,7),(21,11)],shade)
  bl([(11,9),(14,5),(15,4)],light)
  bl([(6,13),(14,14),(24,13)],metal)
  face_y=14
 else:
  bp([(6,15),(8,9),(12,5),(17,4),(22,8),(24,15),(22,19),(9,19)],edge)
  bp([(8,14),(10,9),(14,6),(17,6),(13,11),(12,17),(9,17)],shade)
  bl([(10,10),(13,7),(16,6)],light)
  bp([(20,9),(22,12),(22,16),(20,17),(19,13)],deep)
  face_y=11
 fy=face_y
 bp([(12,fy-1),(20,fy-1),(21,fy+5),(18,fy+9),(13,fy+7),(11,fy+3)],edge)
 bp([(13,fy),(18,fy),(19,fy+2),(19,fy+5),(17,fy+7),(13,fy+5)],bone)
 bp([(18,fy+1),(20,fy+2),(19,fy+6),(17,fy+7),(17,fy+5)],hi)
 bl([(13,fy+2),(14,fy+2)],deep)
 bl([(17,fy+2),(18,fy+2)],deep)
 bl([(15,fy+3),(15,fy+5)],leather)
 bl([(14,fy+6),(16,fy+6)],mid)
 # A moving scarf has its own delayed silhouette rather than translating the body.
 if kind=='reaver':
  bp([(12,19),(7,18),(4+drag,19),(1,18),(2,22),(7,23),(13,21)],deep)
  bp([(11,19),(7,19),(4+drag,20),(2,19),(3,21),(8,22)],accent)
  bl([(11,19),(17,20),(21,19)],accent,2)
 elif kind=='player':
  bl([(9,22),(9,25)],metal);bl([(8,23),(10,23)],metal)
 else:
  bl([(11,24),(13,25),(15,24)],metal)
 # Left glove and elbow counter-swing. Right hand follows authored equipment arcs.
 arm=stride//2 if walk else [0,0,1,0][f%4]
 bp([(7,21),(10,22),(10+arm,26),(7+arm,26),(6,24)],deep)
 bl([(7,22),(8,24)],mid)
 bp([(7+arm,25),(10+arm,25),(10+arm,27),(7+arm,27)],leather)
 if kind=='player':
  lift=[0,3,5,1][f%4] if cast else arm
  sx=[26,25,28,27][f%4] if cast else 27
  l([(23+lean,22+bob),(sx-1,25-lift)],edge,4)
  l([(23+lean,22+bob),(sx-1,24-lift)],mid,2)
  r((sx-2,24-lift,sx,26-lift),leather)
  l([(sx,32-lift),(sx,11-lift)],edge,3)
  l([(sx,31-lift),(sx,12-lift)],leather)
  l([(sx-1,16-lift),(sx+1,16-lift)],metal)
  flick=[0,1,0,-1][f%4]
  p([(sx-2,13-lift),(sx-3,10-lift),(sx-1,7-lift),(sx+flick,5-lift),(sx+2,10-lift),(sx+2,13-lift),(sx,15-lift)],accent)
  p([(sx-1,12-lift),(sx-1,10-lift),(sx,8-lift),(sx+1,11-lift),(sx,13-lift)],'#c49b70')
  d.point((sx,11-lift),fill=bone)
 elif kind=='seer':
  lift=[0,2,4,1][f%4] if cast else 0
  yy=27-lift+bob;open_by=[0,1,2,1][f%4] if cast else 1
  p([(3,yy-4),(10,yy-5-open_by),(15,yy-2),(22,yy-5-open_by),(28,yy-3),(26,yy+3),(15,yy+5),(4,yy+2)],edge)
  p([(5,yy-3),(10,yy-3-open_by),(14,yy-1),(14,yy+2),(6,yy)],bone)
  p([(16,yy-1),(22,yy-3-open_by),(26,yy-2),(24,yy+1),(16,yy+3)],hi)
  l([(15,yy-1),(15,yy+4)],leather)
  for x in [7,18]:l([(x,yy-1),(x+3,yy)],shade)
  l([(6,yy+2),(13,yy+4)],metal)
  if cast:
   cy=15-lift;rad=[1,2,2,1][f%4]
   l([(27,cy-rad),(29,cy),(27,cy+rad),(25,cy),(27,cy-rad)],accent)
 else:
  # Anticipation high-left, release forward/down, recovery back to guard.
  tip=[(21,8),(28,6),(30,25),(28,30)][f%4] if cast else (29,29+arm)
  grip=[(22,22),(24,21),(24,25),(23,25)][f%4] if cast else (23+lean,24+bob)
  l([(22+lean,22+bob),grip],edge,4);l([(22+lean,22+bob),grip],mid,2)
  l([grip,tip],edge,4);l([grip,tip],light,2)
  l([(grip[0]+1,grip[1]),tip],bone)
  l([(grip[0]-2,grip[1]-2),(grip[0]+2,grip[1]+2)],metal,2)
  r((grip[0]-1,grip[1],grip[0],grip[1]+2),leather)
 return im.resize((64,80),Image.Resampling.NEAREST)
