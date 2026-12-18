"""0.20: remaining ten regional wave actors + all eight district bosses.
Preserve individual anatomy and collision footprints; refine material planes,
articulation and deliberately moving secondary elements, not a palette-only pass.
Callbacks work on the authored32x40 grid; no imported artwork or random dithering.
"""
import math
PALETTES={
 'rime_moth':('#233549','#536e86','#99b6c3','#d0d8cf'),
 'ice_hunter':('#263647','#586b80','#a0b7bf','#d1d6c8'),
 'mire_pod':('#382b3f','#745264','#ad8393','#d4b3a7'),
 'blood_leech':('#35293b','#755363','#ae8494','#d3b5a9'),
 'reef_ray':('#213b45','#497882','#8faaa8','#c9d4bd'),
 'tide_stalker':('#273b48','#527781','#96b5b2','#d0d2b9'),
 'cinder_hound':('#3a2b35','#78534f','#b88769','#d5bd96'),
 'ash_bloom':('#392c3b','#79565a','#b88c73','#d8c2a4'),
 'spark_wraith':('#282f46','#606889','#a09db8','#d4d1b8'),
 'coil_acolyte':('#293143','#5a6682','#a0a8bc','#d1d2b8'),
 'warden':('#283b34','#5c7760','#9baa83','#d2ccb0'),
 'glass_matriarch':('#38343e','#807065','#bfa78e','#c7d1bd'),
 'siren':('#29374b','#607f96','#a6bfcb','#d4dbcd'),
 'mire_heart':('#3b2c40','#805c71','#b58d9f','#d8bdaf'),
 'ossuary_king':('#302e3f','#716b7b','#aca298','#d5c8ae'),
 'tide_leviathan':('#243c48','#507b85','#98b6b2','#cfd6bd'),
 'regent':('#3b2c38','#80594f','#bf8f6c','#ddc8a3'),
 'storm_archon':('#2b3049','#626b8c','#aaaac2','#d6d4bc'),
}
def details(kind,f,pose,p,l,r):
 dark,mid,hi,ac=PALETTES[kind]
 step=[-2,-1,1,2,1,-1][f%6]
 wind=pose=='windup';active=pose in ['release','dash']
 if kind=='rime_moth':
  spread=3 if wind else [0,2,4,2,0,-1][f%6]
  for sg in [-1,1]:
   l([(16+sg*3,17),(16+sg*8,12),(16+sg*(10+spread//2),10)],ac)
   l([(16+sg*7,14),(16+sg*10,19),(16+sg*8,22)],dark)
   p([(16+sg*9,17),(16+sg*11,19),(16+sg*9,21),(16+sg*8,19)],hi)
  l([(15,16),(15,23)],mid);l([(16,27),(16+step//2,30)],ac)
 elif kind=='ice_hunter':
  p([(17,11),(21,14),(20,19),(18,18)],mid)
  l([(11,12),(14,11),(16,13)],ac);l([(13,23),(17,25),(20,23)],dark)
  for x in [10,20]:l([(x,28),(x+step//2,31)],hi,2)
  tip=6-f%2*2 if wind else 10
  l([(26,tip+7),(26,30)],dark);l([(27,tip+2),(28,tip+5)],ac)
  r((24,29,26,30),mid)
 elif kind in ['mire_pod','mire_heart']:
  boss=kind=='mire_heart'
  for x,y in [(8,15),(23,15),(11,25),(22,24)]:
   p([(x,y),(x+2,y-1),(x+3,y+2),(x+1,y+3)],mid)
   r((x,y,x+1,y),hi)
  l([(9,27),(14,29),(21,27)],dark)
  l([(16,28),(14+step,33),(11+step,35)],hi)
  l([(20,29),(23-step,33),(26-step,34)],mid)
  if boss:
   p([(17,14),(20,17),(17,21),(15,18)],hi)
   l([(6,10),(8,8),(9,11)],ac);l([(24,9),(26,7)],ac)
   l([(15,6),(15+step//2,4)],hi)
 elif kind=='blood_leech':
  for n in range(5):
   x=15+round(math.sin(f*.7+n*.7)*4);y=32-n*3
   l([(x-2,y-1),(x,y-2),(x+2,y)],hi)
   l([(x+2,y+1),(x+3,y+2)],dark)
  l([(12,11),(15,10),(19,11)],ac);l([(13,19),(17,21),(21,18)],dark)
  r((23,15,24,16),mid)
 elif kind=='reef_ray':
  flap=[0,2,3,1,-1,-2][f%6]
  for sg in [-1,1]:
   l([(16+sg*3,18),(16+sg*9,16),(16+sg*12,13+flap//2)],ac)
   l([(16+sg*5,20),(16+sg*8,23),(16+sg*10,21)],dark)
  l([(15,14),(15,20)],hi)
  l([(16,27),(17+step//2,31),(16+step,34)],mid)
 elif kind=='tide_stalker':
  p([(16,16),(21,18),(21,22),(17,24),(13,22)],dark)
  l([(11,19),(14,17),(17,18)],ac);l([(12,25),(18,26),(21,24)],hi)
  y=9-f%2*2 if wind else 15+step
  for sg in [-1,1]:
   l([(16+sg*10,y+2),(16+sg*12,y),(16+sg*13,y+2)],hi)
   r((16+sg*10,y+5,17+sg*10,y+6),ac)
 elif kind=='cinder_hound':
  crouch=2+f%2 if wind else 0
  p([(9,21+crouch),(17,21+crouch),(20,24+crouch),(12,25+crouch)],dark)
  l([(7,20+crouch),(11,18+crouch),(17,19+crouch)],hi)
  for x in [9,16,21]:l([(x,23+crouch),(x+1,21+crouch)],ac)
  l([(23,17+crouch),(25,16+crouch),(27,19+crouch)],mid)
  l([(2,14),(3+f%2,11),(4+f%2,12)],ac)
 elif kind=='ash_bloom':
  rad=7-f%2 if wind else 12+step
  for n in range(6):
   a=n*math.tau/6;x=16+round(math.cos(a)*rad);y=18+round(math.sin(a)*rad)
   l([(16,20),(x,y-3)],mid)
   l([(x,y-4),(x+1,y-2)],ac)
  l([(15,26),(15,32),(12+step//2,34)],dark)
  p([(15,16),(18,15),(20,19),(18,21),(15,20)],hi)
 elif kind=='spark_wraith':
  p([(14,20),(17,22),(20,19),(18,25),(16,28),(14,25)],dark)
  l([(12,13),(15,11),(17,12)],ac)
  l([(10,26),(12,29),(15+step//2,31)],hi)
  y=[12,14,16,18,16,14][f%6]
  l([(25,y),(27,y+2),(26,y+4)],mid)
 elif kind=='coil_acolyte':
  for y,w in [(12,7),(18,10),(24,11),(30,8)]:
   l([(17-w,y+2),(16+w,y+2)],dark)
   r((16-w,y,17-w,y+1),ac)
  x=16+[-2,-1,1,2,1,-1][f%6]
  l([(x,17),(x,21)],hi)
  l([(7,32),(6,34),(9,35)],mid);l([(25,32),(26,34),(23,35)],hi)
 elif kind=='warden':
  # Separate bark beams, joints, hanging seed pod and moss antler tips.
  p([(18,16),(21,18),(22,24),(19,28),(18,24)],dark)
  for x in [12,17,21]:l([(x,19),(x-1,23)],ac)
  l([(12,27),(15,29),(18,28)],dark)
  l([(8,20),(5,24),(6+step//2,28)],hi,2)
  p([(5+step//2,27),(7+step//2,28),(6+step//2,31),(4+step//2,29)],mid)
  for x in [3,26]:r((x,4,x+1,5),mid)
  l([(13,8),(15,9)],hi)
 elif kind=='glass_matriarch':
  p([(18,18),(21,21),(20,28),(17,30)],dark)
  l([(10,17),(12,16),(14,18),(13,22)],ac)
  l([(9,25),(11,29),(14,30)],hi)
  l([(16,18),(16,27)],mid)
  l([(27,12),(27,19),(28,21)],dark)
  l([(23,6),(24+f%2,5),(25+f%2,7)],ac)
 elif kind=='siren':
  for sg in [-1,1]:
   l([(16+sg*6,18),(16+sg*10,17),(16+sg*12,20+step//2)],mid)
   l([(16+sg*9,22),(16+sg*10,24+step//2)],ac)
  p([(15,20),(17,18),(18,23),(17,28),(15,30)],dark)
  l([(14,24),(14,29),(16+step//2,32)],hi)
  l([(14,8),(16,7),(19,10)],hi)
 elif kind=='ossuary_king':
  # Throne border has inset joints, worn ivory and an articulated hanging seal.
  for x in [7,24]:
   for y in [12,18,25]:r((x,y,x+1,y+1),ac)
  l([(9,29),(24,29)],dark)
  l([(13,21),(17,23),(20,21)],hi)
  x=16+step//2
  p([(x,24),(x+2,27),(x,29),(x-2,27)],mid)
  l([(12,4),(14,6)],ac);l([(20,6),(23,4)],ac)
 elif kind=='tide_leviathan':
  for n in range(4):
   y=29-n*3;x=16+round(math.sin(f*.7+n*.9)*3)
   l([(x-4,y-1),(x,y),(x+4,y-1)],hi)
   l([(x+5,y),(x+6,y+1)],dark)
  l([(11,13),(14,12),(16,13)],ac)
  l([(20,12),(22,14)],mid)
  l([(14,29),(13+step,33)],dark)
 elif kind=='regent':
  for x in [10,16,22]:
   l([(x,21),(x,25)],dark)
   r((x,20,x+1,20),ac)
  l([(11,29),(16,31),(21,29)],hi)
  hy=11-f%2*2 if wind else 18+step
  p([(25,hy+1),(29,hy+1),(30,hy+3),(25,hy+3)],dark)
  l([(24,hy),(29,hy)],ac)
  l([(13,8),(15,7),(17,9)],mid)
 elif kind=='storm_archon':
  for y in [14,20,26]:l([(13,y+1),(19,y+1)],dark)
  l([(12,13),(15,10),(18,12)],hi)
  x=16+[-2,-1,1,2,1,-1][f%6]
  l([(x,17),(x,22)],ac)
  for sg in [-1,1]:
   y=12+step
   l([(16+sg*9,y),(16+sg*11,y-1)],ac)
  l([(16,32),(15+step//2,35)],mid)
