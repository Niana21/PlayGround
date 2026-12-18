#!/usr/bin/env python3
"""Audit current evidence before writing the self-contained final overview."""
from pathlib import Path
import json,re,hashlib,base64,io,html
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts';P=R/'reports/v0.22';V='0.22.0'
def load(p):return json.loads(p.read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def uri(p):
 im=Image.open(p).convert('RGB');im.thumbnail((1120,700),Image.Resampling.LANCZOS);b=io.BytesIO();im.save(b,format='PNG');return 'data:image/png;base64,'+base64.b64encode(b.getvalue()).decode()
counts={}
for kind,want in [('sim',402),('game',73)]:
 t=(A/f'tests-{kind}-v22.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)));assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}-v22.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t,kind
assert not (A/'fmt-v22.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop-v22.log').read_text()
for n in ['assets','previews','compatibility','diagnostics']:assert (A/f'{n}-v22.log').read_text().startswith('PASS'),n
before=(A/'flame-before-v22.log').read_text();assert len(re.findall(r'^test .+ \.\.\. FAILED$',before,re.M))==4
assert '5 passed; 0 failed' in (A/'flame-after-v22.log').read_text()
baseline=load(A/'baseline-input-v22.json');assert baseline['production_inputs_unchanged'] and len(baseline['checked'])==61
assert baseline['baseline_archive_sha256']=='50b006ecab59eca79746d54028a3361ffe4f814a88f376e298fb50acbfae11b2'
for n,d in baseline['identical_extra_helper'].items():assert sha(R/n)==d
diag=load(A/'diagnostics-v22.json');assert diag['version']==V
assert diag['orbit_parity']['equal_cases']==288 and diag['treasure_parity']['equal_cases']==2304
for n,d in diag['artifacts'].items():assert sha(A/n)==d,n
rt={}
for name,want in [('stats-runtime-checks',70),('treasure-runtime-checks',8),('regional-runtime-checks',15),('combat-runtime-checks',2),('fire-runtime-checks',8)]:
 d=load(P/(name+'.json'));assert d['version']==V and len(d['checked'])==want,(name,len(d['checked']))
 for f in d['checked']:assert sha(P/f['file'])==f['sha256'],f['file']
 rt[name]=want
layout=load(A/'build-layout-v22.json');assert layout['version']==V and len(layout['checked'])==16
for d in layout['checked']:assert sha(P/d['file'])==d['sha256']
manual=load(A/'manual-frame-review-v22.json');assert manual['version']==V and len(manual['files'])>=16
for flag in ['dps_pointer_toggle_verified','late_weapon_denominators_verified','empty_large_and_results_verified','live_fire_visible_high_low','compact_build_footer_verified','planning_healing_preserved']:assert manual[flag],flag
for n,d in manual['files'].items():assert sha(P/n)==d,n
android=load(A/'package-integrity-v22.json');assert android['version']==V and android['version_code']==23
for flag in ['apk_signature_valid','native_identical','debug_hooks_absent','same_signing_certificate_as_0_6_1','embedded_pixel_assets_match_source','apk_16k_zipalign','launcher_icon_pixels_match_source']:assert android[flag],flag
for suffix,key in [('debug.apk','apk_sha256'),('unsigned.aab','aab_sha256')]:assert sha(A/f'emberfield-{V}-arm64-{suffix}')==android[key]
for n,d in load(A/'verified-source-v22.json').items():assert sha(R/n)==d,n
summary=dict(version=V,date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=19,reproduced_red_cases=4,runtime=rt,runtime_frames=sum(rt.values()),diagnostics=diag,sprite_assets_unchanged=True,physical_android_tested=False,limits=['Finite fixtures, not universal proof','Flame pulse schedule intentionally changes combat, no blanket parity claim','No-flame replay isolates orbital allocation compatibility','Render-only fire-age and large-ledger fixtures are explicitly injected','No physical Android/touch/lifecycle/thermal validation','No new sprites/maps/enemytypes/weapons/audio/runrestore/store signing'])
(A/'improvement-summary-v22.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
md=f'''# EMBERFIELD 0.22.0 — итоговая перепроверка

2026-12-07 · VersionCode 23 · debug APK · unsigned AAB.

- **{sum(counts.values())} тестов PASS:** {counts['sim']} sim + {counts['game']} game; на 19 больше 0.21.
  Один прежний микробенчмарк ignored, в PASS не входит.
- fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Границы огня: 4 красных случая до исправления; все 5 начальных тестов после — PASS.
  Затем полный набор: 8 тестов огня, 6 часов владения, 2 итератора орбиты;
  в клиенте ещё 2 теста видимости и 1 переключателя DPS.
- Проверены 6 настоящих длительностей огня, расписание событий, последняя доля DT,
  точная граница, перекрытие и пауза; урон идёт через настоящую симуляцию.
- **96 конфигураций** геометрии орбиты точно совпали со старой формулой/порядком.
- **288 replay без огня ×90 ticks** побайтно совпали с точным production-кодом 0.21.
  Это изоляция оптимизации орбиты, не сравнение всего Game/всех сценариев.
- Обычный replay с огнём: {diag['combat_parity']['equal_cases']} совпавших из 288.
  Исправление расписания намеренно меняет урон/боевое состояние; полного равенства нет.
- **2304 сундука** побайтно совпали с baseline 0.21.
- 1440 маршрутов достигли цели; 840 сборок ×1800 ticks;
  96 скриптовых смертных забегов: {diag['pacing_outcomes']}. Не человеческий плейтест.
- 8 биомов ×300 s/9000 ticks stress. Герой неуязвим; desktop CPU, не телефонный FPS.
- **{sum(rt.values())} кадров Linux:** {rt}. Настоящие окна, не мокапы.
  Подготовлены HP/ранги/позиции/короткий результат; большие числа — инъекция таблицы.
  Fire-age — отдельно помеченный render-only стенд с замороженной симуляцией,
  не естественно заработанные поля и не проверка нанесения урона.
- Реальные нажатия переключателя DPS/возврата/перевыбора/плана проверены просмотром.
  Поздний огонь, бомба с прочерком, пустые/большие данные и компактные RU/EN осмотрены.
- 16 пиксельных проверок нижней кнопки сборки, включая 32 сундука, дополняют ручной осмотр.
- Android: CRC/подпись APK/16K zipalign/ELF/DEX+JNI/текущие встроенные ресурсы/
  отсутствие debug smoke hooks/APK=AAB native — PASS. Прежний сертификат 0.6.1+.
- save.rs/profile v4/Java-shell/ресурсы вне i18n не менялись; Cargo.lock — только версии
  двух своих crates, Gradle — только версии, manifest — launcher label.
- Исходные спрайты/карты/шрифты без изменений; изменены только правила затухания
  огня/света в рендерере, а не новые кадры. Общий FPS не измерялся.

## Ограничения

Физический телефон/эмулятор Android, реальное обновление поверх установленной игры,
touch, suspend/resume, PSS/FPS/нагрев не проверялись. Сборка APK этого не доказывает.
AAB без магазинной подписи. Нет новых карт/героев/врагов, аудио и восстановления забега.
Снижение вспышек не является медицинской гарантией. Старые отчёты — история.
Автономный обзор проверяется отдельно на двух ширинах в offline-review-v22.json.
'''
(R/'docs/VERIFICATION_0_22_RU.md').write_text(md)
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD 0.22 — Время имеет значение</title><style>*{box-sizing:border-box}body{margin:0;background:#17232d;color:#d4d7cb;font:17px/1.75 system-ui;overflow-wrap:anywhere}main{max-width:1120px;padding:36px 24px;margin:auto}h1{font-size:clamp(36px,6vw,66px);line-height:1.08;color:#d2b7a3}h2{color:#a7bdb8}section{border-top:1px solid #41525b;padding:26px 0}.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:16px}.tile,aside{background:#253743;padding:20px;border-left:3px solid #baa18b}.number{font-size:36px;line-height:1.2;color:#d2b7a3}img{max-width:100%;height:auto;image-rendering:pixelated;border:1px solid #4c5f67}a{color:#b4d8cc}summary{cursor:pointer;color:#b5cbc2}small{color:#a5b5b9}figure{margin:24px 0}figcaption{font-size:14px;color:#a5b5b9}</style><main><small>EMBERFIELD / 0.22.0 / ТОЧНЕЕ ПРАВИЛА — ПОНЯТНЕЕ СБОРКА</small><h1>ВРЕМЯ ИМЕЕТ<br>ЗНАЧЕНИЕ.</h1><p>Глубже в механику: срок жизни огня, интервалы его урона и честное сравнение оружия, полученного в разное время. Без замены прежней пиксельной графики упрощёнными заглушками.</p><div class="tiles">'''
for number,title in [(str(sum(counts.values())),'автоматических тестов'),('2','явно подписанных режима DPS'),('4','красных граничных случая исправлены'),(str(sum(rt.values())),'кадра настоящей Linux-версии')]:h+=f'<div class="tile"><div class="number">{number}</div>{title}</div>'
def fig(n,c):return '<figure><img loading="lazy" src="'+uri(P/n)+'" alt="'+html.escape(c)+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h+='''</div><section><h2>ПОЗДНЕЕ ОРУЖИЕ — НЕ ОБЯЗАТЕЛЬНО СЛАБОЕ</h2><p>Новая колонка показывает время владения в секундах. Кнопка внизу или T переключает урон/с за весь забег на урон/с по владению. Оба показателя сохранены: один объясняет общий вклад, другой не штрафует оружие за время до получения.</p><p>Владение — не непрерывная стрельба: ожидание цели и перезарядка входят, меню не входит. Эволюция не сбрасывает часы. Бомба — расходуемый подбор: в этом режиме у неё прочерк, а не выдуманное время экипировки.</p>'''
h+=fig('stats-late-ru-owned.png','Реальное окно Linux. Подготовлены HP/позиции/ранги; огонь добавлен после 90 из 180 ticks, урон и часы собраны настоящей симуляцией. Переключение выполнено мышью.')
h+='<details><summary>Тот же забег: общий DPS и компактный EN</summary>'+fig('stats-late-ru.png','До переключения: урон/с за весь забег, без изменения исходного урона.')+fig('stats-late-en-owned-compact.png','960×540: время владения, damage/share/finishers и equipment-DPS помещаются вместе.')+'</details></section>'
h+='''<section><h2>ОГОНЬ НЕ ДОЛЖЕН БИТЬ ПОСЛЕ ИСЧЕЗНОВЕНИЯ</h2><div class="tiles"><div class="tile"><b>Точная граница</b><p>Истёкшее поле не наносит призрачный последний удар. В последнем шаге учитывается только живая часть времени.</p></div><div class="tile"><b>Без накопленного дрейфа</b><p>0,35 секунды — это 10,5 ticks при 30 Гц. Дробный остаток сохраняется, а не теряется при каждом импульсе.</p></div><div class="tile"><b>Видимое действие</b><p>Живое поле остаётся различимым до конца. Световое пятно затухает вместе с огнём; яркие вспышки не добавлены.</p></div></div>'''
h+=fig('fire-normal-ru-1280.png','Render-only стенд, симуляция заморожена. Слева возраст 0,2 s, в центре до конца 0,7 s, справа до конца 0,03 s. Поля/возраст инжектированы для проверки настоящего рендера; это не естественный бой. Урон отдельно проверен автотестами.')
h+='<details><summary>Эволюция, низкое качество и сниженные вспышки</summary>'+fig('fire-evolved-ru-960.png','Low / reduced flashes / 960×540. Прежние спрайты и палитры, изменена согласованность затухания.')+'</details></section>'
h+='''<section><h2>МЕНЬШЕ ВРЕМЕННЫХ ОБЪЕКТОВ, НЕ БОЛЬШЕ ОБЕЩАНИЙ</h2><p>Симуляция и отрисовка орбиты больше не создают временный Vec координат клинков. Порядок и геометрия точно проверены на 96 конфигурациях, а отдельный replay без огня совпал с 0.21 в 288 сценариях. Это конкретное устранение аллокаций, не замер прироста общего FPS.</p><p>Исходные карты, шрифт, подробные анимации и мягкие глубокие палитры сохранены побайтно. Новых спрайтов в этом проходе нет. Исправление расписания огня намеренно может менять боевые исходы: полного равенства старому бою с огнём не заявляется.</p></section>'''
h+='''<section><h2>ФАЙЛЫ И ГРАНИЦЫ ПРОВЕРКИ</h2><p><a href="artifacts/emberfield-0.22.0-arm64-debug.apk">APK · Android ARM64</a><br><a href="artifacts/emberfield-0.22.0-arm64-unsigned.aab">AAB · unsigned</a><br><a href="docs/DEVELOPMENT_0_22_RU.md">Подробные решения</a> · <a href="docs/VERIFICATION_0_22_RU.md">Приёмка</a></p><p>Android 8+ / ARM64 / Vulkan 1.1. VersionCode 23, прежний ID и development-сертификат, профиль v4 без изменений. Обновлять без удаления приложения; физическое обновление ещё не испытано. Исходники и полный ZIP передаются отдельно.</p><aside><b>Не подменяем сборку испытанием устройства.</b> APK debug, AAB без магазинной подписи. Телефон/эмулятор, touch, suspend/resume, FPS/PSS и нагрев не проверены. Нет аудио и восстановления прерванного забега. Рендер-стенды и большие числа используют явно подготовленные состояния.</aside><details><summary>Технические результаты</summary><ul>'''
for line in [f'{counts["sim"]} sim + {counts["game"]} game; fmt и строгий Clippy обоих crates.', '4 красных случая огня до исправления → весь новый и прежний набор зелёный.', f'Обычный replay с огнём: {diag["combat_parity"]["equal_cases"]}/288 совпавших. Расписание исправлено намеренно.', 'Replay без огня 288×90 ticks совпал; 2304 сундука совпали с точной 0.21.',f'1440 маршрутов, 840 сборок ×1800 ticks, 96 скриптовых смертных забегов: {diag["pacing_outcomes"]}. Не человеческий плейтест.', '8×300 s stress с неуязвимым героем; не телефонный FPS.', 'APK: подпись/CRC/ELF/16K zipalign/DEX/JNI/актуальные ресурсы/отсутствие debug hooks. APK/AAB native совпали.', 'Все кадры и ручные смысловые проверки привязаны к SHA. Статическая совместимость не заменяет обновление на телефоне.']:
 h+='<li>'+html.escape(line)+'</li>'
h+='</ul></details><p><small>2026-12-07. Прежние отчёты — история. Этот обзор автономен: изображения встроены, внешних запросов нет.</small></p></section></main></html>'
(R/'START_HERE.html').write_text(h)
print('PASS releaseaudit',V,counts,'frames',sum(rt.values()),'source/Android/manual hashes matched')
