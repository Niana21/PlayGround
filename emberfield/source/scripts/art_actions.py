"""Bounded2.5MiB original action/telegraph page; no expansion of main atlas."""
from PIL import Image,ImageDraw
import json
from art_creatures import KINDS,creature
from art_actors import ENEMIES,actor
BEHAVIOR={18:0,19:13,20:6,21:5,22:7,23:11,24:8,25:12,26:10,27:9,28:4,29:14,30:6,31:13,32:7,33:15}
IDS=[i for i in range(39) if BEHAVIOR.get(i,i) in [3,5,6,9,11,13,14,15,16,17,34,35,36,37,38]]
assert len(IDS)==24

def pose(kind,f,state):
 from art_core_enemies import KINDS as CORE,enemy
 if kind in CORE:return enemy(kind,f,state)
 if kind in KINDS:return creature(kind,f,state)
 im=actor(kind,f,'idle').resize((32,40),Image.Resampling.NEAREST);d=ImageDraw.Draw(im)
 # Legacy specialist hands draw an actual cast gesture, not an all-body tint.
 y=18-f*2 if state=='windup' else 12+f*3
 d.line((10,23,5,y),fill='#090e1b',width=4);d.line((10,23,5,y),fill='#b8c5b3',width=2)
 d.line((22,23,27,y),fill='#090e1b',width=4);d.line((22,23,27,y),fill='#b8c5b3',width=2)
 if BEHAVIOR.get(ENEMIES.index(kind),ENEMIES.index(kind)) not in [6,11,17]:
  d.polygon([(16,20-f),(20,24),(16,28+f),(12,24)],fill='#a6d5c6')
 return im.resize((64,80),Image.Resampling.NEAREST)

def warning(kind):
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im);c='#ffffff'
 if kind=='charge':
  d.line((2,16,27,16),fill=c,width=2)
  for x in [10,20]:d.line((x-4,8,x+3,16,x-4,24),fill=c,width=2)
 elif kind=='fan':
  d.line((1,16,29,2),fill=c,width=2);d.line((1,16,29,29),fill=c,width=2)
  for y in [8,16,24]:d.line((19,y,27,y),fill=c,width=2);d.point((28,y),fill=c)
 elif kind=='burst':
  d.ellipse((5,5,26,26),outline=c,width=2)
  for box in [(14,0,17,3),(14,28,17,31),(0,14,3,17),(28,14,31,17)]:d.rectangle(box,fill=c)
  for x,y in [(4,4),(25,4),(4,25),(25,25)]:d.rectangle((x,y,x+2,y+2),fill=c)
 else:
  d.line((16,1,30,16,16,30,1,16,16,1),fill=c,width=2)
  d.line((10,12,16,15,22,12,22,22,16,25,10,22,10,12),fill=c,width=2);d.line((16,15,16,24),fill=c)
 return im.resize((64,64),Image.Resampling.NEAREST)

def generate(root):
 out=Image.new('RGBA',(1024,640));rects={};index=0
 def put(key,im):
  nonlocal index
  x=index%16*64;y=index//16*80
  out.alpha_composite(im,(x,y));rects[key]=[x,y,*im.size];index+=1
 for i in IDS:
  for state in ['windup','release']:
   for f in range(2):put(f'enemy_{i}_{state}_{f}',pose(ENEMIES[i],f,state))
 for kind in ['charge','fan','burst','summon']:put('danger_'+kind,warning(kind))
 from art_heroes_v27 import hero,HEROES
 for kind in HEROES:
  for f in range(4):put(f'{kind}_dash_{f}',hero(kind,f,'dash'))
 assert index==112
 from art_hit_feedback import pack
 pack(out,rects)
 from art_resonance import pack as resonance_pack
 resonance_pack(put)
 assert index==128 and len(rects)==133
 out.save(root/'assets/sprites/actions.png');(root/'assets/sprites/actions.json').write_text(json.dumps(rects,indent=2)+'\n')
 return out,rects
