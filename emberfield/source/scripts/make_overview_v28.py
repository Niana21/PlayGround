#!/usr/bin/env python3
from pathlib import Path
from PIL import Image,ImageDraw
import base64,io,json
R=Path(__file__).resolve().parents[1]
assert json.loads((R/'artifacts/v28/manual-runtime-review.json').read_text())['frames_reviewed']==132

def uri(image,fmt='PNG'):
 b=io.BytesIO();image.save(b,format=fmt);return 'data:image/'+fmt.lower()+';base64,'+base64.b64encode(b.getvalue()).decode()
def file_uri(p):return uri(Image.open(p).convert('RGB'))
a=Image.open('/var/tmp/ember-v28-baseline/assets/sprites/atlas.png');m=json.loads(Path('/var/tmp/ember-v28-baseline/assets/sprites/atlas.json').read_text());b=Image.open(R/'assets/sprites/atlas.png');n=json.loads((R/'assets/sprites/atlas.json').read_text())
comparison=Image.new('RGB',(768,200),'#303840');d=ImageDraw.Draw(comparison)
for i,(atlas,meta,key,label) in enumerate([(a,m,'shadow','0.27: mask / shared dense core'),(b,n,'pixel_hero_shadow_idle_0','0.28: mask / separate foot contact')]):
 x,y,w,h=meta[key];im=atlas.crop((x,y,x+w,y+h)).resize((w*5,h*5),Image.Resampling.NEAREST);comparison.paste(im,(i*384+20,48),im);d.text((i*384+14,14),label,fill='#d6d1bd')
