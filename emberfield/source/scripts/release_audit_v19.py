#!/usr/bin/env python3
"""Fail-closed current release evidence; historical reports never satisfy gates."""
from pathlib import Path
import json,re,csv,hashlib,base64,html,io
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.19';V='0.19.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(n):return list(csv.DictReader((A/n).open()))
counts={}
for kind,want in [('sim',355),('game',66)]:
 t=(A/f'tests-{kind}-v19.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}-v19.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,kind
assert not (A/'fmt-v19.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v19.log').read_text()
for n in ['assets','previews','art-review','art-determinism','animation-parity','compatibility']:assert (A/f'{n}-v19.log').read_text().startswith('PASS'),n
before=(A/'intent-before-v19.log').read_text();assert '0 passed; 2 failed' in before and 'stale spitter warning' in before
assert '7 passed; 0 failed' in (A/'intent-after-v19.log').read_text()
assert (A/'animation-replay-before-v19.csv').read_bytes()==(A/'animation-replay-after-v19.csv').read_bytes()
assert len(rows('animation-replay-after-v19.csv'))==288
art=load(A/'art-audit-v19.json');assert len(art['main_changed'])==72 and len(art['action_changed'])==28 and len(art['clips'])==26 and art['additional_rgba_bytes']==0
rt={}
for name,want in [('runtime-checks',25),('combat-runtime-checks',2),('effects-runtime-checks',8),('treasure-runtime-checks',8),('hero-runtime-checks',12),('intent-runtime-checks',18),('action-runtime-checks',3)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want,(name,len(d['checked']))
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
 if name=='effects-runtime-checks':assert d['actual_pointer_toggle_and_disk_save_verified']
manual=load(A/'manual-frame-review-v19.json');assert manual['version']==V and len(manual['files'])>=20 and manual['pointer_banish_other_cards_visually_verified']
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v19.json');assert android['version']==V and android['version_code']==20
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign','launcher_icon_pixels_match_source']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
provenance=load(A/'diagnostics-provenance-v19.json');assert provenance['version']==V
for n,d in provenance['artifacts'].items():assert sha(A/n)==d,n
for n,d in provenance['sim_source'].items():assert sha(R/n)==d,n
verified=load(A/'verified-source-v19.json')
for n,d in verified.items():assert sha(R/n)==d,n
for name,count in [('isolated',288),('extended',1440)]:
 d=rows(f'routing-{name}-v19.csv');assert len(d)==count and all(x['version']==V and x['arrived']=='true' for x in d),name
matrix=rows('build-matrix-v19.csv');assert len(matrix)==840 and all(x['ticks']=='1800' for x in matrix)
pacing=rows('pacing-v19.csv');assert len(pacing)==96
stress=(A/'stress-v19.log').read_text();blocks=stress.split('EMBERFIELD ')[1:];assert len(blocks)==8
for b in blocks:assert b.startswith(V+' ') and 'ticks=9000 simulated_seconds=300' in b and 'panicked' not in b
bench=(A/'flame-benchmark-v19.log').read_text();measurements=[dict(count=int(n),spread=float(s),linear_us=int(a),fused_us=int(b)) for n,s,a,b in re.findall(r'count=(\d+) spread=([\d.]+) linear_us=(\d+) fused_us=(\d+)',bench)];assert len(measurements)==12 and '1 passed; 0 failed' in bench
report=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=10,art=art,runtime=rt,runtime_frames=sum(rt.values()),combat_parity_cases=288,combat_parity_ticks=25920,routes=dict(isolated=288,extended=1440),build_scenarios=840,mortal_outcomes={k:sum(x['result']==k for x in pacing) for k in ['Won','Lost']},flame_cpu_microbenchmark=measurements,physical_android_tested=False,limits=['Finitefixtures/hashcomparisonnotuniversalproof','ConcurrentbuildCPUtimesnotcontrolledA-BorphoneFPS','Frozenenemyactionstatesareinjected','No newmaps/enemytypes/weapons/audio/runrestore/storesigning'])
(A/'improvement-summary-v19.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.19.0 — завершённые проверки

VersionCode 20 · development/debug APK · unsigned AAB.

## Код и регрессии

**{sum(counts.values())} тестов PASS: {counts['sim']} sim + {counts['game']} game**, 10 новых относительно 0.18. Отдельный ignored CPU-микрозамер запущен явно и прошёл; он не прибавлен к общему числу. fmt, строгий Clippy обоих crates со всеми targets и desktop build — PASS.

На коде 0.18 воспроизведены зависшее предупреждение плевальщика вне дальности 650 и замена других карт при изгнании. Первый случай — дефект; второй — намеренная смена дизайна. Сохранены логи 0/2 fail → 7/7 pass.

Новые проверки:
- 7 integration-тестов: предупреждение, точечное изгнание и пауза, исчерпание замен и fallback, недопустимые запросы, 384 сочетания seed/index с уникальными допустимыми картами, все состояния шести рецептов и фактический параметр вместо ранга пассива.
- 2 unit-теста поиска: 576 запросов в плотных и разреженных сценах, отрицательные координаты, отсутствие цели, строгая граница 420 и равные расстояния.
- 1 game-тест локализованных подписей всех шести рецептов на RU/EN.

**288 baseline/current боевых сценариев × 90 ticks = 25 920 ticks**: совпали последовательностные хеши Player без attack_flash, врагов, снарядов, зон, дуг, фазы, убийств и число разных ID снарядов. Это конечная hash-регрессия, не сравнение всего Game и не доказательство всех возможных состояний.

## Ресурсы

**100 обновлённых кадров в 26 клипах**: 48 кадров шести базовых видов перерисованы; ещё 52 кадра шести региональных видов доработаны по материалам, шагу и деталям. Из них 72 main и 28 action кадров. Региональные виды входят в обычные волны леса, пустыни и крипты; базовые шесть не входят в текущий обычный пул волн и проверены отдельно. Это не полная перерисовка всех 12 видов. Уникальность кадров проверена после упаковки. 596 main + 112 actions областей, прежние размеры и координаты. Все остальные кадры, герои, предупреждения, environment, terrain и launcher совпадают с доставленной 0.18.

RGBA трёх страниц — 20.6875 МиБ, прирост 0 байт. Это арифметика ресурсов, не PSS. Повторная генерация детерминирована; pixel-grid, alpha, bounds, disjoint, font, i18n, placeholders и preview-cards — PASS.

Галерея `ENEMY_REVIEW_0_19.html` использует настоящий sourceZIP 0.18 с SHA256 `{art['baseline_source_sha256']}`. Галерея — демонстрация ресурсов, не видеозапись игры.

## Настоящая Linux-игра

**{sum(rt.values())} текущих кадров**: 25 map/survey/pause, 2 развивающегося боя, 8 settings/effects, 8 treasure, 12 hero 18 core/evolution/level и 3 региональные action-сцены. Размеры и SHA256 проверены; значимые кадры осмотрены отдельно, в том числе компактные 960×540, RU/EN, Low/reduced и действие изгнания указателем. Хеши не доказывают художественное качество.

QA-инъекции раскрыты в JSON рядом с кадрами:
- Карты: seed 42 (env 41 + start increment), позиция 480,320, 1000 HP.
- Бой: elapsed 41, Orbit I, затем настоящий AI и директор.
- Герои и сундуки: TimeStop 10000 и подготовленные сборки.
- Core: шесть акторов, 10000 HP врагов, damage 0. В walk-сцене speed 0, attack_clock 10000, без TimeStop: видны исходные цвета и текущая анимация. Для подготовки/выпуска — TimeStop 10000, windup 0.3 или action_left 0.16 заданы явно и заморожены. Это проверка texture-page, **не естественной достижимости атаки**.
- Evolution: ранги, параметры, banned/active подготовлены для проверки UI, а не заработаны в забеге.
- Региональные action-сцены: пары леса/пустыни/крипты и их боссы с явными windup/action_left и TimeStop; это проверка текстур, не естественная атака.
- Level: XP 11; настоящее меню и действие указателем.

Такие сцены не объявляются естественными прохождениями или замерами phone FPS.

## Поиск цели и нагрузка

Однопроходный поиск цели огня вычисляет расстояние один раз, сохраняя строгий радиус, пропуск мёртвых и первую цель при равенстве. Вариант с spatial grid отклонён по CPU-замеру как более дорогой (`flame-grid-rejected-v19.log`).

Итоговый замер: 12 сцен, 20 000 запросов на метод, `flame-benchmark-v19.log`. Параллельно строились другие targets: результаты шумные, выигрыш зависит от сцены. Это не чистое A/B, не гарантия ускорения на всех данных и не FPS. Сцена 1024 специально повышает max_enemies до 1100, выше штатного 900.

288/288 изолированных и 1440/1440 расширенных маршрутов; 840 сценариев сборок; 96 scripted-runs: **{report['mortal_outcomes']['Won']} Won / {report['mortal_outcomes']['Lost']} Lost**. Восемь CPU-stress сцен по 300 секунд — PASS. Не доказаны универсальный баланс и отсутствие ошибок.

## Android и совместимость

APK: {android['apk_bytes']} байт, `artifacts/emberfield-{V}-arm64-debug.apk`.

SHA256: `{android['apk_sha256']}`.

AAB: {android['aab_bytes']} байт, `artifacts/emberfield-{V}-arm64-unsigned.aab`, unsigned.

SHA256: `{android['aab_sha256']}`.

ID `org.emberfield.prototype.remains`; API 26+, target 36, ARM64, Vulkan 1.1, sensorLandscape. Подпись, CRC, 16-КБ ZIP/ELF alignment, тождество native APK/AAB, embedded assets/font/JSON/i18n/launcher, immersive DEX/JNI и отсутствие debug QA hooks — PASS.

Сертификат `{android['certificate_sha256']}` — прежний, от 0.6.1+ до 0.18. Профиль v4; save.rs байт-идентичен 0.18; Cargo.lock отличается только двумя workspace versions. Обновлять без удаления. Физическая установка-обновление не испытана. Ключи подписи, SDK, NDK, targets и кеши не архивируются.

## Воспроизведение и пределы

Rust 1.90 / Bevy 0.17.3. Команды и инструменты:
- `scripts/verify.sh`, `check_assets.py`, `check_previews.py`, `review_enemies_v19.py`;
- `cargo test --release -p emberfield-sim --lib search_microbenchmark -- --ignored --nocapture`;
- baseline/current `animationreplay`, `routingcheck`, `buildcheck`, `pacingcheck`, `simcheck --stress --seconds 300 --biome NAME` для восьми карт;
- `capture_intent_v19.py`, `capture_maps.py`, `capture_combat.py`, `capture_effects.py`, `capture_treasure.py`, `capture_heroes.py`, `check_map_captures.py`;
- `android.sh`, `check_android.py`, `release_audit_v19.py`, `check_offline_v19.py`, `package.py`, `verify_package.py`.

Нужны JDK 21 / Android SDK 36 / NDK 28.2, а для runtime — Vulkan, Xvfb, xdotool, ImageMagick. Галерея требует baseline ZIP 0.18 с указанным SHA; генератор текущих assets его не требует. Разбор решений: `DEVELOPMENT_0_19_RU.md`.

Нет физического Android/эмулятора, данных FPS/PSS/нагрева, multitouch, Back/focus/surface lifecycle, испытаний 16-КБ kernel-device или охвата 80% устройств. Нет магазинной подписи, звука, восстановления забега, новых карт, видов врагов или оружия. Reduced Flashes частичен, не медицинская гарантия. Останки 3–4 на убийство, cap 768, без TTL, расталкивание сохранены.

Старые отчёты — история. CRC и все member-хеши архивов проверяются после упаковки; внешний PACKAGE-REPORT не включается внутрь самого себя.
'''
(R/'docs/VERIFICATION_0_19_RU.md').write_text(md)
def fig(n,c):
 data=base64.b64encode((P/n).read_bytes()).decode();return '<figure><img alt="'+html.escape(c,quote=True)+'" src="data:image/png;base64,'+data+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.19 — Характер угрозы</title><style>*{box-sizing:border-box}body{margin:0;background:#15222c;color:#d6d6c6;font:17px/1.8 system-ui;overflow-wrap:anywhere}main{max-width:1100px;padding:32px 24px;margin:auto}h1{font-size:clamp(32px,6vw,62px);line-height:1.15;color:#d1b59e}h2{color:#a1b7b0}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}.card{background:#243743;padding:22px}.n{font-size:38px;color:#d1b59e}figure{margin:26px 0}img{width:100%;height:auto;image-rendering:pixelated}figcaption,small{color:#a3abb1;font-size:14px}aside{border-left:3px solid #c4a580;background:#243440;padding:20px}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:14px/1.8 system-ui}details{margin:24px 0}.actors{display:flex;gap:16px;flex-wrap:wrap}.clip{position:relative;width:144px;height:180px;background:#263844}.clip img{position:absolute;inset:0;width:100%;height:100%;opacity:0;animation:walk .857142857s steps(1) infinite}@keyframes walk{0%{opacity:1}16.666667%{opacity:0}100%{opacity:0}}.paused .clip img{animation-play-state:paused}button{font:inherit;padding:10px 18px;background:#a5b9ad;color:#15222c;border:0;cursor:pointer}@media(prefers-reduced-motion:reduce){.clip img{animation-play-state:paused}}@media(max-width:650px){.grid{grid-template-columns:1fr}}</style><main><small>EMBERFIELD /0.19.0 / ANDROID + RUST / RU · EN</small><h1>ХАРАКТЕР УГРОЗЫ.<br>ОСМЫСЛЕННЫЙ ВЫБОР.</h1><p>Противника легче различить по фигуре и жесту. Изгнание больше не отнимает другие карты. Рецепт объясняет, чего именно не хватает. Комплексная доработка без обещаний полной перерисовки или универсального ускорения.</p>'''
h+=f'<div class="grid"><div class="card"><div class="n">100</div>обновлённых кадров в26клипах:48перерисованы,52доработаны</div><div class="card"><div class="n">{sum(counts.values())}</div>тестов PASS,10новых</div><div class="card"><div class="n">+0 МиБ</div>к RGBA-бюджету страниц, не PSS</div><div class="card"><div class="n">{sum(rt.values())}</div>кадров настоящей Linux-игры с раскрытыми QA-инъекциями</div></div><h2>ШЕСТЬ РЕГИОНАЛЬНЫХ ВИДОВ</h2><p><small>Ниже настоящие текущие кадры ресурсов7fps, не запись игры. До/после и все26клипов — в ENEMY_REVIEW_0_19.html.</small></p><button onclick="document.body.classList.toggle(\'paused\')">Пауза / продолжить</button><div class="actors">'
atlas=Image.open(R/'assets/sprites/atlas.png');rects=load(R/'assets/sprites/atlas.json')
for kind in ['briarling','spore_archer','glass_scarab','dune_oracle','ossuary_guard','grave_scribe']:
 h+='<div><strong>'+kind.upper()+'</strong><div class="clip">'
 for f in range(6):
  x,y,w,hh=rects[f'{kind}_{f}'];buf=io.BytesIO();atlas.crop((x,y,x+w,y+hh)).save(buf,format='PNG');data=base64.b64encode(buf.getvalue()).decode()
  h+=f'<img alt="source0.19 {kind} walk frame{f}" src="data:image/png;base64,{data}" style="animation-delay:{(f-6)/7:.8f}s">'
 h+='</div></div>'
h+='</div><p>Угольная зелень, пыльная слива и сланцевый синий. Детали сохраняют жёсткую пиксельную сетку; мягкость создают оттенки, а не размытие.27других видов врагов и карты не менялись. Дополнительно перерисованы шесть прежних базовых видов; они не входят в текущие обычные волны.</p>'
h+=fig('forest-actions-fixture-ru.png','Доработанные региональные виды леса и прежний босс в настоящей Linux-игре. Явный fixture:1000HP героя/TimeStop10000/заданные windup и action_left. Не естественная атака и не Android.')
h+='<h2>ИЗГНАНИЕ — НЕ ПЕРЕБРОС</h2><p>Меняется только выбранная карта. Остальные остаются. Если замены нет, убирается одна карта; когда не осталось ни одной — лечение и угли. Заряды и пауза выбора сохраняют прежние правила.</p>'
h+=fig('level-banish-after-ru.png','Настоящее меню после действия указателем. XP11 задан для вызова выбора; остальные карты проверены по кадрам до/после и unit/integration-тестами.')
h+='<h2>ПОНЯТНО, ЧТО СОБИРАТЬ ДАЛЬШЕ</h2><p>Ранг N/5, недостающий параметр, готовность к сундуку, закрытый изгнанием путь или уже активная эволюция. Учитываются реальные характеристики героя, а не только ранги пассивных предметов. Сами рецепты не менялись.</p>'
h+=fig('evolution-blocked-compact-ru.png','960×540: закрытый изгнанием путь, а не абстрактное «соберите условия». Ранги, support-значения и banned подготовлены QA-fixture, не заработаны в забеге.')
h+='<h2>ПРОВЕРЯТЬ, А НЕ ПРЕДПОЛАГАТЬ</h2><p>Исправлено зависающее предупреждение плевальщика после выхода из дальности. Поиск огненной цели сведён к одному проходу; вариант с пространственной сеткой отклонён по CPU-замеру как более дорогой. Измерение одной функции не доказывает ускорение кадра.</p>'
h+=fig('forest-combat-live-ru.png','Бой с настоящим AI и директором после инъекции elapsed41/Orbit1/1000HP. Не естественное прохождение с нуля, не controlled performance A/B.')
h+='<aside>На телефоне и эмуляторе не испытано. Нет данных AndroidFPS/PSS/нагрева/touch/lifecycle. Нет новых карт, видов врагов, оружия, звука и восстановления забега. Останки сохранены; снижение вспышек частичное, не медицинская гарантия.</aside>'
h+=f'<h2>УСТАНОВКА</h2><p><code>artifacts/emberfield-{V}-arm64-debug.apk</code> · {android["apk_bytes"]/1e6:.1f}МБ · versionCode20 · Android8+ / ARM64 / Vulkan1.1. ПрежниеID/сертификат0.6.1+/0.18, профильv4. Обновлять без удаления; физическое обновление не испытано. APKdevelopment/debug, AABunsigned.</p><p>APK SHA256: <code>{android["apk_sha256"]}</code></p>'
for title,text in [('Завершённая приёмка',md),('Разбор визуала, механик и изучения VS',(R/'docs/DEVELOPMENT_0_19_RU.md').read_text())]:h+='<details><summary>'+title+'</summary><pre>'+html.escape(text)+'</pre></details>'
h+='<footer><small>Все изображения встроены, обзор работает офлайн. Отчёты v18 и старше — история.</small></footer></main></html>'
parts=re.split(r'(<[^>]+>)',h);literal=None
for i,part in enumerate(parts):
 if part.startswith('<'):
  if re.match(r'</?(style|pre|code)\b',part):literal=None if part.startswith('</') else 'literal'
 elif literal is None:
  part=re.sub(r'([,:;])(?=[A-Za-zА-Яа-яЁё0-9«])',r'\1 ',part)
  parts[i]=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',part)
(R/'START_HERE.html').write_text(''.join(parts))
print('PASS completed0.19evidence;421tests/76frames/routes/Android;currentreports generated')
