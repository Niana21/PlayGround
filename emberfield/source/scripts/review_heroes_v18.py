#!/usr/bin/env python3
"""Compare the actual delivered0.17 atlas with current pixels; offline animated review."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import json,hashlib,io,base64,html
from art_heroes import PALETTES
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.17.0-source.zip'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(base)=='98a1c2a2d50fe7ecd99a0b34b462f3286949a3ad3dd2b6791d5197f416af436e'
with ZipFile(base) as z:
 old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA');before=json.loads(z.read('emberfield/assets/sprites/atlas.json'))
 oldact=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/actions.png'))).convert('RGBA');oldam=json.loads(z.read('emberfield/assets/sprites/actions.json'))
 for n in ['assets/maps/environment.png','assets/maps/environment.json']+[f'assets/maps/terrain_{i}.png' for i in range(8)]:assert z.read('emberfield/'+n)==(R/n).read_bytes(),n
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');after=json.loads((R/'assets/sprites/atlas.json').read_text())
assert old.size==new.size==(2048,1728) and before==after
act=Image.open(R/'assets/sprites/actions.png').convert('RGBA');am=json.loads((R/'assets/sprites/actions.json').read_text())
assert act.size==oldact.size==(1024,560) and len(am)==112
for k,(x,y,w,h) in oldam.items():
 assert am[k]==[x,y,w,h] and oldact.crop((x,y,x+w,y+h)).tobytes()==act.crop((x,y,x+w,y+h)).tobytes(),k
assert set(am)-set(oldam)=={f'{h}_dash_{f}' for h in ['player','seer','reaver'] for f in range(4)}
clips=[(f'{h}_{p}',n,spd) for h in ['player','seer','reaver'] for p,n,spd in [('idle',4,3),('walk',6,11),('attack',4,4/.22)]]+[(k,6,spd) for k,spd in [('fire',11),('ice',10),('blink',10)]]
def crop(im,key):
 if key in after:
  x,y,w,h=after[key];return im.crop((x,y,x+w,y+h))
 x,y,w,h=am[key];return act.crop((x,y,x+w,y+h))
want={f'{k}_{f}' for k,n,_ in clips for f in range(n)}
clips += [(f'{h}_dash',4,4/.18) for h in ['player','seer','reaver']]
changed=[k for k in before if crop(old,k).tobytes()!=crop(new,k).tobytes()];assert set(changed)==want and len(changed)==60
for ramp in PALETTES:
 lum=lambda c:sum(v*w for v,w in zip(bytes.fromhex(c[1:]),[.2126,.7152,.0722]))
 assert all(lum(b)>lum(a) for a,b in zip(ramp[:5],ramp[1:6]))
report=[]
def uri(im):
 out=io.BytesIO();im.save(out,format='PNG');return 'data:image/png;base64,'+base64.b64encode(out.getvalue()).decode()
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.18 — Ткань, сталь и пепел</title><style>*{box-sizing:border-box}body{margin:0;background:#131e2a;color:#d3d5c8;font:17px/1.8 system-ui;overflow-wrap:anywhere}main{max-width:1080px;padding:32px 24px;margin:auto}h1{font-size:clamp(32px,5vw,56px);line-height:1.15;color:#d9bb96}h2{color:#9bb9b2}section{border-top:1px solid #3d5361;padding:24px 0}.pair{display:flex;gap:48px;flex-wrap:wrap}.clip{position:relative;width:192px;height:240px;background:#263844}.clip img{position:absolute;inset:0;width:100%;height:100%;object-fit:contain;opacity:0;animation:frames var(--duration) steps(1) infinite}img{image-rendering:pixelated}.strip{max-width:100%;height:auto;width:768px}small{color:#a3abb1}.swatch{display:inline-block;width:28px;height:28px}button{font:inherit;background:#a5b9ad;color:#182631;border:0;padding:12px 22px;cursor:pointer}.paused .clip img{animation-play-state:paused}aside{background:#243440;padding:20px;border-left:3px solid #c4a580}</style><main><small>EMBERFIELD / 0.18 / ORIGINAL PIXEL ART</small><h1>ТКАНЬ, СТАЛЬ<br>И ТЛЕЮЩИЙ ПЕПЕЛ</h1><p>Три героя: 42 заново нарисованных кадра и 12 новых кадров рывка. Ещё 18 кадров огня, льда и рунических дуг. Мягкость — в цветовых ступенях, а не в размытии. Это настоящие исходные ресурсы до/после, не скриншоты боя.</p><button onclick="document.body.classList.toggle('paused')">Пауза / продолжить анимации</button><p><small>Idle и walk воспроизводятся с игровыми частотами 3 и 11 fps. Attack повторяется без межатаковой паузы для осмотра четырёх поз. Частота кадров эффекта не равна частоте нанесения урона.</small></p>'''
for idx,(key,n,spd) in enumerate(clips):
 old_unique=0 if key.endswith('_dash') else len({crop(old,f'{key}_{f}').tobytes() for f in range(n)});new_unique=len({crop(new,f'{key}_{f}').tobytes() for f in range(n)});assert new_unique==n
 report.append(dict(clip=key,frames=n,old_unique=old_unique,new_unique=new_unique))
 rule=f'c{idx}';h+=f'<style>@keyframes {rule}{{0%{{opacity:1}}{100/n:.6f}%{{opacity:0}}100%{{opacity:0}}}}</style><section><h2>{html.escape(key.upper().replace("_"," / "))}</h2><div class="pair">'
 for title,im in [('0.17',old),('0.18',new)]:
  if im is old and key.endswith('_dash'):
   h+='<div><strong>0.17</strong><p>Отдельного dash-клипа не было.<br>Использовалась текущая walk/attack-поза.</p></div>';continue
  h+=f'<div><strong>{title}</strong><div class="clip" style="--duration:{n/spd:.8f}s">'
  for f in range(n):h+=f'<img alt="{title} {key} frame {f}" src="{uri(crop(im,f"{key}_{f}"))}" style="animation-name:{rule};animation-delay:{(f-n)/spd:.8f}s">'
  h+='</div></div>'
 h+=f'</div><p><small>Уникальных кадров: {old_unique}/{n} → {new_unique}/{n}. Все новые кадры по порядку:</small></p>'
 ims=[crop(new,f'{key}_{f}') for f in range(n)];w,hh=ims[0].size;strip=Image.new('RGBA',((w+8)*n,hh))
 for f,im in enumerate(ims):strip.alpha_composite(im,(f*(w+8),0))
 h+=f'<img class="strip" alt="{key} complete frame strip" src="{uri(strip)}"></section>'
h+='<h2>ГЛУБИНА БЕЗ БЕЛОГО БЛЕСКА</h2>'
for ramp in PALETTES:h+='<p>'+''.join(f'<span class="swatch" title="{c}" style="background:{c}"></span>' for c in ramp)+'</p>'
h+='<aside>Обновлены герои и три эффекта — не все карты или враги. Основной атлас и его 596 областей сохранены. В свободных 12 слотах прежней action-страницы размещены три новых dash-клипа: теперь 112 областей; все прежние 100 неизменны. RGBA трёх страниц: 20.6875 МиБ, +0 байт; не измерение PSS. Все изображения встроены. Светлые точки, фон и опасные снаряды всё ещё могут перекрываться в плотном бою. При предпочитаемом уменьшении движения анимации этой галереи останавливаются; это не игровая настройка и не медицинская гарантия.</aside><style>@media(prefers-reduced-motion:reduce){.clip img{animation-play-state:paused}}</style></main></html>'
(R/'HERO_REVIEW_0_18.html').write_text(h)
d=dict(version='0.18.0',baseline_source_sha256=sha(base),changed_regions=changed,added_regions=sorted(set(am)-set(oldam)),action_region_count=112,dash_frames=12,main_region_count=596,hero_frames=42,spell_frames=18,clips=report,additional_rgba_bytes=0,unchanged_environment_old_actions_terrain=True,launcher_redrawn=True)
(R/'artifacts/art-audit-v18.json').write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
print('PASS60changedregions+12newdashframes;15clips/72unique-frames-in-clips;alloldrectanglesunchanged;environment/actions/terrainidentical;+0RGBA')
