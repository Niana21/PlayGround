#!/usr/bin/env python3
"""Fail closed on CURRENT evidence; generate self-contained release overview."""
from pathlib import Path
import json,re,hashlib,base64,io,html
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.20';V='0.20.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def uri(p):return 'data:image/png;base64,'+base64.b64encode(p.read_bytes()).decode()
counts={}
for kind,want in [('sim',366),('game',68)]:
 t=(A/f'tests-{kind}-v20.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}-v20.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,kind
assert not (A/'fmt-v20.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v20.log').read_text()
for n in ['assets','previews','art-review','art-determinism','compatibility']:assert (A/f'{n}-v20.log').read_text().startswith('PASS'),n
assert 'full_loot_pool_does_not_guide_to_an_unbreakable_supply ... FAILED' in (A/'guide-before-v20.log').read_text()
assert 'Back footer clipped/missing' in (A/'layout-before-v20.log').read_text()
layout=load(A/'build-layout-v20.json');assert layout['version']==V and len(layout['checked'])==16
for d in layout['checked']:assert sha(P/d['file'])==d['sha256']
art=load(A/'art-audit-v20.json');assert len(art['main_changed'])==108 and len(art['action_changed'])==52 and len(art['clips'])==44 and art['additional_rgba_bytes']==0
for n,d in load(A/'art-determinism-v20.json')['files'].items():assert sha(R/n)==d,n
assert (A/'animation-baseline-v19-for-v20.csv').read_bytes()==(A/'animation-replay-v20.csv').read_bytes()
assert (A/'treasure-baseline-v19-for-v20.csv').read_bytes()==(A/'treasure-replay-v20.csv').read_bytes()
diag=load(A/'diagnostics-v20.json');assert diag['version']==V
for n,d in diag['artifacts'].items():assert sha(A/n)==d,n
rt={}
for name,want in [('runtime-checks',25),('combat-runtime-checks',2),('effects-runtime-checks',8),('treasure-runtime-checks',8),('hero-runtime-checks',12),('regional-runtime-checks',39)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want,(name,len(d['checked']))
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
 if name=='effects-runtime-checks':assert d['actual_pointer_toggle_and_disk_save_verified']
manual=load(A/'manual-frame-review-v20.json');assert manual['version']==V and len(manual['files'])>=16 and manual['pointer_plan_verified'] and manual['healing_target_and_map_verified']
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v20.json');assert android['version']==V and android['version_code']==21
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign','launcher_icon_pixels_match_source']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
for n,d in load(A/'verified-source-v20.json').items():assert sha(R/n)==d,n
summary=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=13,art=art,runtime=rt,runtime_frames=sum(rt.values()),diagnostics=diag,physical_android_tested=False,limits=['Finite fixtures, not universal proof','Linux debug render fixtures are injected; not phone FPS','No physical Android/touch/lifecycle/thermal validation','No new maps,enemy types,weapons,audio,run restore,store signing'])
(A/'improvement-summary-v20.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.20.0 — итоговая перепроверка

VersionCode21 · debug APK · unsigned AAB.

- **{sum(counts.values())} теста PASS:** {counts['sim']} sim + {counts['game']} game, на13 больше0.19.
- fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Ошибка указателя при32предметах воспроизведена на старом коде, новая регрессия PASS.
- План: шесть рецептов, отсутствие влияния на RNG выдачи, отсутствующие компоненты,
  блокировка поддержки, готовый приоритет сундука, unready fallback, один рецепт/сундук,
  guarded UI action/toggle/page/reset, неизменность сериализованного профиля.
- Навигация:96seed/позиций с отрицательными координатами; правильное содержимое сосуда,
  использованные клетки/лимиты, порог50%, ближайшее лечение, полный пул, маркер/маршрут.
- Индекс карты:64конфигурации ×561клетка относительно наивного эталона.
- Исправлено вытеснение нижней кнопки после32сундуков: сохранён ошибочный кадр,
  пиксельный тест fail→pass и16финальных экранов сборки с видимым Back.
- **288боевых сценариев ×90ticks =25920ticks**, baseline0.19/current совпали побайтно CSV
  последовательностных хешей боевого состояния; attack_flash/целый Game не сравниваются.
- **2304подбора сундуков** без закреплённого плана: baseline0.19/current CSV совпали побайтно.
-1440изолированных маршрутов,840сборок по1800ticks,96скриптовых смертных забегов — PASS.
  Исходы: {diag['pacing_outcomes']}. Не человеческий баланс-плейтест.
-8биомов ×300s/9000ticks stress. Герой неуязвим; desktop CPU, не телефонный FPS.
-160доработанных кадров/44клипа; все остальные области/размеры сохранены; +0RGBA.
- Детерминированная регенерация46ресурсов и проверки шрифтов/RU/EN/карт/атласов — PASS.
- **{sum(rt.values())}кадров Linux:** {rt}. Это кадры настоящих окон, не мокапы.
  Региональные позы/готовность сборки/лечение инжектированы для изоляции проверок.
  Настоящее нажатие на кнопку плана проверено просмотром до/после; компактные RU/EN,
  карты и обычные сцены также осмотрены. Семантические отметки привязаны к SHA кадров.
- Android:CRC/APKподпись/16Kzipalign/ELF/DEX+JNI/актуальные встроенные ресурсы/
  отсутствие smoke hooks/APK=AABnative — PASS. Сертификат0.6.1+ прежний, код21.
- save.rs/profilev4/Java-shell не менялись; Cargo.lock только версии двух своих crates;
  Gradle только версии, manifest только launcher label. Это статическая совместимость.

## Ограничения

Физический телефон/эмулятор Android, обновление поверх установленной игры, touch,
suspend/resume, PSS/FPS/нагрев не проверялись. Сборка APK не доказывает их работоспособность.
AAB не подписан для магазина. Тестовые Linux-позы не доказывают естественную достижимость
каждой фазы ИИ. Сокращение операций карты не является измерением общего FPS.
Предыдущие отчёты v19 и старше — история и не использованы вместо текущих проверок.
Офлайн-проверка двух HTML и двух ширин записывается отдельно в offline-review-v20.json.
'''
# Separate Cyrillic/number boundaries without altering paths/URLs in code files.
md=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',md)
(R/'docs/VERIFICATION_0_20_RU.md').write_text(md)
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD0.20 — Живые регионы</title><style>*{box-sizing:border-box}body{margin:0;background:#17232d;color:#d4d7cb;font:17px/1.75 system-ui;overflow-wrap:anywhere}main{max-width:1120px;padding:36px 24px;margin:auto}h1{font-size:clamp(36px,6vw,68px);line-height:1.08;color:#d2b7a3}h2{color:#a7bdb8}section{border-top:1px solid #41525b;padding:26px 0}.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:16px}.tile,aside{background:#253743;padding:20px;border-left:3px solid #baa18b}.number{font-size:36px;line-height:1.2;color:#d2b7a3}img{max-width:100%;height:auto;image-rendering:pixelated}.runtime{border:1px solid #4c5f67}button{font:inherit;background:#a8bbad;color:#18252e;border:0;padding:12px 22px;cursor:pointer}a{color:#b4d8cc}.clips{display:flex;flex-wrap:wrap;gap:20px}.clip{position:relative;width:128px;height:160px;background:#293944}.clip img{position:absolute;inset:0;width:100%;height:100%;opacity:0;animation:frames .85714286s steps(1) infinite}.paused .clip img{animation-play-state:paused}summary{cursor:pointer;color:#b5cbc2}small{color:#a5b5b9}@media(prefers-reduced-motion:reduce){.clip img{animation-play-state:paused}}</style><main><small>EMBERFIELD /0.20.0 / ЖИВЫЕ РЕГИОНЫ</small><h1>ПЛАНИРУЙ СБОРКУ.<br>ЧИТАЙ УГРОЗУ.</h1><p>Комплексная доработка: выразительнее региональные существа, полезнее навигация, точнее рецепты и отдельная перепроверка реальных сборок. Не обещание новой игры — проверяемое развитие работающей основы.</p><div class="tiles">'''
for number,title in [('160','доработанных кадров ·18видов'),('6','закрепляемых рецептов'),(str(sum(counts.values())),'автоматических теста'),(str(sum(rt.values())),'кадров настоящей Linux-игры')]:h+=f'<div class="tile"><div class="number">{number}</div>{title}</div>'
h+='''</div><section><h2>МЯГКИЕ ПАЛИТРЫ. РАЗНЫЕ СИЛУЭТЫ.</h2><p>Скаты и ледяные мотыльки, корни и рифовые панцири, погребальный трон и грозовая машина. Прежняя авторская анатомия доработана материалами, суставами и вторичными движениями. Три страницы текстур сохранили размер: +0байт RGBA. Это не измерение памяти всего приложения.</p><button onclick="document.body.classList.toggle('paused')">Пауза / продолжить анимации</button><div class="clips">'''
atlas=Image.open(R/'assets/sprites/atlas.png');rects=load(R/'assets/sprites/atlas.json')
for i,key in enumerate(['rime_moth','reef_ray','cinder_hound','warden','ossuary_king','storm_archon']):
 rule=f's{i}';h+=f'<style>@keyframes {rule}{{0%{{opacity:1}}16.6666667%{{opacity:0}}100%{{opacity:0}}}}</style><div><p>{html.escape(key)}</p><div class="clip">'
 for f in range(6):
  x,y,w,hh=rects[f'{key}_{f}'];b=io.BytesIO();atlas.crop((x,y,x+w,y+hh)).save(b,format='PNG');u='data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
  h+=f'<img alt="{key} frame{f}" src="{u}" style="animation-name:{rule};animation-delay:{(f-6)/7:.8f}s">'
 h+='</div></div>'
h+='''</div><p><a href="REGIONAL_REVIEW_0_20.html">Полное сравнение ресурсов0.19 →0.20:18видов,44клипа</a>. Это анимации упакованных ресурсов, не видеозапись боя.</p></section><section><h2>ПЛАН, А НЕ АВТОПИЛОТ</h2><p>Открой журнал сборки (B) и нажми название рецепта. Нужные доступные компоненты отмечаются «ПЛАН». Готовая цель получает приоритет в сундуке; неготовая не блокирует остальные. Повторное нажатие снимает цель. Случайная выдача карт не меняется. Недоступная поддержка теперь обозначается явно.</p>'''
for name,caption in [('plan-pinned-ru.png','Настоящее нажатие на рецепт в Linux-игре. Статы/готовность этой сцены заданы тестовым режимом.'),('plan-compact-en.png','Компактный интерфейс960×540, английские подписи. Не эмуляция Android.')]:h+=f'<img class="runtime" alt="{caption}" src="{uri(P/name)}"><p><small>{caption}</small></p>'
h+='''</section><section><h2>ЛЕЧЕНИЕ, КОТОРОЕ МОЖНО ПОЛУЧИТЬ</h2><p>Исправлен воспроизведённый случай: заполненный пул добычи больше не отправляет к неразбиваемому сосуду. При низком здоровье указатель выбирает сосуд с лечебной наградой, а не случайный предмет. Уже выпавшее лечение имеет приоритет ниже50% HP и видно на карте. Маршрут не оценивает врагов или безопасность.</p>'''
h+=f'<img class="runtime" alt="Лечение и цель на настоящей карте Linux" src="{uri(P/"healing-survey-ru.png")}">'
h+='''<p>Маркеры карты индексируются одним проходом по добыче вместо повторного сканирования для каждой клетки. Проверено против наивного эталона на35904клетках. Это сокращение работы алгоритма, не обещание телефонного FPS.</p></section><section><h2>ПРОВЕРЕНО ЗАНОВО</h2>'''
h+=f'<ul><li>{sum(counts.values())}теста, fmt, строгий Clippy, Linux и Android builds.</li><li>288боевых сценариев и2304подбора сундуков без плана совпали с заново запущенной выпущенной0.19.</li><li>1440изолированных маршрутов,840сборок,96скриптовых забегов и8биомов ×300s stress.</li><li>{sum(rt.values())}кадров Linux, в том числе региональные позы, план, лечение, карты, эффекты, герои и сундуки.</li><li>Профильv4 и Java-shell без изменений. Android ID/сертификат0.6.1+ сохранены, versionCode21. APKподпись/CRC/16Kalignment/ELF/DEX/JNI и актуальные встроенные ресурсы проверены.</li></ul>'
h+='''<details><summary>Что эти проверки НЕ доказывают</summary><p>Физический Android и эмулятор не запускались. Обновление поверх установленной игры, touch, suspend/resume, FPS/PSS/нагрев телефона не проверены. Региональные позы и сборки в части Linux-сцен заданы явно; это проверка рендера и интерфейса, не естественный прогресс или достижимость каждой фазы ИИ. CPU stress с неуязвимым героем — не человеческий баланс-плейтест.</p></details></section><aside><strong>Файлы выпуска</strong><p>artifacts/emberfield-0.20.0-arm64-debug.apk — development/debug для тестирования. AAB в полном архиве без магазинной подписи. Исходники — EMBERFIELD-0.20.0-source.zip; сборки и отчёты — complete.zip.</p><p>Требования: Android API26+, ARM64, Vulkan1.1. Существующее сохранение не удаляйте. Статическая совместимость с0.6.1+ не заменяет проверку обновления на вашем устройстве.</p></aside><section><h2>ПРОЗРАЧНОСТЬ</h2><p>Новые карты, типы оружия, аудио, восстановление активного забега и магазинная подпись не добавлялись. Вдохновение книгой рецептов Vampire Survivors — принцип удобного планирования, не перенос чужих ресурсов или обещание одинаковых правил.</p><p>Подробности: docs/DEVELOPMENT_0_20_RU.md, docs/VERIFICATION_0_20_RU.md и artifacts/improvement-summary-v20.json. Старые отчётыv19 и ниже — история. Все изображения этого обзора встроены, сеть не нужна.</p></section></main></html>'''
# Human typography only; never change CSS numbers, paths or image data.
parts=re.split(r'(<[^>]+>)',h);literal=False
for i,part in enumerate(parts):
 if part.startswith('<'):
  if re.match(r'</?(style|script)\b',part):literal=not part.startswith('</')
 elif not literal:parts[i]=re.sub(r'(?<=[А-Яа-яЁё])(?=[0-9A-Za-z])|(?<=[0-9A-Za-z])(?=[А-Яа-яЁё])',' ',part)
(R/'START_HERE.html').write_text(''.join(parts))
print('PASS current release audit:',sum(counts.values()),'tests;',sum(rt.values()),'Linux frames; Android integrity; source fingerprints')
