#!/usr/bin/env python3
"""Finish only after actual APK audit and hash-pinned visual review. Safe to rerun."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v26';APK=R.parent/'EMBERFIELD-0.26.0.apk';ZIP=R.parent/'EMBERFIELD-0.26.0-APK.zip'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
r=json.loads((A/'apk-integrity.json').read_text());assert r['total_tests']==596 and r['apk_sha256']==sha(APK)
review=json.loads((A/'manual-review.json').read_text());assert len(review['checked'])==88
for x in review['checked']:assert sha(R/x['file'])==x['sha256']
for n,h in json.loads((A/'compiled-inputs.json').read_text()).items():assert sha(R/n)==h,n
for k,count in [('sim',495),('game',101)]:
 s=(A/f'tests-{k}.log').read_text();assert 'FAILED' not in s and sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==count
 s=(A/f'clippy-{k}.log').read_text();assert 'Finished `dev`' in s and 'error:' not in s
assert not (A/'fmt.log').read_text();assert (A/'assets.log').read_text().startswith('PASS:')
# Verify the previous installable fallback BEFORE archiving redundant raw files.
old=json.loads((R/'artifacts/v25/apk-integrity.json').read_text());fallback=R.parent/old['zip_fallback'];assert sha(fallback)==old['zip_sha256']
with ZipFile(fallback) as z:assert z.testzip() is None and hashlib.sha256(z.read(old['file'])).hexdigest()==old['apk_sha256']
text='''EMBERFIELD 0.26.0 — подготовка, резонанс и развитие боя

Внутри архива тот же установочный EMBERFIELD-0.26.0.apk, не исходники.
Android8+ / ARM64 / Vulkan1.1. Landscape. Development/debug APK.
Откройте APK и разрешите установку из выбранного источника, если Android спросит.
ID и development-подпись прежние, versionCode27, профильv4; предназначен для
обновления поверх0.25 без удаления. Реальная установка/обновление не проверялись.
Не удаляйте старую игру ради обновления: это может удалить локальный прогресс.

Изменения:
- Полное предупреждение дальних атак даже после просроченного cooldown.
- Направление стрелка/веера фиксируется при подготовке и совпадает с направляющей.
- Повторная подготовка после выхода из радиуса/нехватки места в пуле.
- Haste ускоряет нову; пять видов атак сохраняют дробный остаток fixed-step тика.
- Молния/пламя не тратят cooldown на поиск без цели.
- Численные подсказки следующего ранга новы/пламени/льда и периоды в сборке.
- 16 новых пиксельных кадров: нова/сверхнова/печать пламени, мягкая глубокая палитра.
- Нова не раздувается за свой настоящий мгновенный радиус урона.
- В поздних вторжениях больше местных специалистов; общие числа/лимиты прежние.

596 тестов:495 sim+101 game. Clippy-Dwarnings, fmt, assets.
88 подготовленных Linux-кадров RU/EN в двух разрешениях просмотрены;
это НЕ Android, естественный забег или замер FPS.
Проверены подпись/CRC/16КZIP+ELF/DEX/JNI/ресурсы и отсутствие smoke-стендов.
Нет физической проверки touch/lifecycle/памяти/нагрева/safe-insets/доступности.
Номинальные периоды требуют целей/места в пуле; базовый урон ещё до
критов/условных клятв/сопротивлений. Эволюции по-прежнему открываются сундуками.
Новых боссов/героев/карт в этом проходе нет. Старые пиксели актёров и местности
сохранены. Action-страница выросла на320КиБ RGBA, без новой текстурной страницы.
'''
with ZipFile(ZIP,'w',ZIP_DEFLATED,compresslevel=6) as z:
 z.write(APK,APK.name);z.writestr('INSTALL.txt',text);z.writestr('SHA256SUMS',sha(APK)+'  '+APK.name+'\n')
with ZipFile(ZIP) as z:assert z.testzip() is None and hashlib.sha256(z.read(APK.name)).hexdigest()==sha(APK)
r.update(zip_fallback=ZIP.name,zip_bytes=ZIP.stat().st_size,zip_sha256=sha(ZIP),zip_contains_identical_apk=True,reviewed_desktop_frames=88)
(A/'apk-integrity.json').write_text(json.dumps(r,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.26.0-SHA256.txt').write_text(sha(APK)+'  '+APK.name+'\n'+sha(ZIP)+'  '+ZIP.name+'\n')
(R/'docs/ANDROID_0_26_RU.md').write_text(text+'\nAPK SHA256: '+sha(APK)+'\nZIP SHA256: '+sha(ZIP)+'\n')
header='''# EMBERFIELD 0.26.0 — подготовка, резонанс и развитие боя

**APK:** `../EMBERFIELD-0.26.0.apk`; запасная загрузка `../EMBERFIELD-0.26.0-APK.zip`.
В ZIP тот же APK. ID/подпись/profilev4 прежние, versionCode27, Android8+/ARM64/Vulkan1.1.

- Дальние враги обязательно предупреждают полную подготовку; стрелок/веер
  стреляют по показанному фиксированному направлению, а не следят за уклонением.
- Нова учитывает haste. Пять видов оружия сохраняют остаток тика;
  молния/пламя не расходуют готовность без цели. Предпросмотр следующего ранга
  импульсного оружия использует те же формулы, что и бой.
- 16 новых пиксельных кадров новы/сверхновой/печати пламени. Старые тела/земля
  без изменений; +320КиБ RGBA в той же action-странице. Нова не превышает свой радиус.
- Поздние вторжения получают больше специалистов данного биома без роста
  общего числа10/12/16/20/24, четырёх burst-ов и hardcap.

**Проверки:**596тестов (495sim+101game), строгийClippy/fmt/assets;
88подготовленных Linux-кадров, подпись/CRC/16КZIP+ELF/DEX/JNI/ресурсы/smoke-проверка,
119SHA-пинов исходников. Linux-стенды не являются Android/FPS-тестом.
Телефон/эмулятор, установка/обновление/touch/lifecycle/память/нагрев не проверены.
Development/debug APK. Изменённые периоды/атаки/состав событий меняют исходы боёв;
прежняя replay-последовательность и окончательный баланс не обещаются.

[Разработка и ограничения](docs/DEVELOPMENT_0_26_RU.md) ·
[Установка](docs/ANDROID_0_26_RU.md) · `artifacts/v26/final-audit.json`.
Предыдущий APK: `../EMBERFIELD-0.25.0-APK.zip`, исходники: `../EMBERFIELD-0.25.0-source.zip`.

**Ниже история0.25и ранее. Старые проверки не доказывают новую сборку.**

---

'''
p=R/'README_RU.md';s=p.read_text()
if not s.startswith('# EMBERFIELD 0.26.0 '):p.write_text(header+s)
archive=Path('/var/tmp/ember-v26-previous');archive.mkdir(exist_ok=True)
for name in ['EMBERFIELD-0.25.0.apk','EMBERFIELD-0.24.0-APK.zip']:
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
# Replace the obsolete0.22 entry page; frozen0.25source preserves its history.
import base64,html
figures=[]
for name,caption in [('resonance-super-0-ru-1280.png','Сверхнова: подготовленный Linux-кадр, реальный рендер, не Android.'),('resonance-intent-0-ru-1280.png','Направляющие стрелка/веера и подготовка призывателя.'),('resonance-storm-pincer-ru-1280.png','Вертикальное вторжение: указатели не закрывают таймер/подсказки.'),('resonance-choices-ru-1280.png','Предпросмотр следующего ранга: базовые параметры, не итоговый DPS.')]:
    data=base64.b64encode((R/'reports/v0.26'/name).read_bytes()).decode()
    figures.append('<figure><img src="data:image/png;base64,'+data+'"><figcaption>'+html.escape(caption)+'</figcaption></figure>')
page='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.26 — Подготовка и резонанс</title><style>*{box-sizing:border-box}body{margin:0;background:#17232b;color:#d4d4c4;font:17px/1.7 system-ui}main{max-width:1080px;margin:auto;padding:36px 22px}h1{font-size:clamp(34px,7vw,72px);line-height:1.1;color:#c3b0aa}h2,a{color:#a2c7b8}.stats{padding:20px;background:#263742;border-left:3px solid #b2917a}section{margin-top:36px;border-top:1px solid #40515b;padding-top:20px}figure{margin:26px 0}img{max-width:100%;image-rendering:pixelated}figcaption,small{color:#a8b4ab}li{margin:10px 0}code{overflow-wrap:anywhere}</style><main><small>EMBERFIELD /0.26.0 / ARM64 APK</small><h1>ПОДГОТОВКА.<br>РЕЗОНАНС.<br>РАЗВИТИЕ БОЯ.</h1><p>Связанный проход визуала, оружия, врагов и вторжений. Мягкие глубокие пиксельные палитры, без замены прежней графики заглушками.</p><div class="stats"><b>596тестов</b> ·495sim+101game ·88проверенных подготовленных Linux-кадров ·16новых кадров чар<br>96скриптовых сценариев во всех8биомах:15дожили до300с,81поражение. Это не96побед и не человеческий плейтест.</div><section><h2>ПОКАЗАННОЕ НАПРАВЛЕНИЕ ИМЕЕТ СМЫСЛ</h2><p>Стрелок, веерный заклинатель и призыватель обязаны полностью подготовить атаку. Просроченный cooldown, возвращение в радиус или освобождение пула не дают внезапного мгновенного выстрела. Направление стрелка/веера фиксируется в начале подготовки.</p><h2>ПОНЯТНЕЕ СТРОИТЬ ОРУЖИЕ</h2><p>Нова учитывает ускорение; пять видов оружия сохраняют остаток тика. Пламя и молния не расходуют готовность без цели. Карточки импульсного оружия показывают параметры следующего ранга из тех же формул, что использует бой. Поздние вторжения получают больше местных специалистов без увеличения общего количества врагов.</p><h2>БОЛЬШЕ ДЕТАЛЕЙ, НЕ БОЛЬШЕ ЗАСВЕТКИ</h2><p>Новые клипы новы/сверхновой и напольной печати пламени; прозрачные центры и собственная геометрия эволюции. Нова остаётся в своём настоящем радиусе мгновенного урона. Старые117action-регионов сохранены; +320КиБRGBA в той же странице, без новых зависимостей.</p></section>'''+''.join(figures)+'''<section><h2>УСТАНОВКА И ГРАНИЦЫ</h2><p><a href="../EMBERFIELD-0.26.0.apk">Установочный APK</a> ·<a href="../EMBERFIELD-0.26.0-APK.zip">Тот же APK в ZIP</a><br><a href="docs/DEVELOPMENT_0_26_RU.md">Разработка и ограничения</a> ·<a href="docs/ANDROID_0_26_RU.md">Установка</a></p><p>Android8+/ARM64/Vulkan1.1; versionCode27, прежниеID/development-подпись/profilev4. Предназначен для обновления без удаления. Физическое обновление не испытано.</p><div class="stats">Development/debugAPK. Нет проверки телефона/эмулятора, touch/lifecycle/FPS/PSS/нагрева/safe-insets/доступности. Кадры выше — явно подготовленные удерживаемые состояния, не естественный бой. Подпись/CRC/16КZIP+ELF/DEX/JNI/ресурсы и отсутствие smoke-стендов проверены. Новых героев/боссов/карт в этом проходе нет.</div><p><small>2026-12-07. Автономная страница: изображения встроены, внешних запросов нет. Прежние отчёты — история, не новая проверка.</small></p></section></main></html>'''
(R/'START_HERE.html').write_text(page)
names=['scripts/build_apk_v26.sh','scripts/check_apk_v26.py','scripts/capture_resonance_v26.py','scripts/capture_numbers_v26.py','scripts/finish_apk_v26.py','scripts/art_resonance.py','scripts/art_actions.py','scripts/check_assets.py','docs/DEVELOPMENT_0_26_RU.md','docs/ANDROID_0_26_RU.md','START_HERE.html','README_RU.md']
(A/'delivery-inputs.json').write_text(json.dumps({n:sha(R/n) for n in names},ensure_ascii=False,indent=2)+'\n')
print('PASS APK',APK.name,APK.stat().st_size,sha(APK));print('PASS ZIP',ZIP.name,ZIP.stat().st_size,sha(ZIP))
