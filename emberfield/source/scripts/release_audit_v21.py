#!/usr/bin/env python3
"""Fail closed on current evidence; emit a self-contained Russian release overview."""
from pathlib import Path
import json,re,hashlib,base64,io,html
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.21';V='0.21.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def uri(p):
 im=Image.open(p).convert('RGB');im.thumbnail((1120,700),Image.Resampling.LANCZOS);b=io.BytesIO();im.save(b,format='PNG');return 'data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
counts={}
for kind,want in [('sim',386),('game',70)]:
 t=(A/f'tests-{kind}-v21.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}-v21.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,kind
assert not (A/'fmt-v21.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v21.log').read_text()
for n in ['assets','previews','compatibility','diagnostics']:assert (A/f'{n}-v21.log').read_text().startswith('PASS'),n
before=(A/'combat-before-v21.log').read_text();assert len(re.findall(r'^test .+ \.\.\. FAILED$',before,re.M))==7
assert '7 passed; 0 failed' in (A/'combat-after-v21.log').read_text()
diag=load(A/'diagnostics-v21.json');assert diag['version']==V
assert diag['combat_parity']['equal_cases']==288 and diag['treasure_parity']['equal_cases']==2304
for n,d in diag['artifacts'].items():assert sha(A/n)==d,n
rt={}
for name,want in [('stats-runtime-checks',42),('treasure-runtime-checks',8),('regional-runtime-checks',15),('combat-runtime-checks',2)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want,(name,len(d['checked']))
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
layout=load(A/'build-layout-v21.json');assert layout['version']==V and len(layout['checked'])==16
for d in layout['checked']:assert sha(P/d['file'])==d['sha256']
manual=load(A/'manual-frame-review-v21.json');assert manual['version']==V and len(manual['files'])>=12
for flag in ['stats_pointer_and_return_verified','empty_and_large_stats_verified','reroll_pointer_verified','compact_build_footer_verified','planning_healing_preserved']:assert manual[flag],flag
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v21.json');assert android['version']==V and android['version_code']==22
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign','launcher_icon_pixels_match_source']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
for n,d in load(A/'verified-source-v21.json').items():assert sha(R/n)==d,n
summary=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=22,reproduced_regressions=7,runtime=rt,runtime_frames=sum(rt.values()),diagnostics=diag,art_unchanged=True,physical_android_tested=False,limits=['Finite fixtures, not universal proof','Linux debug fixtures are injected; not phone FPS','Large statistics are display-only injected values, not earned combat','No physical Android/touch/lifecycle/thermal validation','No new sprites/maps/enemytypes/weapons/audio/runrestore/store signing'])
(A/'improvement-summary-v21.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.21.0 — итоговая перепроверка

2026-12-07 · VersionCode 22 · debug APK · unsigned AAB.

- **{sum(counts.values())} тестов PASS:** {counts['sim']} sim + {counts['game']} game, на 22 больше 0.20.
  Один прежний ручной микробенчмарк помечен ignored и в число PASS не включён.
- fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Семь регрессий сначала воспроизведены на старом коде (все семь красные),
  после исправления — все семь зелёные. Это ошибки lifetime/движения снарядов,
  очередности лечения, списания бесполезного перевыбора и повторения набора карт.
- Ещё проверки: сопротивление/крит/обеты/overkill/повторное добивание/нулевое время,
  реальные атаки всех восьми источников, эволюция вместе с основой, пауза/новая игра,
  вход/возврат Build и Results, защита от посторонних действий, локализация RU/EN,
  серии seed для перевыбора/уникальности/прежнего owned-first правила.
- **288 боевых сценариев × 90 ticks = 25920 ticks:** baseline 0.20/current совпали
  побайтно CSV последовательностных хешей боевого состояния. Не сравнение всего Game.
- **2304 подбора сундуков:** baseline 0.20/current CSV совпали побайтно.
  Эти сценарии не заменяют тестов намеренно изменённых дефектов.
- 1440 изолированных маршрутов достигли цели; 840 сборок по 1800 ticks;
  96 скриптовых смертных забегов: {diag['pacing_outcomes']}. Не человеческий плейтест.
- 8 биомов × 300 s/9000 ticks stress. Герой неуязвим; desktop CPU, не телефонный FPS.
- **{sum(rt.values())} кадров Linux:** {rt}. Настоящие окна, не мокапы.
  Большие числа — отдельно помеченная инъекция только таблицы; обычный mixed/result
  получает статистику настоящим уроном по подготовленным противникам.
  Позиции/HP/ранги/некоторые фазы и короткий результат — debug fixtures.
- Кнопки анализа/возврата/перевыбора и прежнего плана проверены нажатиями и просмотром
  до/после; пустая таблица, большие значения, компактные RU/EN и 32 сундука осмотрены.
  16 пиксельных проверок нижней кнопки сборки дополняют, не заменяют семантический просмотр.
- Android: CRC/APK-подпись/16K zipalign/ELF/DEX+JNI/встроенные ресурсы/
  отсутствие smoke hooks/APK=AAB native — PASS. Сертификат 0.6.1+ прежний, код 22.
- save.rs/profile v4/Java-shell/ресурсы вне i18n не менялись; Cargo.lock — только версии
  двух своих crates; Gradle — только версии, manifest — только launcher label.
- Все PNG/JSON атласы, карты, шрифт и прежние анимации сохранены побайтно.
  Это не проход новых спрайтов, старые галереи обозначены как история.

## Ограничения

Физический телефон/эмулятор Android, обновление поверх установленной игры, touch,
suspend/resume, PSS/FPS/нагрев не проверялись. Сборка APK не доказывает их работоспособность.
AAB не подписан для магазина. Нет новых карт, героев, типов врагов, аудио и восстановления
прерванного забега. Снижение вспышек не является медицинской гарантией.
Старые v20 и более ранние отчёты — история, не текущие проверки.
Офлайн-проверка обзора на двух ширинах записывается отдельно в offline-review-v21.json.
'''
(R/'docs/VERIFICATION_0_21_RU.md').write_text(md)
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.21 — Честный разбор сборки</title><style>*{box-sizing:border-box}body{margin:0;background:#17232d;color:#d4d7cb;font:17px/1.75 system-ui;overflow-wrap:anywhere}main{max-width:1120px;padding:36px 24px;margin:auto}h1{font-size:clamp(36px,6vw,66px);line-height:1.08;color:#d2b7a3}h2{color:#a7bdb8}section{border-top:1px solid #41525b;padding:26px 0}.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:16px}.tile,aside{background:#253743;padding:20px;border-left:3px solid #baa18b}.number{font-size:36px;line-height:1.2;color:#d2b7a3}img{max-width:100%;height:auto;image-rendering:pixelated;border:1px solid #4c5f67}a{color:#b4d8cc}summary{cursor:pointer;color:#b5cbc2}small{color:#a5b5b9}code{color:#b4d8cc}figure{margin:24px 0}figcaption{font-size:14px;color:#a5b5b9}</style><main><small>EMBERFIELD / 0.21.0 / НАДЁЖНЕЕ КАЖДОЕ РЕШЕНИЕ</small><h1>ПОЙМИ УРОН.<br>СОХРАНИ ЗАПАС.</h1><p>Экран анализа сборки и устранение подтверждённых ошибок. Не имитация Vampire Survivors, а развитие собственной игры по принципу понятных решений и проверяемых правил.</p><div class="tiles">'''
for number,title in [(str(sum(counts.values())),'автоматических тестов'),('8','источников эффективного урона'),('7','дефектов: красный → зелёный тест'),(str(sum(rt.values())),'кадров настоящей Linux-игры')]:h+=f'<div class="tile"><div class="number">{number}</div>{title}</div>'
h+='''</div><section><h2>ЧЕМ ДЕЙСТВИТЕЛЬНО СРАБОТАЛА СБОРКА</h2><p>Фактически снятое HP без избыточного урона, доля, добивания и средний урон/с. Эволюции учтены вместе с основным оружием. Урон/с делится на всё время забега: позднее оружие не стоит оценивать как слабое только по этой колонке.</p><p><b>Открыть:</b> «Сборка» → «Разбор урона», или кнопка в результатах. Клавиша I. Симуляция остановлена; «Назад» возвращает туда, откуда открыт экран.</p>'''
def figure(n,caption):return '<figure><img loading="lazy" src="'+uri(P/n)+'" alt="'+html.escape(caption)+'"><figcaption>'+html.escape(caption)+'</figcaption></figure>'
h+=figure('stats-mixed-ru.png','Реальное окно Linux. Ранги/позиции/HP противников подготовлены; урон собран настоящими атаками, а не записан вручную в таблицу.')
h+='''<details><summary>Компактный интерфейс и пустой забег</summary>'''+figure('stats-mixed-en-compact.png','960×540, EN, восемь источников. Не тест телефонного touch или FPS.')+figure('stats-empty-ru-compact.png','Начало без нанесённого урона: нулевой DPS и прочерк доли вместо NaN.')+'</details></section>'
h+='''<section><h2>ИСПРАВЛЕНО НЕ НА СЛОВАХ</h2><div class="tiles"><div class="tile"><b>Срок жизни снаряда</b><p>Просроченный не ранит. Почти истёкший проходит только оставшуюся часть шага, а не полную траекторию.</p></div><div class="tile"><b>Сначала бесплатное лечение</b><p>Сундук восстанавливает здоровье до расходования фляг. Лишние фляги остаются на земле.</p></div><div class="tile"><b>Перевыбор с результатом</b><p>Есть альтернатива — появится хотя бы один новый предмет. Нет альтернативы — заряд не списывается, кнопка скрыта.</p></div></div>'''
h+=figure('reroll-viable-ru-after.png','Перевыбор: подготовлен ограниченный пул, кнопка нажата мышью. Новая карта и оставшиеся заряды проверены по кадрам до/после.')
h+='''</section><section><h2>СОХРАНЕНО ВАЖНОЕ</h2><p>Мягкие глубокие палитры, подробные пиксельные анимации, останки, восемь регионов, герои, обеты и эволюции. В этом проходе новых кадров нет: прежняя графика сохранена побайтно. Формат профиля v4 и оболочка Android прежние.</p>'''
h+=figure('treasure-full-build-compact-en.png','Сборка после 32 сундуков, компактный EN: нижние действия не должны вытесняться длинной квитанцией.')
h+='''</section><section><h2>СКАЧАТЬ И ПРОВЕРИТЬ</h2><p><a href="artifacts/emberfield-0.21.0-arm64-debug.apk">APK · Android ARM64</a><br><a href="artifacts/emberfield-0.21.0-arm64-unsigned.aab">AAB · unsigned</a><br><a href="docs/DEVELOPMENT_0_21_RU.md">Решения и исправления</a> · <a href="docs/VERIFICATION_0_21_RU.md">Подробная приёмка</a></p><p>Android 8+ / ARM64 / Vulkan 1.1. VersionCode 22, прежний ID и development-сертификат. Обновлять без удаления приложения; сохранение данных при реальном обновлении ещё требует испытания на телефоне. Исходники и полный архив передаются отдельно.</p><aside><b>Честные границы.</b> APK — debug, AAB не подписан для магазина. Телефон/эмулятор, touch, suspend/resume, FPS/PSS и нагрев не испытаны. Нет аудио и восстановления прерванного забега. Рендер-стенды используют подготовленные состояния; это не естественный плейтест баланса.</aside><details><summary>Технические результаты</summary><ul>'''
for line in [f'{counts["sim"]} sim + {counts["game"]} game; fmt и строгий Clippy обоих crates.', '288×90 ticks боевого replay и 2304 сундука побайтно совпали с точной 0.20 в проверенных сценариях.', '1440 маршрутов, 840 сборок ×1800 ticks, 96 скриптовых смертных забегов; не человеческий плейтест.',f'Исходы смертных сценариев: {diag["pacing_outcomes"]}. 8×300 s stress с неуязвимым героем; не телефонный FPS.', 'APK: подпись, CRC, ELF, 16K zipalign, DEX/JNI, текущие ресурсы и отсутствие debug hooks; APK/AAB native совпали.', 'Сохранения, Java, зависимости и художественные ресурсы без изменений; совместимость статическая.']:
 h+='<li>'+html.escape(line)+'</li>'
h+='</ul></details><p><small>Отчёт 2026-12-07. Старые галереи и отчёты — история предыдущих версий. Этот HTML автономен: картинки встроены, внешних запросов не требуется.</small></p></section></main></html>'
(R/'START_HERE.html').write_text(h)
print('PASS releaseaudit',V,counts,'frames',sum(rt.values()),'source/Android/manual evidence hashes matched')
