#!/usr/bin/env python3
"""Compare actual delivered0.18 resources with0.19, fail on any unscoped pixel change."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import json,hashlib,io,base64,html,re
from art_core_enemies import KINDS,PAL
from art_native_detail import PALETTES as NATIVE_PAL
ALL_KINDS=KINDS+list(NATIVE_PAL)
SPECIALISTS=['spitter','charger','necromancer','spore_archer','glass_scarab','dune_oracle','grave_scribe']
from art_actors import ENEMIES
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.18.0-source.zip'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(base)=='3b0fc86f9e8f6298e1ef41cfc85b363fb810a3733b990546cdd1b9246829509c'
with ZipFile(base) as z:
 old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA');rects=json.loads(z.read('emberfield/assets/sprites/atlas.json'))
 oldact=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/actions.png'))).convert('RGBA');ar=json.loads(z.read('emberfield/assets/sprites/actions.json'))
 for n in ['assets/maps/environment.png','assets/maps/environment.json']+[f'assets/maps/terrain_{i}.png' for i in range(8)]+['android/app/src/main/res/drawable/icon.png']:
  assert z.read('emberfield/'+n)==(R/n).read_bytes(),n
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');act=Image.open(R/'assets/sprites/actions.png').convert('RGBA')
assert rects==json.loads((R/'assets/sprites/atlas.json').read_text()) and ar==json.loads((R/'assets/sprites/actions.json').read_text())
assert new.size==old.size==(2048,1728) and act.size==oldact.size==(1024,560)
def crop(im,key):
 x,y,w,h=(ar if im is oldact or im is act else rects)[key];return im.crop((x,y,x+w,y+h))
changed=[k for k in rects if crop(old,k).tobytes()!=crop(new,k).tobytes()]
ac=[k for k in ar if crop(oldact,k).tobytes()!=crop(act,k).tobytes()]
assert set(changed)=={f'{k}_{f}' for k in ALL_KINDS for f in range(6)}
assert set(ac)=={f'enemy_{ENEMIES.index(k)}_{s}_{f}' for k in SPECIALISTS for s in ['windup','release'] for f in range(2)}
clips=[(k,6,7,old,new) for k in ALL_KINDS]+[(f'enemy_{ENEMIES.index(k)}_{s}',2,5 if s=='windup' else 2/.18,oldact,act) for k in SPECIALISTS for s in ['windup','release']]
def uri(im):
 b=io.BytesIO();im.save(b,format='PNG');return 'data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.19 — Характер угрозы</title><style>*{box-sizing:border-box}body{margin:0;background:#15222c;color:#d6d6c6;font:17px/1.8 system-ui;overflow-wrap:anywhere}main{max-width:1080px;padding:32px 24px;margin:auto}h1{font-size:clamp(32px,5vw,56px);line-height:1.15;color:#d1b59e}h2{color:#a1b7b0}section{border-top:1px solid #3d5361;padding:24px 0}.pair{display:flex;gap:48px;flex-wrap:wrap}.clip{position:relative;width:192px;height:240px;background:#263844}.clip img{position:absolute;inset:0;width:100%;height:100%;object-fit:contain;opacity:0;animation:frames var(--duration) steps(1) infinite}img{image-rendering:pixelated}.strip{max-width:100%;height:auto;width:768px}small{color:#a3abb1}.swatch{display:inline-block;width:28px;height:28px}button{font:inherit;background:#a5b9ad;color:#182631;border:0;padding:12px 22px;cursor:pointer}.paused .clip img{animation-play-state:paused}aside{background:#243440;padding:20px;border-left:3px solid #c4a580}@media(prefers-reduced-motion:reduce){.clip img{animation-play-state:paused}}</style><main><small>EMBERFIELD /0.19 / ORIGINAL PIXEL ART</small><h1>ХАРАКТЕР<br>УГРОЗЫ</h1><p>Двенадцать видов: 48 кадров шести базовых врагов перерисованы, ещё 52 кадра шести региональных видов доработаны по материалам, шагу и деталям. Всего 100 обновлённых кадров в 26 клипах. Региональные виды действительно используются обычными волнами леса, пустыни и крипты; базовые шесть — прежние виды бестиария/явных сцен, не текущий обычный пул волн. Ни одной новой страницы текстур. Перед вами реальные упакованные ресурсы двух версий, не видеозапись боя.</p><button onclick="document.body.classList.toggle('paused')">Пауза / продолжить анимации</button><p><small>Походки — игровые7fps. Подготовка показана условным повторяющимся циклом для осмотра: в игре фаза выбирается по оставшемуся windup, не проигрывается бесконечно. Выпуск — две позы за0.18s; у рывка другая длительность. Галерея не доказывает достижимость поз в бою.</small></p>'''
records=[]
for i,(key,n,spd,before,after) in enumerate(clips):
 frames=[crop(after,f'{key}_{f}') for f in range(n)];assert len({im.tobytes() for im in frames})==n,key
 records.append(dict(clip=key,frames=n,unique=n))
 rule=f'c{i}';h+=f'<style>@keyframes {rule}{{0%{{opacity:1}}{100/n:.7f}%{{opacity:0}}100%{{opacity:0}}}}</style><section><h2>{html.escape(key.upper().replace("_"," / "))}</h2><div class="pair">'
 for title,im in [('0.18',before),('0.19',after)]:
  h+=f'<div><strong>{title}</strong><div class="clip" style="--duration:{n/spd:.8f}s">'
  for f in range(n):h+=f'<img alt="{title} {key} frame{f}" src="{uri(crop(im,f"{key}_{f}"))}" style="animation-name:{rule};animation-delay:{(f-n)/spd:.8f}s">'
  h+='</div></div>'
 h+='</div><p><small>Все текущие кадры по порядку:</small></p>'
 w,hh=frames[0].size;strip=Image.new('RGBA',((w+8)*n,hh))
 for f,im in enumerate(frames):strip.alpha_composite(im,(f*(w+8),0))
 h+=f'<img class="strip" alt="{key} complete strip" src="{uri(strip)}"></section>'
h+='<h2>МЯГКИЕ ЦВЕТА, ЧЁТКИЕ РОЛИ</h2>'
for k in ALL_KINDS:
 h+='<p>'+html.escape(k)+' '+''.join(f'<span class="swatch" style="background:{c}"></span>' for c in (PAL if k in PAL else NATIVE_PAL)[k])+'</p>'
h+='<aside>Не изменены27других видов врагов, карты и герои. Шесть базовых видов перерисованы; у шести региональных сохранена прежняя анатомия и доработаны материалы/фазы — это не полная перерисовка всей дюжины. Геометрия и все596+112областей атласов сохранены; прежние предупреждающие знаки не менялись. RGBA трёх страниц20.6875МиБ, прирост0байт — не PSS и не доказательство AndroidFPS. Снижение движения в браузере останавливает галерею; игровое снижение вспышек не равно отключению движения. Все изображения встроены.</aside></main></html>'
parts=re.split(r'(<[^>]+>)',h);literal=None
for i,part in enumerate(parts):
 if part.startswith('<'):
  if re.match(r'</?(style|script)\b',part):literal=None if part.startswith('</') else 'style'
 elif literal is None:
  part=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',part)
  parts[i]=part
(R/'ENEMY_REVIEW_0_19.html').write_text(''.join(parts))
d=dict(version='0.19.0',fully_redrawn_frames=48,refined_native_frames=52,native_wave_species=list(NATIVE_PAL),baseline_source_sha256=sha(base),main_changed=changed,action_changed=ac,clips=records,main_regions=596,action_regions=112,additional_rgba_bytes=0,unchanged_environment_terrain_heroes_warnings_launcher=True)
(R/'artifacts/art-audit-v19.json').write_text(json.dumps(d,indent=2)+'\n')
print('PASS72main+28action changed frames;26clips/100unique frames;allotherregionsandgeometryidentical;+0RGBA')
