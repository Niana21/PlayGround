#!/usr/bin/env python3
"""Fail closed on completed0.17evidence,then build an offline factual release report."""
from pathlib import Path
import json,re,csv,hashlib,base64,html
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.17';V='0.17.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(n):return list(csv.DictReader((A/n).open()))
counts={}
for k,want in [('sim',338),('game',64)]:
 t=(A/f'tests-{k}-v17.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(k,n);counts[k]=n
 t=(A/f'clippy-{k}-v17.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,k
assert not (A/'fmt-v17.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v17.log').read_text()
for n in ['assets','previews','art-determinism','treasure-parity']:assert (A/f'{n}-v17.log').read_text().startswith('PASS'),n
assert '2 failed' in (A/'treasure-regression-before-v17.log').read_text()
assert '7 passed; 0 failed' in (A/'treasure-regression-after-v17.log').read_text()
assert (A/'treasure-replay-before-v17.csv').read_bytes()==(A/'treasure-replay-after-v17.csv').read_bytes()
assert len((A/'treasure-replay-after-v17.csv').read_text().splitlines())==2305
art=load(A/'art-audit-v17.json');assert len(art['changed_regions'])==5 and len(art['added_regions'])==16 and art['additional_rgba_bytes']==0
rt={}
for name,want in [('runtime-checks',25),('combat-runtime-checks',2),('effects-runtime-checks',8),('treasure-runtime-checks',8)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
 if name=='effects-runtime-checks':assert d['actual_pointer_toggle_and_disk_save_verified']
manual=load(A/'manual-frame-review-v17.json');assert manual['version']==V
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v17.json');assert android['version']==V and android['version_code']==18
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
provenance=load(A/'diagnostics-provenance-v17.json');assert provenance['version']==V
for n,d in provenance['artifacts'].items():assert sha(A/n)==d,n
for n,d in provenance['sim_source'].items():assert sha(R/n)==d,n
routes={}
for name,count in [('isolated',288),('extended',1440)]:
 d=rows(f'routing-{name}-v17.csv');assert len(d)==count and all(x['version']==V and x['arrived']=='true' for x in d);routes[name]=count
matrix=rows('build-matrix-v17.csv');assert len(matrix)==840 and all(x['ticks']=='1800' for x in matrix)
pacing=rows('pacing-v17.csv');assert len(pacing)==96
stress=(A/'stress-v17.log').read_text();blocks=stress.split('EMBERFIELD ')[1:];assert len(blocks)==8
stress_rows=[]
for b in blocks:
 assert b.startswith(V+' ') and 'ticks=9000 simulated_seconds=300' in b and 'panicked' not in b
 m=re.search(r'tick_ms p50=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)',b);assert m
 stress_rows.append(dict(biome=re.search(r'biome=(\w+)',b)[1],**dict(zip(['p50','p95','p99','max'],map(float,m.groups())))))
report=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=13,art=art,runtime=rt,runtime_frames=sum(rt.values()),routes=routes,build_scenarios=840,mortal_outcomes={k:sum(x['result']==k for x in pacing) for k in ['Won','Lost']},stress=stress_rows,reward_parity_states=2304,physical_android_tested=False,limits=['Finite fixtures not universal proof','Linuxruntime not phoneFPS/PSS/thermal/lifecycle','Reducedflashes is partial suppression,not medical assurance','No new species,weapons,maps,audio or runrestore;no store signing'])
(A/'improvement-summary-v17.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD0.17.0 — завершённые проверки

VersionCode18 · development APK / unsigned AAB.

## Код и ресурсы

- **{sum(counts.values())} теста PASS: {counts['sim']} sim + {counts['game']} game**,13 новых. fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Два новых теста воспроизводят затирание списка одновременных сундуков на0.16:0passed/2failed. После исправления все7treasure-регрессий проходят. Награды раньше выдавались; терялся именно предыдущий feedback.
- Проверены сброс следующего пакета,32сундука/не более160наград,заморозка Choosing,баны/активированные эволюции,чистота запроса готовности без расхода RNG. UI-тесты:эволюция не первая в списке,агрегация/лимит строк,пустой список;RU/EN. Рендер-тесты:пауза/5fps/фазаID/reduced.
- Пять перерисованных предметов × четыре разных упакованных кадра + статичный знак готового рецепта.596disjoint regions вместо580,но та же страница2048×1728 и прежние координаты всех областей.
- RGBA трёх страниц20.6875МиБ,+0байт. Это не PSS. Повторная генерация ресурсов детерминирована;grid/alpha/bounds/font/i18n/placeholders/previewcards — PASS.
- **2304 состояния одиночных сундуков побайтно совпали с полной sim0.16**:64seed ×3сборки ×12сундуков. Варьируются ранги шести принадлежащих пассивов;сравниваются список наград,угли,эволюции и Player. Ограниченный replay,не все RNG-состояния. В обоих исполнялся один и тот же исходник treasurereplay.rs,скопированный в извлечённый baseline. Исходный ZIP0.16 SHA256:{art['baseline_source_sha256']}.

## Запущенная игра

**{sum(rt.values())} текущих Linux-кадра**:25обычных map/survey/pause,2развивающегося боя,8showcase/settings и8новых treasure-fixtures. Хеши файлов проверены. Не Android и не художественная оценка автоматом.

QA-инъекции раскрыты в JSON:обычные карты seed42/position480,320/1000HP;combat elapsed41/Orbit1,затем реальные AI;showcase elapsed80/6уровней/3актора. Treasure:TimeStop10000/отключённые естественные спавны/1000HP;ready Orbit5/magnet118 и5предметов;blocked стартовая сборка;batch3сундука/2готовых рецепта;full32сундука/6оружийrank5/6принадлежащих пассивов/введённые вспомогательные пороги. Награды выдаёт настоящий collector. Это не естественное прохождение. Настройки reduced переключаются реальным указателем;проверены запись на диск и сохранность прежней статистики.

## Симуляция

288/288изолированных и1440/1440расширенных маршрутов;840сценариев сборок;96смертных scripted-runs:{report['mortal_outcomes']['Won']}Won/{report['mortal_outcomes']['Lost']}Lost.8×300секунд CPUstress — PASS. Во время теста работали сборки:тайминги не чистое performanceA/B и не phoneFPS. ДиагностическиеCSV/логи имеют суффиксv17;старыеv16 — история.

## Android

APK:`artifacts/emberfield-{V}-arm64-debug.apk`,{android['apk_bytes']}байт.

SHA256:`{android['apk_sha256']}`.

AAB:`artifacts/emberfield-{V}-arm64-unsigned.aab`,{android['aab_bytes']}байт,unsigned.

ID`org.emberfield.prototype.remains`;API26+/target36/ARM64/Vulkan1.1/sensorLandscape. ПодписьAPK,CRC,16КБ ZIP/ELF alignment,тождество nativeAPK/AAB,актуальные embeddedassets/font/JSON/i18n,immersiveDEX/JNI,отсутствиеQA-hooks — PASS.

Сертификат`{android['certificate_sha256']}` — тот же0.6.1+ и0.16. Профильv4 сохранён. Обновлять без удаления старой игры для сохранения профиля;физическая установка-обновление не испытана.

## Воспроизведение и ограничения

`scripts/verify.sh`,`check_assets.py`,`check_previews.py`,`review_pickups_v17.py`,`treasurereplay`(baseline/current),diagnosticbins,`capture_maps.py`,`check_map_captures.py`,`capture_combat.py`,`capture_effects.py`,`capture_treasure.py`,`android.sh`,`check_android.py`,`release_audit_v17.py`,`package.py`,`verify_package.py`. Галерея требует сохранённыйsourceZIP0.16с указаннымSHA256;генератор ресурсов его не требует. НужныRust1.90,SDK/NDK,JDK21;дляruntime Vulkan/Xvfb/xdotool/ImageMagick. Ключи подписи/SDK/targets/caches не архивируются.

Нет физическогоAndroid/эмулятора,phoneFPS/PSS/нагрева,multitouch/Back/focus/surface lifecycle,испытания16КБkernel-device/покрытия80%устройств. Не заявлены универсальное ускорение,готовый баланс,магазинная готовность или отсутствие всех ошибок. Звук/восстановление забега не добавлены. ReducedFlashes — частичное подавление,не полноеFlash-off и не медицинская гарантия. Останки3–4наубийство/cap768/noTTL/расталкивание сохранены. Разбор:`PICKUPS_AND_TREASURE_0_17_RU.md`.
'''
(R/'docs/VERIFICATION_0_17_RU.md').write_text(md)
def fig(n,c):
 data=base64.b64encode((P/n).read_bytes()).decode();return '<figure><img alt="'+html.escape(c,quote=True)+'" src="data:image/png;base64,'+data+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.17 — Читаемые награды</title><style>*{box-sizing:border-box}body{overflow-wrap:anywhere;margin:0;background:#101b24;color:#dce7dc;font:17px/1.8 system-ui}main{max-width:1100px;padding:32px 24px;margin:auto}h1{font-size:clamp(32px,6vw,62px);line-height:1.2;color:#efcc99}h2{color:#70ddc9}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}.card{background:#1b3039;padding:22px}.n{font-size:38px;color:#efcc99}figure{margin:26px 0}img{width:100%;height:auto;image-rendering:pixelated}figcaption,small{color:#a6beb7;font-size:14px}aside{border-left:4px solid #efcc99;background:#263943;padding:20px}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:14px/1.8 system-ui}code{overflow-wrap:anywhere}details{margin:24px 0}@media(max-width:650px){.grid{grid-template-columns:1fr}}</style><main><small>EMBERFIELD /0.17.0 /ANDROID +RUST /RU·EN</small><h1>ПРЕДМЕТЫ ЖИВУТ.<br>НАГРАДЫ НЕ ТЕРЯЮТСЯ ИЗ ВИДА.</h1><p>Продолжение приоритета «Визуал и анимации»:пять обновлённых предметов,правдивый знак готовой эволюции и исправление затирания списка наград при одновременном подборе сундуков.</p>'''
h+=f'<div class="grid"><div class="card"><div class="n">5×4</div>разных кадров предметов +1статичный знак</div><div class="card"><div class="n">{sum(counts.values())}</div>тестаPASS,13новых</div><div class="card"><div class="n">+0МиБ</div>к RGBAбюджету атласов,не PSS</div><div class="card"><div class="n">2304</div>состояния сундуков совпали с0.16</div></div>'
h+='<h2>ГОТОВ РЕЦЕПТ,А НЕ «ПОВЕЗЁТ»</h2><p>Знак над сундуком появляется только когда текущая сборка допускает эволюцию. Баны и уже активированные формы учитываются. Крышка остаётся закрытой до сбора;цвет и блик не выдают случайную редкость. Галерея настоящих исходных спрайтов0.16→0.17: <strong>PICKUP_REVIEW_0_17.html</strong> в комплекте.</p>'
h+=fig('treasure-ready-gameplay-ru.png','Текущая Linux-игра:постановочная ready-сцена,Orbit5/magnet118/5предметов/TimeStop. Не естественный забег;не AndroidFPS.')
h+='<h2>НЕ ТОЛЬКО ПОСЛЕДНИЙ СУНДУК</h2><p>Раньше каждый сундук стирал предыдущий список интерфейса,хотя сами награды выдавались. Теперь пакет сохраняется целиком;HUD сначала показывает эволюцию,а экран сборки группирует награды и выводит итоги. Два теста провалились на старом коде;исправление проходит семь treasure-регрессий.</p>'
h+=fig('treasure-batch-build-compact-ru.png','3сундука через настоящий collector;2рецепта подготовлены QA-инъекцией. Экран сборки960×540/RU;не естественное развитие сборки.')
h+=fig('treasure-full-build-compact-en.png','Стресс читаемости:32сундука через настоящий collector,6оружий/пассивы/пороги заданы fixture. СводкаEN960×540,Low/reduced. Не обычный темп игры.')
h+='<h2>ДВИЖЕНИЕ БЕЗ ЛИШНЕГО МЕРЦАНИЯ</h2><p>Анимации5fps привязаны ко времени симуляции и останавливаются на паузе. При «Снижении вспышек» предметы используют первый кадр,но знак готового рецепта не исчезает. Внутри прежних слотов помещены15дополнительных кадров и знак;новых текстурных страниц нет.</p>'
h+=fig('forest-combat-live-ru.png','Реальный развивающийся Linux-бой с AI/директором после инъекции elapsed41/Orbit1/1000HP. Не забег с нуля и не performanceA/B.')
h+='<aside>Ограничения:телефон/эмулятор не испытаны;нет данных AndroidFPS/PSS/нагрева/touch/lifecycle. Снижение вспышек — частичная настройка,не медицинская гарантия. Нет новых видов/оружия/карт,звука и восстановления забега. Останки сохранены.</aside>'
h+=f'<h2>УСТАНОВКА</h2><p><code>artifacts/emberfield-{V}-arm64-debug.apk</code> · {android["apk_bytes"]/1e6:.1f}МБ · versionCode18 · Android8+/ARM64/Vulkan1.1. Тот жеID/сертификат0.6.1+ и0.16;профильv4. Обновлять без удаления;физическое обновление не проверено. APKdevelopment/debug,AABunsigned.</p><p>SHA256:<code>{android["apk_sha256"]}</code></p>'
for title,text in [('Завершённая приёмка',md),('Изменения,исследованиеVS,ограничения',(R/'docs/PICKUPS_AND_TREASURE_0_17_RU.md').read_text())]:h+='<details><summary>'+title+'</summary><pre>'+html.escape(text)+'</pre></details>'
h+='<footer><small>Все изображения встроены;обзор работает офлайн. Старыеv16отчёты — история,не текущие доказательства.</small></footer></main></html>'
# Typography pass on visible prose only; keep CSS, code paths, hashes and raw reports intact.
parts=re.split(r'(<[^>]+>)',h);literal=None
for i,part in enumerate(parts):
 if part.startswith('<'):
  tag=re.match(r'</?(style|pre|code)\b',part)
  if tag:literal=None if part.startswith('</') else tag[1]
 elif literal is None:
  part=re.sub(r'([,:;])(?=[A-Za-zА-Яа-яЁё0-9«])',r'\1 ',part)
  part=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',part)
  parts[i]=part
h=''.join(parts)
(R/'START_HERE.html').write_text(h)
print('PASS completed0.17evidence;402tests/43frames/routes/Android;currentreports generated')
