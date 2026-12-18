"""54 new hero poses on the FINAL36x44 logical canvas; no1.1x anatomy stretch.
Small recessed face, articulated hands, trailing mantle and material fold groups.
Pixel coordinates are the source of truth. Toe contact is independent of head bob.
"""
from PIL import Image,ImageDraw
from art_materials_v30 import export
HEROES=['player','seer','reaver']
PALETTES=[
 ['#111f29','#1c3038','#2c4549','#416160','#6c8580','#99aaa0','#cabda1','#68533f','#a18a60','#9e6660','#364d58'],
 ['#201e30','#302a40','#463b53','#665773','#8b7a91','#b0a2ad','#ccbea4','#67544c','#a99b76','#9a7b89','#42445c'],
 ['#251e2b','#392a3a','#543b4c','#755463','#9c7c83','#bda19c','#cbb69b','#725048','#ae8e70','#a06977','#493e53'],
]
def pose(kind,f,state):
 assert kind in HEROES and state in ['idle','walk','attack','dash']
 ink,deep,shade,mid,light,hi,skin,leather,metal,accent,cool=PALETTES[HEROES.index(kind)]
 im=Image.new('RGBA',(36,44));d=ImageDraw.Draw(im)
 walk=state=='walk';cast=state=='attack';dash=state=='dash'
 stride=[-2,-1,1,2,1,-1][f%6] if walk else [-2,-1,1,2][f%4] if dash else 0
 bob=[0,-1,0,0,-1,0][f%6] if walk else [0,0,-1,0][f%4]
 lean=[-1,-1,1,0][f%4] if cast else [1,2,2,1][f%4] if dash else 0
 drag=[1,0,-1,-1,0,1][f%6] if walk else [0,1,0,-1][f%4]
 if dash:drag=-3;bob=1
 def poly(pts,c):d.polygon(pts,fill=c)
 def line(pts,c,w=1):d.line(pts,fill=c,width=w)
 def box(b,c):d.rectangle(b,fill=c)
 def bp(pts,c):poly([(x+lean,y+bob) for x,y in pts],c)
 def bl(pts,c,w=1):line([(x+lean,y+bob) for x,y in pts],c,w)
 # Far leg/body gap is real negative space, not a bright outline drawn on cloth.
 for x,s,front in [(23,-stride,False),(13,stride,True)]:
  knee=x+s//2;toe=x+s
  poly([(x-2,29),(x+2,29),(knee+2,36),(toe+2,40),(toe+3,42),(toe-3,42),(toe-3,39),(knee-2,35)],ink)
  poly([(x-1,30),(x+1,30),(knee+1,35),(toe+1,39),(toe-2,39),(knee-1,35)],shade if front else deep)
  line([(x-1,31),(knee-1,35),(toe-1,38)],mid if front else shade)
  box((toe-2,39,toe+2,41),leather if front else deep);line([(toe-2,39),(toe+1,39)],light if front else mid)
  line([(toe-1,40),(toe+2,40)],shade);line([(toe-2,42),(toe+3,42)],ink)
 # Mantle is a continuous lit shoulder and folded dark interior, with broken hem.
 bp([(9,16),(23,16),(26,22),(26+drag,30),(28+drag,35),(24+drag,35),(22+drag,37),(18,34),(15,37),(11+drag,35),(6+drag,35),(8,27),(6,22)],ink)
 bp([(10,18),(22,18),(24,23),(24+drag,29),(25+drag,34),(22+drag,34),(19,31),(15,34),(11+drag,33),(8+drag,33),(10,26),(8,22)],deep)
 bp([(10,20),(13,19),(12,25),(11+drag,31),(8+drag,33),(9+drag,28)],shade)
 bp([(11,24),(13,23),(12+drag,30),(11+drag,33),(10+drag,31)],mid)
 bl([(10,26),(11,25),(11,29)],light)
 bp([(20,20),(23,22),(24,28),(23+drag,33),(20+drag,31),(19,27)],shade)
 bl([(21,24),(22,27),(22+drag,31)],mid)
 bl([(10+drag,33),(13+drag,34)],leather);bl([(21+drag,34),(23+drag,34)],leather)
 # Tailored vest: overlap plane, strap, small buckle and rivets.
 bp([(12,16),(20,16),(23,20),(21,28),(12,29),(9,24),(9,20)],ink)
 bp([(12,18),(19,18),(21,21),(19,26),(13,27),(11,23)],shade)
 bp([(12,19),(16,18),(17,22),(15,26),(12,24)],mid)
 bl([(12,19),(15,19)],light);bl([(18,22),(19,25)],deep)
 bl([(11,18),(19,26)],leather,2);bl([(11,18),(18,25)],metal)
 for x,y in [(13,20),(16,23)]:bl([(x,y),(x,y)],hi)
 bp([(12,28),(22,28),(22,30),(12,30)],leather);bp([(16,28),(19,28),(19,30),(16,30)],metal);bl([(17,29),(18,29)],ink)
 # Small asymmetric satchel with lid and a shadow under its fastening.
 bp([(9,26),(13,27),(13,32),(8,32),(8,28)],leather);bl([(9,27),(12,28)],metal);bl([(10,29),(10,30)],deep)
 # Pauldrons: rim -> upper plate -> cool undercut. Distinct material from mantle.
 for pts,c in [([(7,17),(10,15),(14,17),(13,21),(8,22)],ink), ([(8,17),(10,16),(13,18),(12,20),(8,20)],mid), ([(21,17),(24,16),(27,19),(25,22),(21,21)],ink), ([(22,18),(24,17),(26,19),(24,20)],shade)]:bp(pts,c)
 bl([(8,17),(10,16),(12,17)],hi);bl([(8,21),(11,21)],cool);bl([(22,18),(24,17)],light)
 # Hood/head, smaller than0.29; face is only5x6, NOT a white mask/beak.
 if kind=='seer':
  bp([(7,11),(11,9),(15,3),(18,2),(19,7),(23,10),(28,12),(26,14),(8,14),(5,13)],ink)
  bp([(10,11),(14,8),(16,5),(17,4),(18,9),(22,11)],shade)
  bl([(13,9),(16,5),(17,4)],light);bl([(8,12),(15,13),(25,12)],metal)
  fy=14
 else:
  bp([(9,13),(11,8),(15,6),(20,6),(24,10),(25,16),(22,20),(11,19),(8,16)],ink)
  bp([(10,13),(12,9),(16,7),(20,8),(17,10),(14,12),(13,17),(11,17)],shade)
  bl([(12,10),(15,8),(18,8)],light);bl([(10,14),(10,16)],mid)
  bp([(21,10),(23,13),(23,17),(21,18),(20,15)],deep)
  fy=12
 bp([(14,fy),(20,fy),(21,fy+3),(20,fy+6),(17,fy+7),(14,fy+5),(13,fy+2)],ink)
 bp([(15,fy+1),(18,fy+1),(19,fy+3),(18,fy+5),(16,fy+5),(14,fy+3)],leather)
 bp([(15,fy+1),(17,fy+1),(17,fy+2),(15,fy+2),(15,fy+3),(14,fy+2)],skin)
 bl([(18,fy+3),(18,fy+4)],metal);bl([(15,fy+3),(15,fy+3)],ink);bl([(19,fy+2),(19,fy+2)],ink)
 bl([(16,fy+6),(18,fy+6)],mid)
 if kind=='reaver':
  bp([(13,19),(9,18),(4+drag,20),(3,18),(2,22),(7,23),(14,21)],deep)
  bp([(12,19),(9,19),(5+drag,21),(3,20),(4,22),(9,22)],accent)
  bl([(13,19),(18,20),(22,19)],accent,2);bl([(14,20),(17,21)],hi)
 elif kind=='player':bl([(12,21),(12,24)],metal);bl([(11,22),(13,22)],metal)
 else:bl([(14,25),(16,26),(18,25)],metal)
 # Counter-swing glove; independent equipment has anticipation/release/recovery.
 arm=stride//2 if walk else [0,0,1,0][f%4]
 bp([(8,22),(10,22),(11+arm,27),(8+arm,28),(7,25)],deep);bl([(8,23),(9+arm,26)],mid)
 bp([(8+arm,27),(10+arm,27),(11+arm,29),(8+arm,29)],leather);bl([(8+arm,27),(9+arm,27)],skin)
 if kind=='player':
  lift=[0,3,5,1][f%4] if cast else arm;sx=[29,28,31,30][f%4] if cast else 30
  line([(24+lean,23+bob),(sx-2,27-lift)],ink,3);line([(24+lean,23+bob),(sx-2,26-lift)],mid)
  box((sx-2,26-lift,sx,28-lift),leather);d.point((sx-2,26-lift),fill=metal)
  line([(sx,34-lift),(sx,14-lift)],ink,3);line([(sx,33-lift),(sx,15-lift)],leather)
  line([(sx-1,17-lift),(sx+1,17-lift)],metal)
  poly([(sx-2,15-lift),(sx-3,11-lift),(sx-1,9-lift),(sx+[0,1,0,-1][f%4],7-lift),(sx+2,11-lift),(sx+2,15-lift),(sx,17-lift)],accent)
  poly([(sx-1,14-lift),(sx-1,12-lift),(sx,10-lift),(sx+1,13-lift),(sx,15-lift)],'#d09a68');d.point((sx,13-lift),fill='#dfc39a')
 elif kind=='seer':
  lift=[0,2,5,1][f%4] if cast else 0;yy=28-lift+bob
  # Perspective book with separate fore-edge, spine and typeset strokes.
  poly([(8,yy-3),(16,yy-1),(23,yy-3),(25,yy+3),(17,yy+6),(8,yy+3)],ink)
  poly([(9,yy-2),(16,yy),(16,yy+4),(9,yy+2)],'#a99c7b');poly([(17,yy),(23,yy-2),(24,yy+2),(17,yy+4)],skin)
  line([(16,yy),(16,yy+4)],leather);line([(10,yy),(13,yy+1)],'#6b6a64');line([(19,yy+1),(22,yy)],'#7e786b')
  if cast:
   xx,sy=[(26,19),(27,14),(29,11),(27,17)][f%4];line([(23+lean,23+bob),(xx-1,sy+3)],shade,2);box((xx-1,sy+1,xx+1,sy+2),metal);d.point((xx,sy-1),fill=hi)
 else:
  tx,ty=[(29,30),(28,22),(31,18),(29,27)][f%4] if cast else (29+arm,30)
  line([(24+lean,23+bob),(tx-2,ty-2)],shade,3);box((tx-2,ty-2,tx,ty),leather)
  line([(tx-2,ty+1),(tx+1,ty-2)],metal);poly([(tx,ty-2),(tx+2,ty-8),(tx+4,ty-10),(tx+3,ty-4)],cool);line([(tx+1,ty-3),(tx+3,ty-8)],hi)
 return export(im)

def shadow(state,f):
 im=Image.new('RGBA',(32,12));d=ImageDraw.Draw(im)
 for y,x0,x1 in [(4,9,20),(5,8,21),(6,10,23),(7,13,25),(8,17,26),(9,21,25)]:d.line((x0,y,x1,y),fill=(18,24,32,85))
 s=[-2,-1,1,2,1,-1][f] if state=='walk' else [-2,-1,1,2][f] if state=='dash' else 0
 for x in [11+s,21-s]:d.rectangle((x-2,4,x+2,5),fill=(12,18,26,170))
 return export(im)
