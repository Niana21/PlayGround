#!/usr/bin/env python3
"""Fail closed on missing current-release evidence; generate a factual offline overview."""
from pathlib import Path
import json,re,csv,hashlib,base64,html
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.16'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(name):return list(csv.DictReader((A/name).open()))
counts={}
for kind,want in [('sim',331),('game',58)]:
 t=(A/f'tests-{kind}-v16.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}-v16.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t
assert not (A/'fmt-v16.log').read_text()
for name in ['assets','previews','art-determinism']:assert (A/f'{name}-v16.log').read_text().startswith('PASS')
art=load(A/'art-audit-v16.json');assert len(art['changed_regions'])==20 and art['additional_rgba_bytes']==0
rt={}
for name,want in [('runtime-checks',25),('action-runtime-checks',8),('combat-runtime-checks',2),('effects-runtime-checks',8)]:
 d=load(P/(name+'.json'));assert d['version']=='0.16.0' and len(d['checked'])==want
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
 if name=='effects-runtime-checks':assert d['actual_pointer_toggle_and_disk_save_verified']
android=load(A/'package-integrity-v16.json');assert android['version']=='0.16.0' and android['version_code']==17
assert android['apk_signature_valid'] and android['native_identical'] and android['debug_hooks_absent'] and android['same_signing_certificate_as_0_6_1']
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-0.16.0-arm64-{suffix}')==android[key]
provenance=load(A/'diagnostics-provenance-v16.json');assert provenance['version']=='0.16.0'
for n,digest in provenance['artifacts'].items():assert sha(A/n)==digest,n
routes={}
for name,count in [('isolated',288),('extended',1440)]:
 d=rows('routing-'+name+'-v16.csv');assert len(d)==count and all(x['version']=='0.16.0' and x['arrived']=='true' for x in d);routes[name]=count
matrix=rows('build-matrix-v16.csv');assert len(matrix)==840 and all(x['ticks']=='1800' for x in matrix)
pacing=rows('pacing-v16.csv');assert len(pacing)==96
stress=(A/'stress-v16.log').read_text();blocks=stress.split('EMBERFIELD ')[1:];assert len(blocks)==8
stress_rows=[]
for b in blocks:
 assert b.startswith('0.16.0 ') and 'ticks=9000 simulated_seconds=300' in b and 'panicked' not in b
 m=re.search(r'tick_ms p50=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)',b);assert m
 stress_rows.append(dict(biome=re.search(r'biome=(\w+)',b)[1],**dict(zip(['p50','p95','p99','max'],map(float,m.groups())))))
reg=load(A/'feedback-regression-v16.json');assert reg[0]['exit_code']!=0 and reg[1]['exit_code']==0
report=dict(version='0.16.0',date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=10,art=art,runtime=rt,runtime_frames=sum(rt.values()),routes=routes,build_scenarios=840,mortal_outcomes={k:sum(x['result']==k for x in pacing) for k in ['Won','Lost']},stress=stress_rows,physical_android_tested=False,limits=['Finite fixtures not universal proof','Linuxruntime not phoneFPS/PSS/thermal/lifecycle','Reducedflashes is partial suppression,not medical assurance','No new species,weapons,maps,audio or runrestore;no store signing'])
(A/'improvement-summary-v16.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.16.0 — завершённые проверки

07.12.2026 · versionCode 17 · development APK / unsigned AAB.

## Автоматические проверки

- **{sum(counts.values())} тестов PASS: {counts['sim']} sim + {counts['game']} game; 10 новых.** Форматирование, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Перерисованы 20 областей основного атласа. Разных упакованных кадров: bolt 4/4, blade 4/4, spark 6/6, ring 6/6. Все 580 областей сохранили размеры и размещение.
- Пиксельный RGBA-бюджет трёх страниц — 20.6875 МиБ, увеличение 0 байт. Это не измерение PSS, GPU bandwidth или драйверных аллокаций.
- Повторная генерация всех assets детерминирована. Grid, alpha, palettes, disjoint bounds, glyphs, placeholders и 328 ключей RU/EN — PASS.
- При ограниченном бюджете чисел видимый урон герою имеет приоритет перед критами и обычными попаданиями. Настоящая вырезанная функция 0.15 проваливает новое утверждение; 0.16 проходит. Это небольшой extracted-function harness, не сборка полной игры 0.15.
- Эффекты hit/nova отбираются по реальной видимости и разрастающемуся размеру до применения лимита. Новые эффекты идут раньше старых. Тестируются границы экрана, камера, нулевой бюджет и фильтрация контактных искр при reduced_flashes.
- Проверены загрузка профилей v1–v4 с default=false, roundtrip, сброс настроек без потери прогресса и запрет переключения настройки вне Settings.

## Запущенная игра

**{sum(rt.values())} кадра текущей Linux-версии:**

- 25 обычных map/survey-кадров, восемь карт, RU/EN, компактный и широкий viewport;
- 8 явно постановочных action-fixtures;
- 2 сцены развивающегося боя с настоящими AI и директором;
- 4 showcase-сцены с двумя политиками вспышек и Low/High;
- 4 компактных окна Settings RU/EN.

Хеш каждого кадра записан и перепроверен. Автоматический анализ изображений не доказывает художественное качество. Новая кнопка дополнительно переключается реальным указателем: проверяется немедленное сохранение в файл, обратное переключение и сохранность прежней статистики.

Инъекции раскрыты в JSON-манифестах. Обычные карты: seed42, position480,320, 1000HP. Actions дополнительно используют TimeStop10000, три актора и заданные windup/release. Combat: elapsed41, Orbit1, затем 30 секунд настоящего AI. Showcase: elapsed80, шесть заданных уровней оружия, 1000HP, три местных актора, затем реальные AI/директор и выборы. Standard/reduced имеют независимое wall-time; это не controlled pixel A/B и не естественное прохождение с нуля.

Первоначальный запуск с несовпадающей парой восстановленных X11-библиотек завершался SIGSEGV при вводе, без Rust panic. После замены на согласованные версии та же игра прошла ввод и повторный захват; диагностические логи сохранены. Это проблема Linux-среды, не заявленный исправленный игровой дефект. Screenshot-драйвер ограничен timeout, чтобы исчезнувшее окно не подвешивало проверку.

## Симуляция и нагрузка

- Изолированные маршруты: **288/288**; расширенные: **1440/1440**.
- 840 сценариев сборок; 96 смертных scripted-runs: **{report['mortal_outcomes']['Won']} Won / {report['mortal_outcomes']['Lost']} Lost**.
- 8×300 секунд CPU stress пройдены. Результаты по каждому биому — `artifacts/improvement-summary-v16.json`.

Это конечные fixtures, не доказательство всех seed или законченного баланса. Во время тестов работали другие сборочные процессы; CPU-тайминги не являются чистым performance A/B и не говорят об Android FPS. Исходный боевой sim-код относительно 0.15 не менялся; изменения в `sim/src` ограничены новым полем профиля в save.rs.

## Android

APK: `artifacts/emberfield-0.16.0-arm64-debug.apk`, {android['apk_bytes']} байт.

SHA256: `{android['apk_sha256']}`.

AAB: `artifacts/emberfield-0.16.0-arm64-unsigned.aab`, {android['aab_bytes']} байт, unsigned.

ID: `org.emberfield.prototype.remains`; API26+, target36, ARM64, Vulkan1.1, sensorLandscape.

Подпись APK, CRC, 16 КБ ZIP/ELF alignment, тождественный native в APK/AAB, актуальные встроенные assets/JSON/font/i18n, DEX/JNI immersive bridge и отсутствие QA-hooks — PASS.

Сертификат: `{android['certificate_sha256']}`, тот же 0.6.1+ / 0.15. Не удаляйте прежнюю игру перед обновлением; формат профиля v4 сохранён. Установка-обновление на физическом телефоне здесь **не испытана**.

## Воспроизведение

`scripts/verify.sh`, `check_assets.py`, `check_previews.py`, `review_combat_v16.py`, `check_regressions_v16.py`, диагностические bins, `capture_maps.py`, `check_map_captures.py`, `capture_actions.py`, `capture_combat.py`, `capture_effects.py`, `android.sh`, `check_android.py`, `release_audit_v16.py`, `package.py`, `verify_package.py`.

Галерея и extracted regression-harness требуют исходный ZIP 0.15 с SHA256 из art-audit-v16.json. Генерация текущих assets не требует baseline. В среде нужны Rust1.90, SDK/NDK, JDK21; для runtime — Vulkan, Xvfb, X11-зависимости, xdotool и ImageMagick. SDK, targets, caches и ключи подписи не архивируются. Старые логи v15 — история, не текущие результаты.

## Что не подтверждено

Нет испытаний физического Android или эмулятора, phone FPS/PSS/нагрева, multitouch/Back/focus/surface lifecycle, 16 КБ kernel-device и покрытия 80% устройств. Не заявлены универсальное ускорение, отсутствие всех ошибок, законченный баланс и готовность к магазину.

«Снижение вспышек» — частичное подавление необязательных эффектов, не полное Flash-off и не медицинская гарантия. Предупреждения и опасные снаряды остаются видимыми. Звук и восстановление незавершённого забега не реализованы.

Сохранены контент 0.15 и останки: 3–4 на убийство, cap768, без TTL; толкают герой и живые враги. Подробный разбор: `VISUAL_FEEDBACK_0_16_RU.md`.
'''
(R/'docs/VERIFICATION_0_16_RU.md').write_text(md)
def uri(p,m='image/png'):return 'data:'+m+';base64,'+base64.b64encode(p.read_bytes()).decode()
def fig(n,c):return '<figure><img alt="'+html.escape(c,quote=True)+'" src="'+uri(P/n)+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.16 — Движение без дублей</title><style>*{box-sizing:border-box}body{margin:0;background:#101b24;color:#dce7dc;font:17px/1.8 system-ui}main{max-width:1100px;padding:34px 26px;margin:auto}h1{font-size:clamp(32px,6vw,62px);line-height:1.2;color:#efcc99}h2{color:#70ddc9}small,figcaption{color:#a6beb7;font-size:14px}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}.card{background:#1b3039;padding:22px;border:1px solid #41616b}.n{font-size:34px;color:#efcc99}img{width:100%;height:auto;image-rendering:pixelated;border:1px solid #41616b}figure{margin:24px 0}aside{border-left:4px solid #e3ae91;background:#30282f;padding:18px 24px}pre,code{white-space:pre-wrap;overflow-wrap:anywhere}pre{font:14px/1.8 monospace}a,summary{color:#70ddc9}details{border:1px solid #41616b;padding:18px;margin:18px 0}@media(max-width:650px){.grid{grid-template-columns:1fr}}</style><main><small>EMBERFIELD /0.16.0 /RUST /ANDROID LANDSCAPE /RU+EN</small><h1>ДВИЖЕНИЕ<br>БЕЗ ДУБЛЕЙ.</h1><p>Следующий визуальный проход: настоящая анимация боевых спрайтов, приоритет важной обратной связи и отдельное снижение вспышек.</p>'''
h+=f'<div class="grid"><div class="card"><div class="n">20</div>перерисованных кадров боя, без новых видов, оружия и карт</div><div class="card"><div class="n">{sum(counts.values())}</div>тестов PASS; 10 новых</div><div class="card"><div class="n">+0МиБ</div>к пиксельному RGBA-бюджету атласов; не измерение PSS</div><div class="card"><div class="n">43</div>кадра Linux runtime; инъекции явно раскрыты</div></div>'
h+='<h2>НЕ ЧЕТЫРЕ КОПИИ ОДНОГО КАДРА</h2><p>У снаряда и клинка прежде был 1 уникальный кадр из 4. Теперь — 4 из 4; у контактной вспышки — 6 из 6 вместо 3. Перерисованы и 6 кадров кольца. Атака героя больше не обрывается возвратом к первой позе. Анимированная галерея ресурсов: <strong>COMBAT_REVIEW_0_16.html</strong> в комплекте.</p>'
h+=fig('forest-effects-reduced-ru.png','Настоящий Linux runtime 0.16 · снижение вспышек ВКЛ / High. Showcase: seed42, elapsed80, 1000HP, 6 weapon levels, 3 местных актора; затем реальные AI, директор и выборы. Не естественный забег и не Android FPS.')
h+='<h2>ВАЖНОЕ НЕ ТОНЕТ В ТОЛПЕ</h2><ul><li>При лимите чисел сначала видимый урон герою, затем криты, затем обычные попадания.</li><li>Невидимые hit/nova-вспышки не расходуют лимит видимых; учитывается разрастающийся размер.</li><li>Снижение вспышек убирает контактные искры, яркий hit-tint и dash-afterimages; приглушает nova, frost, bomb и lightning.</li><li>Неизменны урон, опасные снаряды, зоны огня, тела и предупреждения. ScreenShake и атмосферные частицы настраиваются отдельно.</li></ul>'
h+=fig('storm-actions-fixture-ru.png','Настоящий Linux runtime 0.16 · постановочная сцена поз: seed42, position480,320, 1000HP, TimeStop, 3 актора, заданные windup/release. Не естественный бой.')
h+='<aside>«Снижение вспышек» — частичное подавление необязательных эффектов, не полное Flash-off и не медицинская гарантия. Новая настройка по умолчанию выключена; старые профили v1–v4 получают прежний вид. Включение не меняет симуляцию.</aside>'
h+='<div class="grid">'+fig('forest-settings-reduced-compact-ru.png','Настройки 960×540 · RU · снижение вспышек ВКЛ.')+fig('storm-settings-reduced-compact-en.png','Настройки 960×540 · EN · reduced ON / Low.')+'</div>'
h+='<h2>ПРОВЕРЕНО, А НЕ ОБЕЩАНО</h2><p>fmt, строгий Clippy, 389 тестов; 288/288 и 1440/1440 маршрутов; 840 сценариев сборок; 96 смертных scripted-runs; 8×300 с CPU stress. Статическая проверка подписи Android, CRC, assets, native и 16 КБ alignment пройдена. Архивы проверяются после упаковки по хешам каждого файла.</p>'
h+='<aside>Телефон и эмулятор не испытаны. Linux runtime и CPU сервера не подтверждают Android FPS, PSS, нагрев, touch и lifecycle. Универсальное ускорение, готовый баланс, магазинная готовность и «все баги исправлены» не заявлены.</aside>'
h+=f'<h2>УСТАНОВКА</h2><p><code>artifacts/emberfield-0.16.0-arm64-debug.apk</code> · {android["apk_bytes"]/1e6:.1f}МБ · versionCode 17 · Android 8+ / ARM64 / Vulkan 1.1. Тот же ID и сертификат 0.6.1+ / 0.15. Устанавливать без удаления для сохранения профиля; физическое обновление не проверено. APK development/debug, AAB unsigned.</p><p>APK SHA256:<br><code>{android["apk_sha256"]}</code></p>'
for title,text in [('Полная приёмка',md),('Разбор дизайна, VS и ограничений',(R/'docs/VISUAL_FEEDBACK_0_16_RU.md').read_text())]:h+='<details><summary>'+title+'</summary><pre>'+html.escape(text)+'</pre></details>'
h+='<footer><small>07.12.2026 · Все изображения встроены; обзор работает офлайн. Старые отчёты v15 — история, не текущие результаты.</small></footer></main></html>'
(R/'START_HERE.html').write_text(h)
print('PASS completed0.16evidence;389tests/43frames/routes/Android;current reports generated')
