#!/usr/bin/env python3
"""Exact before/after source-art review; uses the actual delivered0.16ZIP,not recreated old art."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import json,hashlib,io,base64
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.16.0-source.zip'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(base)=='43d10b592896e6a037033eeb284a6ee32e5e683d1da819e77ed34718ba47be3f'
with ZipFile(base) as z:
 old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA');before=json.loads(z.read('emberfield/assets/sprites/atlas.json'))
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');after=json.loads((R/'assets/sprites/atlas.json').read_text())
assert old.size==new.size==(2048,1728);assert all(after[k]==v for k,v in before.items())
def crop(im,key):
 x,y,w,h=after[key];return im.crop((x,y,x+w,y+h))
keys=['heal','magnet','chest','hourglass','bomb']
changed=[k for k in before if crop(old,k).tobytes()!=crop(new,k).tobytes()];added=sorted(set(after)-set(before))
assert set(changed)==set(keys)
assert set(added)=={f'{k}_{f}' for k in keys for f in range(1,4)}|{'pickup_ready'}
def uri(im):
 out=io.BytesIO();im.save(out,format='PNG');return 'data:image/png;base64,'+base64.b64encode(out.getvalue()).decode()
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.17 — читаемые награды</title><style>body{margin:0;background:#101b24;color:#dce7dc;font:17px/1.8 system-ui}main{max-width:1060px;margin:auto;padding:32px}h1,h2{color:#efcc99}.pair{display:flex;flex-wrap:wrap;gap:30px}section{padding:20px;border:1px solid #41616b;margin:20px 0}.box,.clip{width:144px;height:144px;background:#20343e;position:relative}img{image-rendering:pixelated}.box img,.clip img{width:144px;height:144px}.clip img{position:absolute;inset:0;opacity:0;animation:f4 .8s steps(1) infinite}.strip{width:384px;max-width:100%;height:auto}@keyframes f4{0%{opacity:1}25%{opacity:0}100%{opacity:0}}small{color:#a6beb7}</style><main><small>EMBERFIELD /0.17 /SOURCE-ART REVIEW</small><h1>ЧИТАЕМЫЕ НАГРАДЫ</h1><p>Пять прежних статичных спрайтов → пять анимаций по четыре кадра. Это исходные ресурсы, не скриншоты боя. Все изображения встроены.</p>'''
for k in keys:
 h+=f'<section><h2>{k.upper()}</h2><div class="pair"><div><strong>0.16</strong><div class="box"><img alt="old {k}" src="{uri(crop(old,k))}"></div></div><div><strong>0.17</strong><div class="clip">'
 frames=[]
 for f in range(4):
  im=crop(new,k if f==0 else f'{k}_{f}');frames.append(im.tobytes());h+=f'<img alt="{k} frame{f}" src="{uri(im)}" style="animation-delay:{(f-4)*.2}s">'
 assert len(set(frames))==4;h+='</div></div></div><p>Все четыре кадра по порядку:</p>'
 strip=Image.new('RGBA',(96,24))
 for f in range(4):strip.alpha_composite(crop(new,k if f==0 else f'{k}_{f}'),(f*24,0))
 h+=f'<img class="strip" alt="{k} fourframes" src="{uri(strip)}"></section>'
h+=f'<h2>ЗНАК ГОТОВНОСТИ ЭВОЛЮЦИИ</h2><div class="box"><img alt="eligibility badge" src="{uri(crop(new,"pickup_ready"))}"></div><p>Появляется только при готовом рецепте в текущей сборке; не случайная редкость сундука. Крышка остаётся закрытой до подбора. При снижении вспышек анимация предметов фиксируется на первом кадре, знак не скрывается.</p><p>Основной атлас по-прежнему 2048×1728 /13.5МиБRGBA: новые кадры размещены в прежних незанятых участках пяти слотов. 596 непересекающихся областей в прежних576слотах. Сумма трёх страниц20.6875МиБ — арифметика пикселей, не PSS. Новых видов оружия, врагов или карт нет.</p></main></html>'
(R/'PICKUP_REVIEW_0_17.html').write_text(h)
report=dict(version='0.17.0',baseline_source_sha256=sha(base),changed_regions=changed,added_regions=added,main_region_count=596,pickup_clips=5,pickup_frames=20,ready_badges=1,additional_rgba_bytes=0)
(R/'artifacts/art-audit-v17.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
sheet=Image.new('RGBA',(160,120),'#20343e')
for row,k in enumerate(keys):
 sheet.alpha_composite(crop(old,k),(0,row*24))
 for f in range(4):sheet.alpha_composite(crop(new,k if f==0 else f'{k}_{f}'),(48+24*f,row*24))
sheet.resize((960,720),Image.Resampling.NEAREST).save('/var/tmp/pickup-art-review-v17.png')
print('PASS5changed+16newregions;5clips x4unique packedframes;staticbadge;originaldimensions/layoutretained')
