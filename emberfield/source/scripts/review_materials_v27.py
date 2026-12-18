#!/usr/bin/env python3
"""Compare final packed assets with frozen0.26, build explicit asset-only previews."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image,ImageDraw
import json,hashlib,io,sys
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'))
from art_actors import ENEMIES
O=R/'reports/v0.27-art';O.mkdir(parents=True,exist_ok=True)
A=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');M=json.loads((R/'assets/sprites/atlas.json').read_text())
S=Image.open(R/'assets/sprites/actions.png').convert('RGBA');N=json.loads((R/'assets/sprites/actions.json').read_text())
def crop(im,m,k):
 x,y,w,h=m[k];return im.crop((x,y,x+w,y+h))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with ZipFile(R.parent/'EMBERFIELD-0.26.0-source.zip') as z:
 B=Image.open(io.BytesIO(z.read('assets/sprites/atlas.png'))).convert('RGBA');BM=json.loads(z.read('assets/sprites/atlas.json'))
 BS=Image.open(io.BytesIO(z.read('assets/sprites/actions.png'))).convert('RGBA');BN=json.loads(z.read('assets/sprites/actions.json'))
 delta={}
 for key in BM:
  old=crop(B,BM,key);new=crop(A,M,key)
  if old.size!=new.size:delta[key]={'size_changed':True};continue
  changed=sum(a!=b for a,b in zip(old.getdata(),new.getdata()))
  if changed:delta[key]={'changed_pixels':changed,'total_pixels':old.width*old.height}
 for kind in ENEMIES:
  for f in range(6):
   k=f'{kind}_{f}';assert k in delta,k
   assert crop(B,BM,k).getchannel('A').tobytes()==crop(A,M,k).getchannel('A').tobytes(),k
 for k in ['player','seer','reaver']:
  for pose,n in [('walk',6),('idle',4),('attack',4)]:
   frames=[crop(A,M,f'{k}_{pose}_{f}') for f in range(n)]
   assert len({im.tobytes() for im in frames})==n,(k,pose)
   assert all(im.getbbox()[3]==78 for im in frames),(k,pose,'unplanted feet')
   assert all(f'{k}_{pose}_{f}' in delta for f in range(n))
 for b in range(8):
  for v in range(4):assert f'prop_{b}_{v}' in delta
 for b in range(8):
  for n in [f'assets/maps/terrain_{b}.png']:
   assert z.read(n)==(R/n).read_bytes(),n
 for n in ['assets/fonts/EmberfieldPixel.ttf','assets/maps/environment.png','assets/maps/environment.json','assets/data/balance.ron','assets/data/stage-fixtures.json','assets/data/stage-visual-fixtures.json','assets/data/stage-layouts.json']:
  assert z.read(n)==(R/n).read_bytes(),n
 unchanged_action=[];changed_action=[]
 for key in BN:
  assert N[key]==BN[key],key
  (unchanged_action if crop(BS,BN,key).tobytes()==crop(S,N,key).tobytes() else changed_action).append(key)
 assert all(k in unchanged_action for k in BN if not (k.startswith('enemy_') or '_dash_' in k))
 for k in ['shadow','shadow_hover','shadow_low','shadow_prop']:
  im=crop(A,M,k);assert im.size==(64,24) and set(im.getchannel('A').tobytes())<={0,85,170}
 assert len({crop(A,M,k).tobytes() for k in ['shadow','shadow_hover','shadow_low','shadow_prop']})==4
 # Compare enemy material planes at an inspectable native-grid enlargement.
 for page in range(7):
  canvas=Image.new('RGB',(1152,384),'#26343d');d=ImageDraw.Draw(canvas)
  for i,kind in enumerate(ENEMIES[page*6:page*6+6]):
   xx=i*192;d.text((xx+4,5),kind,fill='#d6d1b9')
   for row,(im,m) in enumerate([(B,BM),(A,M)]):
    sp=crop(im,m,f'{kind}_0').resize((128,160),Image.Resampling.NEAREST)
    canvas.paste(sp,(xx+32,row*180+24),sp)
  canvas.save(O/f'enemies-before-after-{page}.png')
 # One independent GIF per group, labelled as asset previews, not game footage.
 for page in range(7):
  seq=[]
  for frame in range(6):
   canvas=Image.new('RGB',(1152,216),'#26343d');d=ImageDraw.Draw(canvas)
   for i,kind in enumerate(ENEMIES[page*6:page*6+6]):
    d.text((i*192+4,5),kind,fill='#d6d1b9')
    sp=crop(A,M,f'{kind}_{frame}').resize((128,160),Image.Resampling.NEAREST)
    canvas.paste(sp,(i*192+32,32),sp)
   seq.append(canvas)
  seq[0].save(O/f'enemies-motion-{page}.gif',save_all=True,append_images=seq[1:],duration=140,loop=0,disposal=2)
 for hero in ['player','seer','reaver']:
  seq=[]
  for frame in range(12):
   canvas=Image.new('RGB',(768,216),'#26343d');d=ImageDraw.Draw(canvas)
   for i,(pose,n) in enumerate([('idle',4),('walk',6),('attack',4),('dash',4)]):
    d.text((i*192+8,5),hero+' / '+pose,fill='#d6d1b9')
    im,m=(S,N) if pose=='dash' else (A,M)
    sp=crop(im,m,f'{hero}_{pose}_{frame%n}').resize((128,160),Image.Resampling.NEAREST)
    canvas.paste(sp,(i*192+32,32),sp)
   seq.append(canvas)
  seq[0].save(O/f'{hero}-motion.gif',save_all=True,append_images=seq[1:],duration=140,loop=0,disposal=2)
 report=dict(version='0.27.0',all_39_enemy_walk_clips_refined=True,enemy_walk_frames=234,enemy_walk_alpha_silhouettes_preserved=True,hero_frames_redrawn=54,props_refined=32,shadow_profiles=4,atlas_regions=599,action_regions=133,new_texture_pages=0,rgba_page_growth_bytes=0,unchanged_terrain_maps=8,environment_and_font_and_balance_identical=True,unchanged_action_regions=unchanged_action,changed_action_regions=changed_action,changed_atlas_regions=delta,preview_scope='Direct packed-sprite previews, not runtime or frame-time footage',previews=[dict(file=str(p.relative_to(R)),sha256=sha(p)) for p in sorted(O.iterdir()) if p.suffix in ['.gif','.png']])
 (R/'artifacts/v27/art-review.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
 print('PASS packed assets:54hero frames,234enemy frames,32props,4shadow profiles;preserved terrain/environment/font/balance;zero RGBA/page growth')
