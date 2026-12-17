#!/usr/bin/env python3
"""Package only a verified APK; preserve the previous actual APK in its ZIP."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json,hashlib,shutil,base64,html,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v27'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
i=json.loads((A/'apk-integrity.json').read_text());APK=R.parent/i['file'];ZIP=R.parent/'EMBERFIELD-0.27.0-APK.zip'
assert i['total_tests']==603 and sha(APK)==i['apk_sha256']
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
review=json.loads((A/'manual-runtime-review.json').read_text());assert len(review['checked'])==144
for x in review['checked']:assert sha(R/x['file'])==x['sha256']
art=json.loads((A/'manual-art-review.json').read_text())
for n,h in art['source_asset_sha256'].items():assert sha(R/n)==h,n
old=json.loads((R/'artifacts/v26/apk-integrity.json').read_text());fallback=R.parent/old['zip_fallback'];assert sha(fallback)==old['zip_sha256']
with ZipFile(fallback) as z:
 assert z.testzip() is None and hashlib.sha256(z.read(old['file'])).hexdigest()==old['apk_sha256']
text='''EMBERFIELD 0.27.0 — материалы, пластика и опора

Внутри ZIP тот же установочный APK, НЕ исходники.
Android 8+ / ARM64 / Vulkan 1.1. Landscape. Development/debug APK.
ID org.emberfield.prototype.remains, прежняя development-подпись, versionCode 28,
профиль v4. Предназначен для обновления поверх 0.26 без удаления.
Реальная установка/обновление на устройстве НЕ проверены.
Не удаляйте старую игру перед обновлением: это может удалить локальный прогресс.

Что изменено:
- Три героя заново прорисованы: 54 кадра покоя/ходьбы/атаки/рывка.
  Слои плаща, ремни, пряжки, перчатки, лица; отложенное движение подола/шарфа.
- Материалы всех 39 типов врагов доработаны без изменения их силуэтов/коллизий.
  Это не 39 полностью новых анатомических дизайнов. Девять прежних ярких
  палитр заменены отдельными мягкими материальными цветовыми шкалами.
- Доработаны 32 декоративных объекта, убраны одинаковые запечённые овалы.
- Четыре профиля ступенчатых теней: опорный, воздушный, широкий, декоративный.
  Это рисованные стилизованные тени, НЕ физический realtime-свет от всех ламп.
- Походка наземных актёров зависит от пройденного расстояния. Неподвижные
  враги не перебирают ногами. Крылья/парение сохраняют отдельную фазу.
- Остановка времени не сбрасывает фазу на ноль; пауза, телепорт и возврат
  в видимость не прокручивают накопленные шаги.
- Земля, геометрия карт, интерфейс и эффекты 0.26 не перерисованы;
  урон/баланс/поведение/рецепты не изменялись в этом проходе.

Проверки: 603 теста (495 sim + 108 game), строгий Clippy, fmt, assets.
120 удерживаемых Linux-кадров и 24 снимка с реальным клавиатурным движением
трёх героев просмотрены. Это НЕ Android или естественное развитие забега.
Просмотрены развёртки всех 54 кадров героев, 234 кадров ходьбы и 96 кадров
действий врагов, 32 объектов и четырёх теней. GIF — развёртки ресурсов
с демонстрационным темпом, не игровая запись и не замер плавности.
Статически проверены подпись, CRC, 16К ZIP/ELF, DEX/JNI, встроенные ресурсы,
отсутствие проверочных smoke-контекстов в Android и соответствие исходникам.

Новых текстурных страниц нет; общий несжатый объём страниц не вырос.
Тени декора теперь добавляют по одному ограниченному видимому спрайту на объект;
это НЕ обещание неизменного FPS. Телефон/эмулятор, touch/lifecycle/FPS/PSS/нагрев,
safe-insets и доступность физически не проверялись.
'''
with ZipFile(ZIP,'w',ZIP_DEFLATED,compresslevel=6) as z:
 z.write(APK,APK.name);z.writestr('INSTALL.txt',text);z.writestr('SHA256SUMS',sha(APK)+'  '+APK.name+'\n')
with ZipFile(ZIP) as z:assert z.testzip() is None and hashlib.sha256(z.read(APK.name)).hexdigest()==sha(APK)
i.update(zip_fallback=ZIP.name,zip_bytes=ZIP.stat().st_size,zip_sha256=sha(ZIP),zip_contains_identical_apk=True,reviewed_desktop_frames=144)
(A/'apk-integrity.json').write_text(json.dumps(i,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.27.0-SHA256.txt').write_text(sha(APK)+'  '+APK.name+'\n'+sha(ZIP)+'  '+ZIP.name+'\n')
(R/'docs/ANDROID_0_27_RU.md').write_text(text+'\nAPK SHA256: '+sha(APK)+'\nZIP SHA256: '+sha(ZIP)+'\n')
p=R/'docs/DEVELOPMENT_0_27_RU.md';s=p.read_text();s=s.replace('Будут внесены после тестирования и проверки реального APK.','603 теста пройдены: 495 sim + 108 game. Строгий Clippy/fmt/assets пройден.\nПроверены 122 SHA-пина компилируемых входов, 120 подготовленных Linux-кадров\nи развёртки всех затронутых клипов; дополнительно 24 снимка реального ввода трёх героев. APK собран, подпись/CRC/16К ZIP+ELF/DEX/JNI/ресурсы\nпроверены; Android smoke-контексты отсутствуют. Физическая установка не проверена.\nИтог: `artifacts/v27/final-audit.json`.');p.write_text(s)
header='''# EMBERFIELD 0.27.0 — материалы, пластика и опора

**Настоящий APK:** `../EMBERFIELD-0.27.0.apk`; тот же APK в `../EMBERFIELD-0.27.0-APK.zip`.
Android 8+/ARM64/Vulkan 1.1. Прежние ID/подпись/profile v4; versionCode 28.

- Перерисованы 54 кадра трёх героев: слои одежды, оборудование и пластика.
- Уточнены материалы всех 39 типов врагов, 32 объектов и четыре профиля теней.
  Силуэты врагов сохранены; земля/UI/эффекты не объявляются перерисованными.
- Наземная походка зависит от расстояния; пауза и остановка времени не сбрасывают фазу.
- 603 теста, строгий Clippy/fmt/assets; 122 SHA-пина; 144 просмотренных
  Linux-кадра (120 удерживаемых + 24 с реальным вводом). Это не Android/FPS/естественный плейтест.
- Статическая подпись/CRC/16К ZIP+ELF/DEX/JNI/ресурсы и отсутствие smoke-контекстов проверены.
- Нулевой рост RGBA-страниц; тени декора добавляют ограниченные спрайты,
  а не новый световой рендер-проход. Производительность на телефоне не измерена.

[Разработка](docs/DEVELOPMENT_0_27_RU.md) · [Установка](docs/ANDROID_0_27_RU.md).
Прежний установщик: `../EMBERFIELD-0.26.0-APK.zip`; исходники: `../EMBERFIELD-0.26.0-source.zip`.

**Ниже история. Старые проверки не являются доказательством новой версии.**

---

'''
p=R/'README_RU.md'
if not p.read_text().startswith('# EMBERFIELD 0.27.0 '):p.write_text(header+p.read_text())
def figure(name,caption):
 p=R/name;mime='image/gif' if p.suffix=='.gif' else 'image/png';data=base64.b64encode(p.read_bytes()).decode()
 return '<figure><img src="data:'+mime+';base64,'+data+'"><figcaption>'+html.escape(caption)+'</figcaption></figure>'
figures=''.join(figure('reports/v0.27-art/'+h+'-motion.gif',h+': развёртка ресурсов покоя/ходьбы/атаки/рывка. Демонстрационный темп, не запись игры.') for h in ['player','seer','reaver'])
figures+=''.join(figure('reports/v0.27/'+name,caption) for name,caption in [('materials-forest-walk-ru-1280.png','Подготовленная Linux-сцена: герой, основные существа, материалы и опора.'),('materials-storm-walk-ru-1280.png','Подготовленная Linux-сцена на фоне Грозового разлома.'),('materials-crypt-windup-en-1280.png','Подготовленная Linux-сцена: изменённые материалы в режиме Low / reduced flashes.')])
page='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.27 — Материалы и пластика</title><style>*{box-sizing:border-box}body{margin:0;background:#19262e;color:#d4d1bd;font:17px/1.7 system-ui}main{max-width:1120px;margin:auto;padding:36px 24px}h1{font-size:clamp(36px,7vw,76px);line-height:1.1;color:#b5b7b2}h2,a{color:#9cbbb1}.stats{padding:22px;background:#293a43;border-left:3px solid #ad947b}section{margin-top:38px;border-top:1px solid #42535b;padding-top:24px}figure{margin:30px 0}img{max-width:100%;image-rendering:pixelated}figcaption,small{color:#a2b0aa}li{margin:12px 0}code{overflow-wrap:anywhere}</style><main><small>EMBERFIELD / 0.27.0 / ARM64 APK</small><h1>МАТЕРИАЛЫ.<br>ПЛАСТИКА.<br>ОПОРА.</h1><p>Не больше засветки поверх старого рисунка, а яснее устройство фигуры: одежда слоями, собственный материал поверхности, движение с запаздыванием и понятный контакт с землёй.</p><div class="stats"><b>54 кадра трёх героев перерисованы</b><br>39 типов врагов и 32 декоративных объекта доработаны · 4 профиля теней<br>603 теста · 144 проверенных Linux-кадра: 120 удерживаемых + 24 с реальным вводом · без роста RGBA-страниц</div><section><h2>ПОЧЕМУ ДВИЖЕНИЕ ЛОГИЧНЕЕ</h2><p>Наземная походка продвигается от пройденного расстояния, а не просто времени. Стоящее существо не перебирает ногами. Парящие виды сохраняют собственный цикл. Остановка времени больше не сбрасывает фазу на ноль; пауза и телепорт не прокручивают пропущенные шаги.</p><h2>НЕ ОДИН ОВАЛ НА ВСЕХ</h2><p>У опорных, воздушных и низких существ разные ступенчатые тени. Декор больше не содержит одинакового запечённого овала — его опора рисуется отдельно. Контакт и вытянутый след объединены в одном спрайте. Это стилизованные рисованные тени, а не физическая проекция от каждого факела.</p></section>'''+figures+'''<section><h2>ЧТО СОХРАНЕНО</h2><p>Силуэты и коллизии врагов, земля и геометрия уровней, интерфейс, иконки и эффекты 0.26. Все 39 типов получили проход материалов, но это не 39 полностью новых анатомических дизайнов. Девять старых ярких палитр заменены отдельными более мягкими шкалами. Баланс, урон и рецепты не менялись.</p><h2>ПРОВЕРКИ И ГРАНИЦЫ</h2><p>495 sim + 108 game тестов, строгий Clippy/fmt/assets, 122 SHA-пина. Проверены подпись, CRC, 16К ZIP+ELF, DEX/JNI, встроенные ресурсы и отсутствие smoke-контекстов в Android. Просмотрены развёртки всех затронутых клипов и 144 Linux-кадра (120 удерживаемых + 24 с реальным вводом трёх героев).</p><div class="stats">Development/debug APK. Нет испытания телефона/эмулятора, реальной установки/обновления, touch/lifecycle/FPS/PSS/нагрева/safe-insets/доступности. Развёртки ресурсов и удерживаемые Linux-сцены не заменяют эти проверки. Тени декора добавляют ограниченные видимые спрайты: отсутствие роста текстур не доказывает неизменный FPS.</div><h2>УСТАНОВКА</h2><p><a href="../EMBERFIELD-0.27.0.apk">Установочный APK</a> · <a href="../EMBERFIELD-0.27.0-APK.zip">Тот же APK в ZIP</a><br>Android 8+/ARM64/Vulkan 1.1. Прежние ID/подпись/profile v4, versionCode 28. Предназначен для обновления поверх 0.26 без удаления. <b>Не удаляйте старую игру перед обновлением.</b></p><p><a href="docs/DEVELOPMENT_0_27_RU.md">Разработка и ограничения</a> · <a href="docs/ANDROID_0_27_RU.md">Установка</a></p><small>Автономная страница, изображения встроены. Внешних сетевых запросов нет.</small></section></main></html>'''
(R/'START_HERE.html').write_text(page)
# Archive redundant raw/older copies only after verifying the previous fallback.
archive=Path('/var/tmp/ember-v27-previous');archive.mkdir(exist_ok=True)
for name in ['EMBERFIELD-0.26.0.apk','EMBERFIELD-0.25.0-APK.zip','EMBERFIELD-0.25.0-source.zip','EMBERFIELD-0.24.0-source.zip','EMBERFIELD-0.22.0-source.zip']:
 p=R.parent/name
 if p.exists():
  dest=archive/name
  if dest.exists():assert sha(dest)==sha(p);p.unlink()
  else:shutil.move(str(p),str(dest))
jni=R/'android/app/src/main/jniLibs'
if jni.exists():
 dest=archive/'jniLibs'
 if dest.exists():shutil.rmtree(dest)
 shutil.move(str(jni),str(dest))
names=['scripts/final_audit_v27.py','scripts/build_apk_v27.sh','scripts/check_apk_v27.py','scripts/capture_motion_v27.py','scripts/capture_materials_v27.py','scripts/capture_resonance_v27.py','scripts/capture_numbers_v27.py','scripts/make_review_sheets_v27.py','scripts/review_materials_v27.py','scripts/make_material_sheets_v27.py','scripts/finish_apk_v27.py','scripts/art_heroes_v27.py','scripts/art_volume_v27.py','scripts/art_actors.py','scripts/art_creatures.py','scripts/art_core_enemies.py','scripts/art_environment.py','scripts/art_actions.py','scripts/generate_art.py','scripts/check_assets.py','docs/DEVELOPMENT_0_27_RU.md','docs/ANDROID_0_27_RU.md','START_HERE.html','README_RU.md']
(A/'delivery-inputs.json').write_text(json.dumps({n:sha(R/n) for n in names},ensure_ascii=False,indent=2)+'\n')
print('PASS APK',APK.stat().st_size,sha(APK));print('PASS ZIP identical APK',ZIP.stat().st_size,sha(ZIP))
