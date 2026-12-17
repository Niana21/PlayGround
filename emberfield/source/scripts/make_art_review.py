#!/usr/bin/env python3
"""Offline source-art comparison; never claim these are runtime screenshots."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
import io,json,base64,sys,hashlib
R=Path(__file__).resolve().parents[1]
baseline=Path(sys.argv[1]) if len(sys.argv)>1 else R.parent/'EMBERFIELD-0.14.0-source.zip'
assert hashlib.sha256(baseline.read_bytes()).hexdigest()=='6492cf2d01d5e02e50f1234eae28a54946ba04c7534e51767ab3954fa617967d'
z=ZipFile(baseline)
old=Image.open(io.BytesIO(z.read('emberfield/assets/sprites/atlas.png'))).convert('RGBA');om=json.loads(z.read('emberfield/assets/sprites/atlas.json'))
new=Image.open(R/'assets/sprites/atlas.png').convert('RGBA');nm=json.loads((R/'assets/sprites/atlas.json').read_text())
ac=Image.open(R/'assets/sprites/actions.png').convert('RGBA');am=json.loads((R/'assets/sprites/actions.json').read_text())
from art_creatures import KINDS
from art_actors import ENEMIES

def frame(page,m,key):x,y,w,h=m[key];return page.crop((x,y,x+w,y+h))
def png(im):
 f=io.BytesIO();im.save(f,format='PNG');return 'data:image/png;base64,'+base64.b64encode(f.getvalue()).decode()
def anim(frames,ms=130):
 rgb=[]
 for im in frames:
  bg=Image.new('RGBA',im.size,'#14232d');bg.alpha_composite(im);rgb.append(bg.convert('RGB'))
 f=io.BytesIO();rgb[0].save(f,format='GIF',save_all=True,append_images=rgb[1:],duration=ms,loop=0,optimize=False)
 return 'data:image/gif;base64,'+base64.b64encode(f.getvalue()).decode()
def img(u,cl='sprite'):return f'<img class="{cl}" src="{u}" alt="pixel artwork">'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.15 · Разбор пикселей</title><style>*{box-sizing:border-box}body{background:#0c171e;color:#dbe4d4;font:16px/1.7 system-ui;margin:0}main{max-width:1200px;margin:auto;padding:28px}h1,h2{color:#eac797}h2{margin-top:45px}.note{border-left:4px solid #70d8c8;background:#172a32;padding:18px}.row{display:grid;grid-template-columns:minmax(170px,1fr) repeat(4,128px);align-items:center;gap:18px;padding:18px 0;border-bottom:1px solid #324b52}.sprite{width:128px;height:160px;object-fit:contain;background:#14232d;image-rendering:pixelated}.pair{display:grid;grid-template-columns:1fr 1fr;gap:18px}.card{width:100%;image-rendering:pixelated;border:1px solid #3c585e}.label{color:#8fd9c6}small{color:#9fb9b7}code{overflow-wrap:anywhere}@media(max-width:800px){.row{grid-template-columns:repeat(2,1fr);gap:8px}.row>div:first-child{grid-column:1/-1}.sprite{width:96px;height:120px}.pair{grid-template-columns:1fr}}</style><main><small>EMBERFIELD / 0.15.0 / ОРИГИНАЛЬНЫЙ PIXEL ART</small><h1>СИЛУЭТ. ЖЕСТ. МАТЕРИАЛ.</h1><p class="note">Это просмотр встроенных ресурсов, <strong>не скриншоты игрового процесса</strong>. Слева0.14, далее новая ходьба, подготовка и выпуск способности. Анимации в этой таблице циклические для сравнения; в игре поза выбирается настоящим таймером способности. Не каждому контактному виду нужна подготовка атаки.</p><h2>24 ПЕРЕРАБОТАННЫХ СУЩЕСТВА</h2><p>16местных видов +8существующих боссов. Не24новых вида. Подготовка/выпуск также созданы для совместимых архивных специалистов.</p><div class="row"><div>Вид</div><div>0.14</div><div>0.15 · ходьба</div><div>Подготовка</div><div>Выпуск</div></div>'''
for kind in KINDS:
 i=ENEMIES.index(kind)
 h+='<div class="row"><div class="label">'+kind+'</div>'+img(png(frame(old,om,kind+'_0')))+img(anim([frame(new,nm,f'{kind}_{f}') for f in range(6)]))
 for state in ['windup','release']:
  key=f'enemy_{i}_{state}_0'
  h+=img(anim([frame(ac,am,f'enemy_{i}_{state}_{f}') for f in range(2)],180)) if key in am else '<small>Контактный/летающий вид:<br>отдельная способность<br>не добавлялась.</small>'
 h+='</div>'
h+='<h2>ТРИ ГЕРОЯ · РЕАЛЬНЫЕ ЖЕСТЫ АТАКИ</h2><div class="pair">'
for kind in ['player','seer','reaver']:
 h+='<section><h3>'+kind+'</h3><small>0.14 →0.15</small><br>'+img(anim([frame(old,om,f'{kind}_attack_{f}') for f in range(4)],100))+img(anim([frame(new,nm,f'{kind}_attack_{f}') for f in range(4)],100))+'</section>'
h+='</div><h2>ВОСЕМЬ МАТЕРИАЛОВ И КАРТОЧЕК</h2><p>Корни, песчаные полосы, снеговые пластины, илистые круги, трещины камня, рёбра раковин, охлаждённые швы и сервисные панели. Планировка районов/столкновения и размер текстур не менялись. Карточки иллюстративны: props размещены автором, это не миникарта реального забега.</p>'
for b,name in enumerate(['Forest','Desert','Frost','Mire','Crypt','Abyss','Volcano','Storm']):
 h+='<h3>'+name+' ·0.14 →0.15</h3><div class="pair">'+img('data:image/png;base64,'+base64.b64encode(z.read(f'emberfield/assets/maps/preview_{b}.png')).decode(),'card')+img(png(Image.open(R/f'assets/maps/preview_{b}.png').convert('RGBA')),'card')+'</div>'
h+='<h2>БЮДЖЕТ И ЧЕСТНЫЕ ОГРАНИЧЕНИЯ</h2><p>Основной атлас2048×1728 и окружение1024×1280 не увеличены. Новая страница действий1024×560:100регионов,96поз и4пиксельных знака, <strong>+2.1875МиБRGBA</strong> без учёта выравнивания/драйвера. Это не измерение PSS; отдельная текстура может менять batching. ТелефонныеFPS/нагрев не измерены.</p><p>Предупреждения обозначают тип/направление атаки, а не весь будущий путь снаряда. Сохранены настройки качества/чисел урона/контраста,3–4постоянных останка на убийство и расталкивание героем и живыми врагами.</p><footer><small>07.12.2026 · source-art audit · baseline sourceSHA256:'+hashlib.sha256(baseline.read_bytes()).hexdigest()+'</small></footer></main></html>'
(R/'ART_REVIEW.html').write_text(h)
# Derive counts from actual atlas contents, not only the authoring plan.
changed=[]
for key in sorted(set(om)&set(nm)):
 if frame(old,om,key).tobytes()!=frame(new,nm,key).tobytes():changed.append(key)
terrain_changed=[b for b in range(8) if z.read(f'emberfield/assets/maps/terrain_{b}.png')!=(R/f'assets/maps/terrain_{b}.png').read_bytes()]
report=dict(version='0.15.0',baseline_source_sha256=hashlib.sha256(baseline.read_bytes()).hexdigest(),changed_main_regions=len(changed),changed_keys=changed,redrawn_creature_clips=24,new_species=0,action_regions=100,action_rgba_mib=2.1875,total_main_environment_actions_rgba_mib=20.6875,terrain_changed=terrain_changed,main_atlas_size=list(new.size),action_size=list(ac.size),limits='Source-art gallery, not runtime screenshots, device FPS or PSS. Existing24creatures redrawn; not24new species.')
assert len(terrain_changed)==8
(R/'artifacts/art-audit-v15.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('PASS ART_REVIEW.html',len(h.encode()),'bytes;',len(changed),'main regions changed;8terrain textures changed;100action regions')
