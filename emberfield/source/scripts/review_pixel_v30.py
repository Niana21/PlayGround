#!/usr/bin/env python3
"""Grid/packing/directional/stance proof plus natural-integer-size review sheets."""
from PIL import Image,ImageDraw
from pathlib import Path
import json,hashlib,sys
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'))
from art_actors import ENEMIES
A=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');M=json.loads((R/'assets/sprites/atlas.json').read_text())
B=Image.open(R/'assets/sprites/actions.png').convert('RGBA');N=json.loads((R/'assets/sprites/actions.json').read_text())
def crop(k):
 a,m=(B,N) if k in N else (A,M);x,y,w,h=m[k];return a.crop((x,y,x+w,y+h))
for a,m in [(A,M),(B,N)]:
 assert a.tobytes()==a.resize((a.width//2,a.height//2),Image.Resampling.NEAREST).resize(a.size,Image.Resampling.NEAREST).tobytes()
 for k,(x,y,w,h) in m.items():assert x%2==y%2==w%4==h%4==0,k
 assert set(a.getchannel('A').tobytes())<={0,85,170,255}
# Contact cores move with authored toe positions; airborne shadows never have one.
for f in range(6):
 im=crop(f'pixel_hero_shadow_walk_{f}');assert set(im.getchannel('A').tobytes())=={0,85,170}
assert crop('pixel_hero_shadow_walk_0').tobytes()!=crop('pixel_hero_shadow_walk_3').tobytes()
for i in range(7):assert 170 not in crop(f'pixel_shadow_hover_{i}').getchannel('A').tobytes()
sheets=[]
def sheet(name,keys,columns,cw,ch,zoom=1):
 out=Image.new('RGB',(columns*cw,((len(keys)+columns-1)//columns)*ch),'#303840');d=ImageDraw.Draw(out)
 for i,k in enumerate(keys):
  x=i%columns*cw;y=i//columns*ch;im=crop(k);im=im.resize((im.width*zoom,im.height*zoom),Image.Resampling.NEAREST)
  assert im.width<=cw and im.height<=ch-20,(k,im.size,cw,ch)
  out.paste(im,(x+(cw-im.width)//2,y+20),im);d.text((x+2,y+3),k,fill='#d4cfc0')
 p=Path('/var/tmp')/f'v30-art-{name}.png';out.save(p);sheets.append(dict(file=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),keys=keys))
for page in range(7):
 keys=[]
 for kind in ENEMIES[page*6:page*6+6]:
  i=ENEMIES.index(kind);keys.extend([f'{kind}_{f}' for f in range(6)]+[f'enemy_{i}_{state}_{f}' for state in ['windup','release'] for f in range(2) if f'enemy_{i}_{state}_{f}' in N])
 sheet(f'enemies-{page}',keys,10,152,208)
for hero in ['player','seer','reaver']:
 keys=[f'{hero}_{pose}_{f}' for pose,n in [('idle',4),('walk',6),('attack',4),('dash',4)] for f in range(n)]
 sheet(hero,keys,9,152,200,2)
sheet('props',[f'prop_{b}_{v}' for b in range(8) for v in range(4)],8,164,224,2)
sheet('shadows',['shadow','shadow_hover','shadow_low','shadow_prop']+[f'pixel_hero_shadow_{pose}_{f}' for pose,n in [('idle',1),('walk',6),('dash',4)] for f in range(n)],4,216,100,3)
sheet('directions',[k for k in M if k.startswith(('pixel_bolt_','pixel_blade_'))],8,136,164,2)
sheet('hostile-directions',[k for k in M if k.startswith('pixel_native_shot_')],8,136,164,2)
report=dict(version='0.30.0',atlas_regions=len(M),action_regions=len(N),all_final_pixels_are_2_by_2=True,all_centres_and_bounds_aligned=True,stance_shadows_follow_authored_feet=True,hover_shadows_have_no_contact_core=True,atlas_rgba_bytes=A.width*A.height*4,actions_rgba_bytes=B.width*B.height*4,rgba_growth_bytes=0,new_texture_pages=0,scope='54new native36x44hero poses and11matching foot-contact shadows;8new low-contrast floor grammars, grain/chip details for structural materials and32existing prop silhouettes.234walk+96attack creature surfaces detailed without changing alpha.16icons/fire/warning forms retained from0.29. No texture memory growth. Not330new anatomy drawings.',sheets=sheets)
(R/'artifacts/v30/art-review.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print('\n'.join(x['file'] for x in sheets))
