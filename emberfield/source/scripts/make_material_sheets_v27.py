#!/usr/bin/env python3
from pathlib import Path
from PIL import Image,ImageDraw
import hashlib,json,sys
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'scripts'))
from art_actors import ENEMIES
A=Image.open(R/'assets/sprites/atlas.png');M=json.loads((R/'assets/sprites/atlas.json').read_text())
S=Image.open(R/'assets/sprites/actions.png');N=json.loads((R/'assets/sprites/actions.json').read_text())
def sp(key):
 a,m=(S,N) if key in N else (A,M);x,y,w,h=m[key];return a.crop((x,y,x+w,y+h)).resize((96,120),Image.Resampling.NEAREST)
def paste(im,key,x,y):
 piece=sp(key);im.paste(piece,(x,y),piece)
sheets=[]
for page in range(7):
 names=ENEMIES[page*6:page*6+6];out=Image.new('RGB',(1120,len(names)*152),'#26343d');d=ImageDraw.Draw(out);keys=[]
 for row,kind in enumerate(names):
  idx=ENEMIES.index(kind);d.text((3,row*152+4),kind+'  walk0..5 / windup0..1 / release0..1',fill='#d6d1b9')
  kk=[f'{kind}_{f}' for f in range(6)]+[f'enemy_{idx}_{pose}_{f}' for pose in ['windup','release'] for f in range(2) if f'enemy_{idx}_{pose}_{f}' in N]
  for col,key in enumerate(kk):paste(out,key,col*112+8,row*152+25);keys.append(key)
 p=Path(f'/var/tmp/v27-enemy-frames-{page}.png');out.save(p);sheets.append(dict(file=str(p),keys=keys))
for kind in ['player','seer','reaver']:
 keys=[f'{kind}_{pose}_{f}' for pose,n in [('idle',4),('walk',6),('attack',4),('dash',4)] for f in range(n)]
 out=Image.new('RGB',(1008,304),'#26343d');d=ImageDraw.Draw(out)
 for i,key in enumerate(keys):
  x=i%9*112;y=i//9*152;d.text((x+2,y+3),key.split('_',1)[1],fill='#d6d1b9');paste(out,key,x+8,y+25)
 p=Path(f'/var/tmp/v27-hero-frames-{kind}.png');out.save(p);sheets.append(dict(file=str(p),keys=keys))
keys=[f'prop_{b}_{v}' for b in range(8) for v in range(4)]
out=Image.new('RGB',(1008,760),'#26343d');d=ImageDraw.Draw(out)
for i,key in enumerate(keys):
 x=i%9*112;y=i//9*152;d.text((x+2,y+3),key,fill='#d6d1b9');paste(out,key,x+8,y+25)
for i,key in enumerate(['shadow','shadow_hover','shadow_low','shadow_prop']):
 x=i*224;d.text((x+2,612),key,fill='#d6d1b9');xx,yy,w,h=M[key];piece=A.crop((xx,yy,xx+w,yy+h)).resize((192,72),Image.Resampling.NEAREST);out.paste(piece,(x+8,650),piece)
p=Path('/var/tmp/v27-props-shadows.png');out.save(p);sheets.append(dict(file=str(p),keys=keys+['shadow','shadow_hover','shadow_low','shadow_prop']))
for x in sheets:x['sha256']=hashlib.sha256(Path(x['file']).read_bytes()).hexdigest()
(R/'artifacts/v27/art-sheet-map.json').write_text(json.dumps(dict(asset_sha256={n:hashlib.sha256((R/n).read_bytes()).hexdigest() for n in ['assets/sprites/atlas.png','assets/sprites/atlas.json','assets/sprites/actions.png','assets/sprites/actions.json']},sheets=sheets),indent=2)+'\n')
print('\n'.join(x['file'] for x in sheets))
