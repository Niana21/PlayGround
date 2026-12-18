#!/usr/bin/env python3
"""Scoped atlas diff against the exact delivered0.19 archive; self-contained review."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import json,hashlib,io,base64,html
from art_regional_v20 import PALETTES
from art_actors import ENEMIES
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.19.0-source.zip'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='4b738c2357cb6eac8d9af27e90949bb04f6e4a3eb5471f40558bbedf1e8c3970'
with ZipFile(base) as z:
 old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA')
 oldact=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/actions.png'))).convert('RGBA')
 rects=json.loads(z.read('emberfield/assets/sprites/atlas.json'));ar=json.loads(z.read('emberfield/assets/sprites/actions.json'))
 assert rects==json.loads((R/'assets/sprites/atlas.json').read_text())
 assert ar==json.loads((R/'assets/sprites/actions.json').read_text())
 # Other assets except the two locale catalogs are deliberately unchanged.
 others=[n for n in z.namelist() if n.startswith('emberfield/assets/') and n not in ['emberfield/assets/sprites/atlas.png','emberfield/assets/sprites/actions.png','emberfield/assets/i18n/en.json','emberfield/assets/i18n/ru.json']]
 for n in others:assert z.read(n)==(R/n.removeprefix('emberfield/')).read_bytes(),n
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');act=Image.open(R/'assets/sprites/actions.png').convert('RGBA')
assert old.size==new.size==(2048,1728) and oldact.size==act.size==(1024,560)
def crop(im,key):
 x,y,w,h=(ar if im is oldact or im is act else rects)[key];return im.crop((x,y,x+w,y+h))
changed=[k for k in rects if crop(old,k).tobytes()!=crop(new,k).tobytes()]
ac=[k for k in ar if crop(oldact,k).tobytes()!=crop(act,k).tobytes()]
assert set(changed)=={f'{k}_{f}' for k in PALETTES for f in range(6)}
expected={k for k in ar for name in PALETTES if k.startswith(f'enemy_{ENEMIES.index(name)}_')}
assert set(ac)==expected, (set(ac)^expected)
clips=[(k,6,7,old,new) for k in PALETTES]
for name in PALETTES:
 for pose in ['windup','release']:
  key=f'enemy_{ENEMIES.index(name)}_{pose}'
  if key+'_0' in ar:clips.append((key,2,5 if pose=='windup' else 2/.18,oldact,act))
def uri(im):
 b=io.BytesIO();im.save(b,format='PNG');return 'data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.20 — Живые регионы</title><style>*{box-sizing:border-box}body{margin:0;background:#17232d;color:#d4d7cb;font:17px/1.7 system-ui;overflow-wrap:anywhere}main{max-width:1080px;margin:auto;padding:32px 24px}h1{font-size:clamp(32px,5vw,56px);line-height:1.1;color:#d2b7a3}h2{color:#a7bdb8}section{border-top:1px solid #41525b;padding:24px 0}.pair{display:flex;gap:48px;flex-wrap:wrap}.clip{position:relative;width:192px;height:240px;background:#293944}.clip img{position:absolute;inset:0;width:100%;height:100%;object-fit:contain;opacity:0;animation:frames var(--duration) steps(1) infinite}img{image-rendering:pixelated}.strip{max-width:100%;height:auto;width:768px}button{font:inherit;background:#a8bbad;color:#18252e;border:0;padding:12px 22px;cursor:pointer}.paused .clip img{animation-play-state:paused}aside{background:#253843;padding:20px;border-left:3px solid #bfa58c}@media(prefers-reduced-motion:reduce){.clip img{animation-play-state:paused}}</style><main><small>EMBERFIELD / 0.20 / ORIGINAL PIXEL ART</small><h1>ЖИВЫЕ<br>РЕГИОНЫ</h1><p>Десять оставшихся региональных врагов и восемь боссов: мягче палитры, глубже плоскости материалов, выразительнее суставы, плавники, корни и вторичные движения. Это доработка прежней авторской анатомии, не полная перерисовка. Слева — точные ресурсы выпущенной 0.19, справа — упакованные ресурсы 0.20.</p><button onclick="document.body.classList.toggle('paused')">Пауза / продолжить анимации</button><p>Походки показаны с игровыми 7 fps. Двухкадровая подготовка и выпуск здесь повторяются для осмотра; в игре они выбираются по фазе атаки и длительность зависит от поведения. Галерея не является видеозаписью игры или доказательством достижимости каждой позы ИИ.</p>'''
records=[]
for i,(key,n,spd,before,after) in enumerate(clips):
 frames=[crop(after,f'{key}_{f}') for f in range(n)]
 unique=len({im.tobytes() for im in frames});assert unique>=min(n,3),key
 records.append(dict(clip=key,frames=n,unique=unique))
 rule=f'c{i}';h+=f'<style>@keyframes {rule}{{0%{{opacity:1}}{100/n:.7f}%{{opacity:0}}100%{{opacity:0}}}}</style><section><h2>{html.escape(key.upper().replace("_"," / "))}</h2><div class="pair">'
 for title,im in [('0.19',before),('0.20',after)]:
  h+=f'<div><strong>{title}</strong><div class="clip" style="--duration:{n/spd:.8f}s">'
  for f in range(n):h+=f'<img alt="{title} {key} frame {f}" src="{uri(crop(im,f"{key}_{f}"))}" style="animation-name:{rule};animation-delay:{(f-n)/spd:.8f}s">'
  h+='</div></div>'
 h+='</div>';w,hh=frames[0].size;strip=Image.new('RGBA',((w+8)*n,hh))
 for f,im in enumerate(frames):strip.alpha_composite(im,(f*(w+8),0))
 h+=f'<p>Все кадры 0.20 по порядку:</p><img class="strip" alt="{key} complete strip" src="{uri(strip)}"></section>'
h+=f'<aside>{len(changed)+len(ac)} обновлённых кадров в {len(clips)} клипах. Все координаты и размеры 596 + 112 областей сохранены. Герои, карты, эффекты, предупреждения и прочие виды не менялись. Три страницы текстур — прежние 20.6875 МиБ RGBA, прирост 0 байт; это не измерение PSS или FPS на телефоне. Снижение движения останавливает анимацию галереи. Все изображения встроены, сеть не нужна.</aside></main></html>'
(R/'REGIONAL_REVIEW_0_20.html').write_text(h)
d=dict(version='0.20.0',baseline_source_sha256=hashlib.sha256(base.read_bytes()).hexdigest(),refined_species=list(PALETTES),main_changed=changed,action_changed=ac,clips=records,main_regions=len(rects),action_regions=len(ar),additional_rgba_bytes=0,all_other_assets_identical_except_localization=True)
(R/'artifacts/art-audit-v20.json').write_text(json.dumps(d,indent=2)+'\n')
print('PASS',len(changed),'main +',len(ac),'action frames;',len(clips),'clips; all other regions/assets unchanged; +0 RGBA')
