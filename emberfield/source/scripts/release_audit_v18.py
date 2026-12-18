#!/usr/bin/env python3
"""Fail closed on fresh0.18evidence,then produce offline overview and verification."""
from pathlib import Path
import json,re,csv,hashlib,base64,html,io
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.18';V='0.18.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(n):return list(csv.DictReader((A/n).open()))
counts={}
for k,want in [('sim',346),('game',65)]:
 t=(A/f'tests-{k}-v18.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(k,n);counts[k]=n
 t=(A/f'clippy-{k}-v18.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,k
assert not (A/'fmt-v18.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v18.log').read_text()
for n in ['assets','previews','art-determinism','animation-parity','compatibility']:assert (A/f'{n}-v18.log').read_text().startswith('PASS'),n
for name,reason in [('pickup','a pickup shortened an existing stronger effect'),('attack','rapid volleys keep restarting the pose before recovery')]:
 t=(A/f'{name}-regression-before-v18.log').read_text();assert '0 passed; 1 failed' in t and reason in t,name
assert '7 passed; 0 failed' in (A/'pickup-regression-after-v18.log').read_text()
assert (A/'animation-replay-before-v18.csv').read_bytes()==(A/'animation-replay-after-v18.csv').read_bytes()
assert len(rows('animation-replay-after-v18.csv'))==288
art=load(A/'art-audit-v18.json');assert len(art['changed_regions'])==60 and len(art['added_regions'])==12 and art['additional_rgba_bytes']==0 and art['action_region_count']==112
rt={}
for name,want in [('runtime-checks',25),('combat-runtime-checks',2),('effects-runtime-checks',8),('treasure-runtime-checks',8),('hero-runtime-checks',12)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want,(name,len(d['checked']))
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
 if name=='effects-runtime-checks':assert d['actual_pointer_toggle_and_disk_save_verified']
manual=load(A/'manual-frame-review-v18.json');assert manual['version']==V
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v18.json');assert android['version']==V and android['version_code']==19
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign','launcher_icon_pixels_match_source']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
provenance=load(A/'diagnostics-provenance-v18.json');assert provenance['version']==V
for n,d in provenance['artifacts'].items():assert sha(A/n)==d,n
for n,d in provenance['sim_source'].items():assert sha(R/n)==d,n
routes={}
for name,count in [('isolated',288),('extended',1440)]:
 d=rows(f'routing-{name}-v18.csv');assert len(d)==count and all(x['version']==V and x['arrived']=='true' for x in d);routes[name]=count
matrix=rows('build-matrix-v18.csv');assert len(matrix)==840 and all(x['ticks']=='1800' for x in matrix)
pacing=rows('pacing-v18.csv');assert len(pacing)==96
stress=(A/'stress-v18.log').read_text();blocks=stress.split('EMBERFIELD ')[1:];assert len(blocks)==8
stress_rows=[]
for b in blocks:
 assert b.startswith(V+' ') and 'ticks=9000 simulated_seconds=300' in b and 'panicked' not in b
 m=re.search(r'tick_ms p50=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)',b);assert m
 stress_rows.append(dict(biome=re.search(r'biome=(\w+)',b)[1],**dict(zip(['p50','p95','p99','max'],map(float,m.groups())))))
report=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=9,art=art,runtime=rt,runtime_frames=sum(rt.values()),routes=routes,build_scenarios=840,mortal_outcomes={k:sum(x['result']==k for x in pacing) for k in ['Won','Lost']},stress=stress_rows,combat_parity_cases=288,combat_parity_ticks=25920,physical_android_tested=False,limits=['Finitefixtures/hashcomparisonnotuniversalproof','Linuxruntime/softwareVulkannotphoneFPS/PSS/thermal/lifecycle','Reducedflashesnotmedicalassurance','No newmaps/enemies/weapons/audio/runrestore/storesigning'])
(A/'improvement-summary-v18.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.18.0 — завершённые проверки

VersionCode 19 · development APK / unsigned AAB.

## Код, графика и регрессии

- **{sum(counts.values())} тестов PASS: {counts['sim']} sim + {counts['game']} game**, 9 новых. fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Перерисованы 42 кадра трёх героев и 18 кадров fire/ice/blink. Добавлены 3 отдельных dash-клипа × 4 кадра: всего 72 текущих кадра в 15 затронутых клипах. Все упакованные кадры различны внутри своего клипа.
- Main atlas: 596 областей, прежние размеры/координаты. Actions: 112 областей вместо 100, прежние 100 по пикселям и размещению идентичны0.17; новые12в прежних свободных слотах. Environment/terrain неизменны. Launcher нарисован из нового героя.
- RGBA трёх страниц 20.6875 МиБ, +0 байт; не PSS. Повторная генерация ресурсов и launcher детерминирована. Grid/alpha/bounds/disjoint/font/i18n/placeholders/previewcards — PASS.
- Два новых теста сначала воспроизведены на0.17: rapid volleys не достигали recovery-позы; часы сокращали заданную8sостановку до4s. Первый дефект относится к реальной скорострельности; второй — защитный сценарий, естественный источник0.17не превышал4s. Логи fail→pass сохранены.
-7pickup-policy тестов: запас при полномHP, несколько флаконов в одномподборе, отложенное лечение, дальность, смерть, Choosing, refresh/max-duration. Изменение траты лечения — намеренная доработка механики.
- **288 baseline/current combat fixtures ×90ticks =25920ticks**: совпали хеши последовательностей Player без attack_flash/врагов/снарядов/зон/дуг/фазы/убийств и число разныхID снарядов. 32seed ×3героя ×haste1/3/5. Это конечная hash-регрессия, не побайтовое сравнение всего Game и не доказательство отсутствия коллизий хеша. Намеренный резерв лечения проверяется отдельно.
- Baseline: sourceZIP0.17 SHA256 `{art['baseline_source_sha256']}`; код симуляции извлечён из настоящего доставленного архива, не воссоздан вручную.

## Запущенная игра

**{sum(rt.values())} текущих Linux-кадров**:25map/survey/pause,2развивающегося боя,8showcase/settings,8treasure и12hero(idle/walk/dash/journal). Файлы проверены поSHA256, значимые кадры дополнительно осмотрены. Это не автоматическое доказательство художественного качества.

Инъекции раскрыты вJSON: обычные карты seed42/position480,320/1000HP; combat elapsed41/Orbit1, затем настоящий AI; showcase elapsed80/заданные уровни/3актора. Treasure:TimeStop10000/без естественных спавнов/1000HP, отдельные3/32сундука, подготовленные рецепты. Heroes читают hero из профиляv4; используют ready-fixture, движениеD и настоящий Shift-dash, не вставленныйтаймерпозы. Все три героя, High/Balanced/Low, reducedon/off. Это не естественные прохождения с нуля. Настройка reduced переключается указателем; проверяются немедленная запись и сохранность статистики.

Рендергероя и его dash-следов выбирает actions-page для новых кадров и возвращается к main-page после рывка. Проверка переноса всех прежних action-pixels исключает незаметную замену enemywarnings. Читаемость densecombat не гарантирована на всех дисплеях.

## Симуляция и нагрузка

288/288изолированных и1440/1440расширенных маршрутов;840сценариевсборок;96смертных scripted-runs: **{report['mortal_outcomes']['Won']}Won / {report['mortal_outcomes']['Lost']}Lost**. 8×300sCPUstress — PASS. Параллельно работали сборки: тайминги не чистоеperformanceA/B и не phoneFPS. Не доказаны универсальный баланс/ускорение/отсутствиеошибок.

## Android

APK: `artifacts/emberfield-{V}-arm64-debug.apk`, {android['apk_bytes']} байт.

SHA256: `{android['apk_sha256']}`.

AAB: `artifacts/emberfield-{V}-arm64-unsigned.aab`, {android['aab_bytes']} байт, unsigned.

ID `org.emberfield.prototype.remains`; API26+/target36/ARM64/Vulkan1.1/sensorLandscape. ПодписьAPK/CRC/16КБ ZIP и ELFalignment/тождествоnativeAPK-AAB/актуальныеembeddedassets иfont/JSON/i18n/launchericon/immersiveDEX-JNI/отсутствиеdebugQA-hooks — PASS.

Сертификат `{android['certificate_sha256']}` — тот же0.6.1+ и0.17. Формат профиляv4 не менялся. Обновлять без удаления для сохранения прогресса; фактическая установка-обновление на телефоне не испытана.

## Воспроизведение и ограничения

`scripts/verify.sh`, `check_assets.py`, `check_previews.py`, `review_heroes_v18.py`, `animationreplay`(baseline/current), diagnosticbins, `capture_heroes.py`, `capture_maps.py`, `check_map_captures.py`, `capture_combat.py`, `capture_effects.py`, `capture_treasure.py`, `android.sh`, `check_android.py`, `release_audit_v18.py`, `check_offline_v18.py`, `package.py`, `verify_package.py`.

Галерея требует sourceZIP0.17 с указаннымSHA256; генерация текущихassets его не требует. НужныRust1.90, JDK21, AndroidSDK/NDK; дляruntime Vulkan/Xvfb/xdotool/ImageMagick. SDK/targets/кеши/ключи подписи не архивируются. Старыеv17отчёты — только история.

Нет физическогоAndroid/эмулятора, phoneFPS/PSS/нагрева/multitouch/Back/focus/surface lifecycle, испытаний16КБkernel-device или охвата80%устройств. Нет магазинной подписи, звука и восстановления забега, новых карт/врагов/оружия. ReducedFlashes — частичное подавление, не полныйmotionoff и не медицинская гарантия. Останки3–4наубийство/cap768/noTTL/расталкивание сохранены.

Подробный разбор: `ART_DIRECTION_0_18_RU.md`. CRC/хеши содержимого архивов проверяются после упаковки; внешний PACKAGE-REPORT содержит окончательные хешиZIP/APK/AAB и не включается внутрь самого себя.
'''
(R/'docs/VERIFICATION_0_18_RU.md').write_text(md)
def fig(n,c):
 data=base64.b64encode((P/n).read_bytes()).decode();return '<figure><img alt="'+html.escape(c,quote=True)+'" src="data:image/png;base64,'+data+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.18 — Ткань, сталь и пепел</title><style>*{box-sizing:border-box}body{margin:0;background:#131e2a;color:#d3d5c8;font:17px/1.8 system-ui;overflow-wrap:anywhere}main{max-width:1100px;padding:32px 24px;margin:auto}h1{font-size:clamp(32px,6vw,62px);line-height:1.15;color:#d9bb96}h2{color:#9bb9b2}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}.card{background:#243743;padding:22px}.n{font-size:38px;color:#d9bb96}figure{margin:26px 0}img{width:100%;height:auto;image-rendering:pixelated}figcaption,small{color:#a3abb1;font-size:14px}aside{border-left:3px solid #c4a580;background:#243440;padding:20px}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:14px/1.8 system-ui}code{overflow-wrap:anywhere}details{margin:24px 0}@media(max-width:650px){.grid{grid-template-columns:1fr}}</style><main><small>EMBERFIELD / 0.18.0 / ANDROID + RUST / RU · EN</small><h1>ТКАНЬ, СТАЛЬ<br>И ТЛЕЮЩИЙ ПЕПЕЛ</h1><p>Более глубокие тени, мягкие светлые грани, живые складки и осмысленные позы. Переработаны герои и три эффекта; добавлены отдельные анимации рывка. Это не обещание полной перерисовки всех карт и врагов.</p>'''
h+=f'<div class="grid"><div class="card"><div class="n">60 + 12</div>перерисованных и новых кадров; 3 новых dash-клипа</div><div class="card"><div class="n">{sum(counts.values())}</div>тестов PASS, 9 новых</div><div class="card"><div class="n">+0 МиБ</div>к RGBA-бюджету атласов, не измерение PSS</div><div class="card"><div class="n">{sum(rt.values())}</div>кадров настоящей Linux-игры, QA-инъекции раскрыты</div></div>'
# Embed a small real source-art walk preview;never mislabel it as runtime video.
atlas=Image.open(R/'assets/sprites/atlas.png');rects=load(R/'assets/sprites/atlas.json')
h+='<style>.heroes{display:flex;gap:24px;flex-wrap:wrap}.heroClip{position:relative;width:192px;height:240px;background:#263844}.heroClip img{position:absolute;inset:0;width:192px;height:240px;opacity:0;animation:walk .54545455s steps(1) infinite}@keyframes walk{0%{opacity:1}16.666667%{opacity:0}100%{opacity:0}}@media(prefers-reduced-motion:reduce){.heroClip img{animation-play-state:paused}}</style><h2>НОВЫЕ ПОХОДКИ</h2><p><small>Настоящие исходные кадры0.18, цикл11fps. Это демонстрация ресурсов, не запись боя.</small></p><div class="heroes">'
for hero,title in [('player','СТРАЖ'),('seer','ПРОВИДЕЦ'),('reaver','ЖНЕЦ')]:
 h+='<div><strong>'+title+'</strong><div class="heroClip">'
 for f in range(6):
  x,y,w,hh=rects[f'{hero}_walk_{f}'];buf=io.BytesIO();atlas.crop((x,y,x+w,y+hh)).save(buf,format='PNG');data=base64.b64encode(buf.getvalue()).decode()
  h+=f'<img alt="source0.18 {hero} walk frame{f}" src="data:image/png;base64,{data}" style="animation-delay:{(f-6)/11:.8f}s">'
 h+='</div></div>'
h+='</div>'
h+='<h2>ЦВЕТ НЕ ОБЯЗАН КРИЧАТЬ</h2><p>Угольная бирюза и тёплая кость, пыльная сирень, тёмная слива и приглушённая роза. На каждом материале — ступени света, без сглаживания пикселей. Галерея настоящих исходных ресурсов до/после с анимациями всех 15 клипов: <strong>HERO_REVIEW_0_18.html</strong> в комплекте.</p>'
h+=fig('warden-walk-ru.png','Новая походка Стража. Настоящий ввод D в текущей Linux-игре; fixture: seed42/position480,320/1000HP/TimeStop/Orbit5/5предметов. Не естественный забег.')
h+=fig('seer-dash-en.png','Провидец: настоящий Shift-dash, отдельная action-page поза. Герой из v4профиля, постановочная ready-сцена. Не Android и не FPS-замер.')
h+='<h2>АТАКА ДОХОДИТ ДО КОНЦА</h2><p>При высокой скорострельности прежний код снова и снова перезапускал первую часть жеста. Теперь клип завершается, а оружие продолжает стрелять с прежним темпом. Регрессионный тест сначала провалился на0.17; 288 combat-fixtures подтвердили совпадение проверенных боевых хешей и числа снарядов без визуального таймера.</p>'
h+=fig('forest-combat-live-ru.png','Развивающийся бой с AI/директором после явной инъекции elapsed41/Orbit1/1000HP. Обновлённый герой и эффекты; не прохождение с нуля и не controlled performance A/B.')
h+='<h2>ФЛАКОН МОЖНО ОСТАВИТЬ НА ПОТОМ</h2><p>При полном HP лечение остаётся на земле. Несколько флаконов не расходуются после заполнения здоровья. Запас остаётся частью мира, с прежним лимитом предметов и приоритетом сундуков — это не бесконечный инвентарь. Подсказки RU/EN исправлены: сундук выдаёт улучшения/эволюцию, а не XP.</p>'
h+=fig('reaver-journal-compact-ru.png','Новая графика Жнеца и компактный экран сборки960×540. Герой из профиля, параметры сборки подготовлены QA-fixture.')
h+='<aside>Телефон и эмулятор не испытаны. Нет данных AndroidFPS/PSS/нагрева/touch/lifecycle; серверный CPU и softwareVulkan их не заменяют. Новых карт, врагов, оружия, звука и восстановления забега нет. Останки сохранены. Снижение вспышек — частичная настройка, не медицинская гарантия.</aside>'
h+=f'<h2>УСТАНОВКА</h2><p><code>artifacts/emberfield-{V}-arm64-debug.apk</code> · {android["apk_bytes"]/1e6:.1f} МБ · versionCode19 · Android8+ / ARM64 / Vulkan1.1. Тот жеID и сертификат0.6.1+ /0.17; профильv4. Обновлять без удаления для сохранения прогресса; физическое обновление не проверено. APKdevelopment/debug, AABunsigned.</p><p>APK SHA256: <code>{android["apk_sha256"]}</code></p>'
for title,text in [('Завершённая приёмка',md),('Разбор визуала, механик и исследованияVS',(R/'docs/ART_DIRECTION_0_18_RU.md').read_text())]:h+='<details><summary>'+title+'</summary><pre>'+html.escape(text)+'</pre></details>'
h+='<footer><small>Все изображения встроены; обзор работает офлайн. Старыеv17отчёты — история, не текущие доказательства.</small></footer></main></html>'
parts=re.split(r'(<[^>]+>)',h);literal=None
for i,part in enumerate(parts):
 if part.startswith('<'):
  tag=re.match(r'</?(style|pre|code)\b',part)
  if tag:literal=None if part.startswith('</') else tag[1]
 elif literal is None:
  part=re.sub(r'([,:;])(?=[A-Za-zА-Яа-яЁё0-9«])',r'\1 ',part)
  parts[i]=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',part)
(R/'START_HERE.html').write_text(''.join(parts))
print('PASS completed0.18evidence;411tests/55frames/routes/Android;currentreports generated')
