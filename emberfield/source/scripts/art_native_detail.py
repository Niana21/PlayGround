"""0.19 second QA pass: material and articulation work on six actual wave species.
Retains individually authored regional anatomy; not replaced by legacy/core clones.
"""
PALETTES={
 'briarling':('#223a35','#4d705b','#8aa078','#c4c6a1'),
 'spore_archer':('#2b3937','#617866','#9ca383','#ccc4a5'),
 'glass_scarab':('#36353c','#7c6d61','#b9a188','#b8c8bd'),
 'dune_oracle':('#34333d','#7c6b67','#baa28b','#c4c8b0'),
 'ossuary_guard':('#2d2e3c','#686572','#a39b96','#cfc4ac'),
 'grave_scribe':('#302e40','#64637c','#a19ba9','#d0c3af'),
}
def details(kind,f,pose,p,l,r):
 dark,mid,hi,ac=PALETTES[kind]
 walk=pose=='walk';step=[-2,-1,1,2,1,-1][f%6] if walk else (-1 if f%2==0 else 1)
 wind=pose=='windup';release=pose in ['release','dash']
 if kind=='briarling':
  # Carved bark planes, asymmetric root fingers, moss gathers on the light side.
  p([(17,9),(21,12),(22,22),(19,27),(17,22)],dark)
  l([(12,12),(10,18),(12,23)],hi);l([(14,18),(16,21),(14,26)],dark)
  r((10,13,11,14),ac);r((11,24,12,25),mid)
  l([(9,18),(5,23+step//2),(3,22+step//2)],dark,3)
  l([(9,18),(6,22+step//2),(3,22+step//2)],mid)
  l([(23,19),(27,24-step//2),(29,22-step//2)],hi)
  l([(10,31),(7+step,35),(4+step,35)],mid)
  l([(20,30),(23-step,35),(26-step,34)],dark)
 elif kind=='spore_archer':
  # Cap underside ribs and a broad lit lip; cloth has real planes, no dithering.
  l([(7,17),(13,18),(25,17)],ac)
  for x in [9,14,20,24]:l([(x,18),(x-1,20)],dark)
  r((10,11,11,12),hi);r((17,8,19,9),hi);r((23,13,24,14),ac)
  p([(16,24),(20,22),(21,28),(17,29)],dark)
  l([(11,25),(12,28),(14,29)],hi)
  if wind:l([(18-f%2*2,26),(19-f%2*2,28)],ac)
  if release:l([(27,26),(30,26)],hi)
 elif kind=='glass_scarab':
  # Inlaid translucent facets, amber joints, a cracked edge instead of a flat shell.
  p([(18,18),(21,22),(20,26),(18,29)],dark)
  l([(10,17),(12,16),(14,18),(13,22)],ac)
  l([(10,27),(13,29),(14,27)],hi)
  l([(20,17),(22,20),(21,22)],hi)
  l([(16,19),(16,23),(17,25),(16,29)],ac)
  for x,y in [(7,22),(23,22),(9,29),(22,28)]:r((x,y,x+1,y+1),mid)
  if wind:l([(5,14-f%2),(4,17-f%2)],ac)
 elif kind=='dune_oracle':
  # Ceramic glazing, narrow neck and falling sand; six restrained discrete phases.
  l([(10,12),(13,11),(14,14)],ac);l([(21,13),(20,17)],dark,2)
  p([(13,28),(16,25),(19,28),(20,31),(12,31)],mid)
  sand=1+f%3
  l([(16,19),(16,21+sand)],hi)
  l([(13,31),(19,31)],ac);l([(10,33),(22,33)],dark)
  grain_x=14+[-1,0,1,2,1,0][f%6]
  r((grain_x,29,grain_x,29),ac)
  for x in [8,24]:r((x,16,x+1,18),ac)
  if wind:r((15,18-f%2,16,19-f%2),ac)
 elif kind=='ossuary_guard':
  # Shield has thickness, chipped ivory inlay and a jointed stone lower leg.
  p([(9,21),(10,21),(11,27),(8,31),(7,30)],dark)
  l([(5,21),(7,20),(9,22)],hi);l([(6,24),(9,25)],ac)
  l([(8,22),(8,28)],ac);r((5,28,6,29),hi)
  l([(13,18),(14,21),(13,24),(15,26)],dark)
  l([(18,18),(21,19)],ac)
  for x,off in [(10,step),(20,-step)]:
   r((x,30+off,x+2,31+off),mid);l([(x,34+off),(x+2,34+off)],ac)
  l([(26,12),(27,15),(27,23)],dark)
 elif kind=='grave_scribe':
  # Old separate book animation retained; add spine, layered pages and loose ribbon.
  by=19-f%2*2 if wind else 24+f%2 if release else 22
  l([(4,by+3),(8,by+3),(12,by+5)],hi)
  l([(19,by+4),(24,by+2),(27,by+2)],ac)
  l([(16,by+2),(16,by+8)],mid)
  ribbon=[0,1,2,1,-1,-2][f%6]
  l([(17,by+7),(19,by+10),(21+ribbon,by+10)],ac)
  l([(11,17),(10,22),(9,28)],hi)
  l([(22,19),(23,25),(24,31)],dark)
  r((18,9,19,10),hi)
