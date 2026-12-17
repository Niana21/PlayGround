#!/usr/bin/env python3
"""Compare real delivered0.15 art with current0.16; creates an offline sprite review."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import io,json,hashlib,base64
R=Path(__file__).resolve().parents[1];baseline=R.parent/'EMBERFIELD-0.15.0-source.zip'
def sha(b):return hashlib.sha256(b).hexdigest()
assert sha(baseline.read_bytes())=='3a3fb42c4cfbf0e4e124cb23ef377434a4d922ba4704977b08b5598e9ac2347c'
with ZipFile(baseline) as z:
 old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA')
 before=json.loads(z.read('emberfield/assets/sprites/atlas.json'))
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');after=json.loads((R/'assets/sprites/atlas.json').read_text())
assert before==after and new.size==old.size==(2048,1728)
def crop(im,key):
 x,y,w,h=after[key];return im.crop((x,y,x+w,y+h))
changed=[k for k in after if crop(old,k).tobytes()!=crop(new,k).tobytes()]
expected=[f'{k}_{i}' for k,n in [('bolt',4),('blade',4),('spark',6),('ring',6)] for i in range(n)]
assert set(changed)==set(expected),(len(changed),changed)
clips={}
for k,n in [('bolt',4),('blade',4),('spark',6),('ring',6)]:
 unique=[len({crop(im,f'{k}_{i}').tobytes() for i in range(n)}) for im in [old,new]]
 assert unique[1]==n,(k,unique)
 clips[k]=dict(frames=n,before_unique=unique[0],after_unique=unique[1])
def data(im):
 b=io.BytesIO();im.save(b,format='PNG');return 'data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.16 — движение без дублей</title><style>body{background:#101b24;color:#dce7dc;font:17px/1.7 system-ui;margin:0}main{max-width:1050px;margin:auto;padding:32px}h1,h2{color:#efcc99}section{border:1px solid #41616b;padding:20px;margin:20px 0}img{image-rendering:pixelated}.pair{display:flex;gap:30px;flex-wrap:wrap}.clip{position:relative;width:192px;height:192px;background:#1d323c}.clip img{position:absolute;inset:0;width:192px;height:192px;animation:f4 var(--dur) steps(1) infinite;opacity:0}small{color:#97bab7}.strip{max-width:100%;height:auto;width:768px}</style><main><small>EMBERFIELD /0.16 /SOURCE-ART REVIEW</small><h1>ДВИЖЕНИЕ БЕЗ ДУБЛЕЙ</h1><p>Реальные ресурсы0.15 и0.16. Не скриншоты боя. Все изображения встроены; размеры атласов и RGBA-бюджет не увеличены.</p>'''
# Separate keyframes per clip length, no JavaScript/network dependency.
for n in [4,6]:h+=f'<style>@keyframes f{n}{{0%{{opacity:1}}{100/n:.5f}%{{opacity:0}}100%{{opacity:0}}}}</style>'
for k,d in clips.items():
 n=d['frames'];h+=f'<section><h2>{k.upper()}</h2><p>Разных кадров: {d["before_unique"]}/{n} → {d["after_unique"]}/{n}.</p><div class="pair">'
 for im,label in [(old,'0.15'),(new,'0.16')]:
  h+=f'<div><strong>{label}</strong><div class="clip">'
  for i in range(n):h+=f'<img alt="{k} {label} frame{i}" src="{data(crop(im,f"{k}_{i}"))}" style="animation-name:f{n};--dur:{n*.12}s;animation-delay:{(i-n)*.12}s">'
  h+='</div></div>'
 h+='</div><p><small>Ниже — все кадры0.16 по порядку, без анимации.</small></p>'
 sample=crop(new,f'{k}_0');strip=Image.new('RGBA',(sample.width*n,sample.height))
 for i in range(n):strip.alpha_composite(crop(new,f'{k}_{i}'),(sample.width*i,0))
 h+=f'<img class="strip" alt="{k} frames" src="{data(strip)}"></section>'
h+='<p>20перерисованных областей. Новых видов врагов, карт и оружия нет. Визуальная оценка в галерее не заменяет просмотр боя и испытания на телефоне.</p></main></html>'
(R/'COMBAT_REVIEW_0_16.html').write_text(h)
report=dict(version='0.16.0',baseline_source_sha256=sha(baseline.read_bytes()),clips=clips,changed_regions=changed,atlas_dimensions=list(new.size),additional_rgba_bytes=0)
(R/'artifacts/art-audit-v16.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
# Review-only source-art sheet; all four clips on rows, no runtime claims.
sheet=Image.new('RGBA',(384,256),'#1d323c')
y=0
for k,n in [('bolt',4),('blade',4),('spark',6),('ring',6)]:
 for i in range(n):sheet.alpha_composite(crop(new,f'{k}_{i}'),(i*64,y))
 y+=64
sheet.resize((1152,768),Image.Resampling.NEAREST).save('/var/tmp/combat-sprite-review-v16.png')
print('PASS exact20changed regions; no atlas expansion;4/4bolt,4/4blade,6/6spark,6/6ring; self-contained gallery')