image_before_after=uri(comparison)
hero=Image.open(R/'reports/v0.28-motion/motion-warden-0-en-1280.png').convert('RGB').crop((575,265,705,385)).resize((520,480),Image.Resampling.NEAREST)
herodata=uri(hero)
# This is a sequence of real captures, not an invented sprite-only gameplay GIF.
frames=[Image.open(R/f'reports/v0.28-motion/motion-warden-{i}-en-1280.png').convert('RGB').crop((575,265,705,385)).resize((390,360),Image.Resampling.NEAREST) for i in range(8)]
buf=io.BytesIO();frames[0].save(buf,format='GIF',save_all=True,append_images=frames[1:],duration=350,loop=0);motiondata='data:image/gif;base64,'+base64.b64encode(buf.getvalue()).decode()
frost=file_uri(R/'reports/v0.28-pixel/pixel-frost-ru-1280.png')
intent=file_uri(R/'reports/v0.28-resonance/resonance-intent-0-ru-1280.png')
stress=file_uri(R/'reports/v0.28-stress/stress-7-ru-1280.png')
html=f'''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.28 — Настоящая пиксельная сетка</title>
<style>*{{box-sizing:border-box}}body{{margin:0;background:#18262c;color:#d0d4c8;font:17px/1.7 system-ui,sans-serif}}main{{max-width:1120px;margin:auto;padding:40px 24px}}h1{{font-size:clamp(38px,7vw,76px);line-height:1.08;color:#bad0c7;margin:26px 0}}h2{{color:#aac2b6;line-height:1.3}}.eyebrow{{letter-spacing:3px;color:#9bacb0}}a{{color:#9de0cf}}.box{{background:#283941;border-left:4px solid #9ebfae;padding:22px;margin:26px 0}}section{{margin-top:44px;padding-top:20px;border-top:1px solid #415059}}img{{max-width:100%;height:auto;image-rendering:pixelated}}figure{{margin:28px 0}}figcaption,small{{color:#a7b4af}}.split{{display:flex;gap:24px;flex-wrap:wrap}}.split figure{{flex:1;min-width:260px}}li{{margin:10px 0}}code{{overflow-wrap:anywhere}}.downloads a{{display:inline-block;padding:12px 18px;margin:6px 8px 6px 0;background:#36524f;border:1px solid #789f8d;text-decoration:none}}</style>
<main><div class="eyebrow">EMBERFIELD / 0.28.0 / CODE 29</div><h1>ПИКСЕЛЬ —<br>ПРАВИЛО ПОСТРОЕНИЯ.</h1><p>Не только резкий PNG. Сетка должна сохраняться в размерах, поворотах, ступнях, тенях и эффектах уже внутри игры.</p>
<div class="downloads"><a href="../EMBERFIELD-0.28.0.apk">Скачать APK · 48,9 МиБ</a><a href="../EMBERFIELD-0.28.0-APK.zip">Тот же APK в ZIP</a></div>
<div class="box"><b>611 тестов · 125 SHA-пинов · 132 просмотренных Linux-кадра</b><br>96 подготовленных сцен + 36 снимков после реального ввода. Из последних один попал на настоящий экран выбора уровня. Не испытание телефона или естественного прохождения.</div>
<section><h2>ТЕНЬ НАЧИНАЕТСЯ ОТ ОПОРЫ</h2><p>У героя плотные контактные группы под ступнями и отдельная лёгкая ступенчатая отбрасываемая часть. 11 масок опоры следуют положениям ног в стоянии, шести шагах и четырёх стадиях рывка. У парящих врагов плотного контакта нет.</p>
<figure><img alt="Сравнение исходных масок теней" src="{image_before_after}"><figcaption>Именно исходные маски 0.27 и 0.28, увеличение ×5 nearest. Не сравнение двух игровых кадров. Кроме рисунка исправлены дробный масштаб и привязка тени в рендере.</figcaption></figure>
<div class="split"><figure><img alt="Настоящий игровой фрагмент героя" src="{herodata}"><figcaption>Фрагмент реального финального Linux-кадра, увеличение ×4 без сглаживания.</figcaption></figure><figure><img alt="Последовательность игровых фрагментов" src="{motiondata}"><figcaption>Восемь реальных снимков после W/W/A/A/S/S/D/D. Подготовлен старт; симуляция и атаки не остановлены. GIF не является замером темпа анимации или FPS.</figcaption></figure></div></section>
<section><h2>ДРОБНЫЕ ПРЕОБРАЗОВАНИЯ БОЛЬШЕ НЕ РЕЖУТ ПИКСЕЛИ</h2><ul><li>54 кадра героев, 330 поз врагов и 32 объекта приведены к конечным растровым размерам. Различия размеров сохранены с округлением до сетки.</li><li>Болты и региональные снаряды получили восемь направлений; вращающиеся клинки — 16. Диагонали подготовлены на логической сетке, GPU использует только четверть-обороты.</li><li>Остаточные дробные размеры и произвольные углы молний, предупреждений и вспомогательных спрайтов растеризуются заранее для нужного состояния и выводятся 1:1.</li><li>Исправлены положение ступней и двойной учёт масштаба при размещении полос здоровья.</li></ul>
<figure><img alt="Проверка направлений, молний и холодной волны" src="{frost}"><figcaption>Подготовленная проверочная сцена: восемь болтов и вражеских направлений, клинки, две молнии, холод. Ступенчатый контур имеет постоянную толщину, приглушённый цвет и отдельные маленькие снежинки. Это не обычная сцена прохождения.</figcaption></figure>
<figure><img alt="Диагональные предупреждения" src="{intent}"><figcaption>Реальный рендер подготовленных намерений врагов: направление сохранено, диагональные края собраны в конечной сетке.</figcaption></figure></section>
<section><h2>ПРОВЕРКА ПРИ РЕАЛЬНОМ ВВОДЕ</h2><figure><img alt="Финальный бой с реальными вводом и симуляцией" src="{stress}"><figcaption>Подготовлены оружие третьих рангов, 24 врага и запас HP; далее обычная симуляция, WASD, запросы рывка Shift и выбор реальных улучшений клавишей 1. Не естественно заработанная сборка. В периодических диагностических замерах кэш занимал 3,2–3,3 МиБ / 109–128 записей; это не профиль Android.</figcaption></figure>
<p>Просмотрены 14 развёрток ресурсов, 18 обзоров игровых кадров и увеличенные фрагменты трёх героев. Для 79 подходящих полноразмерных мировых фрагментов проверено точное соответствие блокам 2×2 физических пикселя при окне 1280×720. Нативный интерфейс выбора/сборки исключён из этой проверки намеренно.</p></section>
<section><h2>ЧЕСТНЫЕ ГРАНИЦЫ</h2><div class="box">Development/debug APK. Android 8+, ARM64, Vulkan 1.1.<br><b>Телефон и эмулятор не проверялись.</b> Нет проверки реальной установки/обновления, touch/lifecycle/FPS/PSS/нагрева/safe-insets/доступности.</div>
<p>Это корректировка конечной пиксельной конструкции существующих поз, а не 330 заново нарисованных анатомий. Земля, интерфейс, шрифт и боевой баланс не перерисованы. Тени художественные, не физическая проекция от каждого источника света.</p>
<p>Статические страницы выросли суммарно на 2,5 МиБ RGBA. Растровый кэш имеет мягкие пределы 12 МиБ / 128 записей и защищает используемые кадры от удаления. При насыщенном кадре возможен временный выход за предел.</p>
<p>Один логический пиксель равен двум мировым единицам на игровой поверхности. При нецелом полноэкранном увеличении, например 640×360 → 960×540, nearest сохраняет резкость, но физическая ширина блоков чередуется. Полнооконность и нативный интерфейс сохранены, одинаковые физические блоки на всех экранах не обещаются.</p>
<h2>УСТАНОВКА ПОВЕРХ ПРЕДЫДУЩЕЙ ВЕРСИИ</h2><p>Прежние appID, сертификат и профиль v4, versionCode 29. <b>Не удаляйте старую игру перед попыткой обновления, если нужен профиль.</b> Совместимость подписи подтверждена статически, фактическое обновление на устройстве здесь не испытано.</p><p><a href="docs/RELEASE-0.28-PIXELS.md">Полный отчёт об изменениях и ограничениях</a></p><small>Автономный обзор: все изображения встроены, сетевых ресурсов нет.</small></section></main></html>'''
(R/'START_HERE.html').write_text(html)
print('OVERVIEW28_READY',len(html.encode()),'bytes')
