#!/usr/bin/env python3
"""Audit cumulative rewards+motion source patch. Never treats old APK/tests as new evidence."""
from pathlib import Path
from zipfile import ZipFile
import base64,hashlib,html,json,re
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts/rewards';P=R/'reports/next-rewards'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_text())
counts={}
for kind,want in [('sim',443),('game',79)]:
 t=(A/f'tests-{kind}.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))
 assert n==want and 'FAILED' not in t,(kind,n);counts[kind]=n
 t=(A/f'clippy-{kind}.log').read_text();assert 'Finished `dev`' in t and 'error:' not in t
assert not (A/'fmt.log').read_text()
assert 'Finished `dev`' in (A/'build-desktop.log').read_text()
assert (A/'assets.log').read_text().startswith('PASS:')
for name,want in [('before.log',3),('help-before.log',2)]:
 t=(A/name).read_text();assert len(re.findall(r'^test .+ \.\.\. FAILED$',t,re.M))==want,name
assert '32\n right: 72' in (A/'before.log').read_text()
assert '4 passed; 0 failed' in (A/'after.log').read_text()
assert '2 passed; 0 failed' in (A/'help-after.log').read_text()
BASE=R.parent/'EMBERFIELD-0.22.0-source.zip';MOTION=R.parent/'EMBERFIELD-next-motion-patch.zip';COMPLETE=R.parent/'EMBERFIELD-0.22.0-complete.zip'
assert sha(BASE)=='978c81c6bb00a32aebb2029fd734029394c788e3a54629ae8398dd3dd11f08db'
assert sha(MOTION)=='122437478ec899fc2d736a206c84efad65a48627d22237e07be813130992c97f'
assert sha(COMPLETE)=='1554f5317ec46c82a5d61d15e370664cdb2d8c6d47f8df0162176d0b37f05ba5'
with ZipFile(BASE) as z:base={n.removeprefix('emberfield/'):hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist()}
with ZipFile(MOTION) as z:motion=load_manifest=json.loads(z.read('emberfield-motion-patch/manifest.json'))
prior={**base,**motion['files']}
proof=load(A/'baseline-proof.json');assert proof['compiled_inputs_match_prior_delivered_motion'] and len(proof['checked'])==101
for n,s in proof['checked'].items():assert prior[n]==s,n
assert proof['motion_patch_sha256']==sha(MOTION)
changed=[n for n,s in base.items() if sha(R/n)!=s]
assert set(changed)=={'README_RU.md','assets/i18n/ru.json','assets/i18n/en.json','crates/sim/src/lib.rs','crates/sim/src/arsenal.rs','crates/game/src/frontend.rs','crates/game/src/rendering.rs','crates/game/src/ui.rs'},changed
with ZipFile(BASE) as z:
 for lang in ['ru','en']:
  old=json.loads(z.read(f'emberfield/assets/i18n/{lang}.json'));new=load(R/f'assets/i18n/{lang}.json')
  assert old.keys()==new.keys()
  assert {k for k in old if old[k]!=new[k]}=={'arsenal.detail','loot.help'}
unchanged={n:s for n,s in base.items() if n not in changed}
assert all(n in unchanged for n in ['Cargo.toml','Cargo.lock','crates/sim/src/save.rs','android/app/build.gradle','android/app/src/main/AndroidManifest.xml'])
(A/'compatibility.json').write_text(json.dumps(dict(baseline_source_sha256=sha(BASE),previous_motion_patch_sha256=sha(MOTION),changed_existing_files=changed,unchanged_files=unchanged,all_art_fonts_maps_unchanged=True,only_i18n_changed=True,apk_rebuilt=False,physical_android_tested=False),indent=2)+'\n')
for n,s in load(A/'verified-source.json').items():assert sha(R/n)==s,n
parity=load(A/'treasure-parity.json');assert parity['cases']==parity['equal_cases']==2304
with ZipFile(COMPLETE) as z:assert z.read('emberfield/artifacts/treasure-replay-v22.csv')==(A/'treasure-replay.csv').read_bytes()
assert parity['replay_sha256']==sha(A/'treasure-replay.csv')
rt=load(P/'runtime-checks.json');assert len(rt['checked'])==24
for d in rt['checked']:
 p=P/d['file'];assert sha(p)==d['sha256'];assert list(Image.open(p).size)==d['size']
assert {(d['mode'],d['language'],tuple(d['size'])) for d in rt['checked'] if d['screen']=='playing'}=={(m,l,s) for m in ['small','large','ready','drained'] for l in ['ru','en'] for s in [(1280,720),(960,540)]}
manual=load(A/'manual-review.json');assert len(manual['files'])==24
for flag in ['counts_and_remainder_visible','layers_and_evolution_badge_readable','all_six_help_recipes_readable','compact_build_footer_readable']:assert manual[flag]
for n,s in manual['files'].items():assert sha(P/n)==s,n
summary=dict(status='cumulative source development patch on0.22; not Android0.23',date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests_since_motion=24,new_tests_since_release22=47,reward_contract_red=3,help_red=2,logical_chest_tests=[33,72,1312,512],state_machine_operations=4096,physical_loot_cap=32,treasure_budget_per_tick=32,receipt_max=160,surplus_bytes_per_game=512,runtime_frames=24,treasure_replay_equal_cases=2304,art_unchanged=True,apk_rebuilt=False,physical_android_tested=False,limitations=['Prior32chest loss was an explicit compromise; conservation is expanded gameplay policy','Overflow merges to nearest existing chest, not necessarily death position','Ordinary consumables may still be dropped at capacity','u64 counters saturate at theoretical ceiling','32global logical openings per tick; remaining units require staying in range','Render-only injected deaths/positions/clock/ranks; no earned density/FPS claim','Two visual biomes, RUHigh/ENLow each at1280/960, not every biome/language/quality combination','Single-chest2304replay parity is not whole-combat parity','No Android rebuild, phone/emulator/update/touch/lifecycle/FPS/PSS/thermal test'])
(A/'summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
def fig(n,c):return '<figure><img src="data:image/png;base64,'+base64.b64encode((P/n).read_bytes()).decode()+'" alt="'+html.escape(c)+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD — награды без лишних объектов</title><style>*{box-sizing:border-box}body{margin:0;background:#18252d;color:#d5dacd;font:17px/1.75 system-ui;overflow-wrap:anywhere}main{max-width:1120px;padding:40px 24px;margin:auto}h1{font-size:clamp(38px,6.5vw,72px);line-height:1.07;color:#d5b49e}h2{color:#a5c9c1;font-size:26px}small,figcaption{color:#a6b9bb}section{padding:26px 0;border-top:1px solid #41525a}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:16px}.tile,aside{padding:22px;background:#263943;border-left:3px solid #b6b59d}.num{font-size:38px;color:#d5b49e}img{max-width:100%;height:auto;image-rendering:pixelated;border:1px solid #4c6067}figure{margin:24px 0}figcaption{font-size:14px}summary{color:#acd3c8;cursor:pointer}li{margin:8px 0}code{font-size:14px;color:#d5b49e}</style><main><small>EMBERFIELD / ДАЛЬШЕ В ПРАВИЛА НАГРАД / КУМУЛЯТИВНЫЙ ПАТЧ</small><h1>НАГРАДА — НЕ ЧИСЛО<br>ОБЪЕКТОВ НА ЗЕМЛЕ.</h1><p>Лимиты нужны, чтобы бой оставался управляемым. Но лимит наземных сундуков не обязан стирать награду за следующую элиту.</p><aside><b>Патч разработки поверх0.22.0, не новый Android-релиз.</b> Включает предыдущие исправления движения/ориентации снарядов. Старый APK0.22 их не содержит; новый APK не собирался.</aside><section><div class="grid"><div class="tile"><div class="num">522</div>теста прошли<br><small>443 sim +79 game; +24 к motion-патчу</small></div><div class="tile"><div class="num">32 /32</div>предел предметов / открытий за шаг<br><small>объекты и логическая награда разделены</small></div><div class="tile"><div class="num">512 Б</div>фиксированный запас на Game<br><small>не растущий список событий</small></div></div></section><section><h2>СОХРАНИТЬ НАГРАДУ, А НЕ СНЯТЬ ПРЕДЕЛ</h2><p>Раньше при32 уже лежащих сундуках следующий отбрасывался. Это был прежний зафиксированный компромисс. Новый контракт проверен красными тестами:33/72/33 награды превращались в32.</p><p>Теперь лишняя единица объединяется с ближайшим существующим сундуком; равная дистанция разрешается по стабильному ID. Старые позиции и ID остаются прежними. При наличии свободного места объединения нет.</p><p>Стопка означает несколько логических сундуков, <b>не редкость и не множитель награды одного сундука</b>. Обычные расходники при полном пуле всё ещё могут не выпасть.</p>'''
h+=fig('cache-ready-ru-1280.png','Настоящее окно Linux, подготовленный стенд. Слева объединённая куча и поднятый значок готовой эволюции, справа одиночный сундук. Пять инжектированных элитных смертей проходят настоящий путь выпадения; это не естественно заработанный бой.')
h+='''</section><section><h2>БОЛЬШОЙ ЗАПАС — НЕ БЕСКОНЕЧНАЯ РАБОТА В ОДНОМ КАДРЕ</h2><p>Общий бюджет: не более32 логических сундуков за шаг из всех куч вместе. Последняя квитанция остаётся ограничена160 наградами. Остаток сохраняется на земле; уход из радиуса и выбор уровня останавливают получение.</p><p>В подготовленном тесте32 кучи по41 сундуку выдают1312 сундуков за41 шаг без расширения физического пула.512 открытий совпали с512 отдельными выдачами.4096 смешанных операций проверяют сохранение количества после каждого действия.</p>'''
h+=fig('cache-drained-en-960.png','EN960/Low: настоящая симуляция открыла32 единицы из подготовленной кучи96; указатель показывает оставшиеся64. Затем стенд удерживает время для осмотра. Не телефонный FPS и не обычная плотность добычи.')
h+='''<details><summary>Крупная куча и разбор последнего пакета</summary>'''+fig('cache-large-en-960.png','До выдачи:96 единиц в одной физической куче. Всего на земле32 предмета, большинство вне камеры.')+fig('cache-build-en-960.png','Экран сборки открыт настоящей клавишейB после подготовленной выдачи32 сундуков. Квитанция описывает последний пакет, не полную историю забега.')+'</details></section>'
h+='''<section><h2>СПРАВКА БОЛЬШЕ НЕ ОБЕЩАЕТ АВТОЭВОЛЮЦИЮ</h2><p>Старый экран героев RU/EN ошибочно говорил, что сундук нужен только новым эволюциям. Теперь все шесть рецептов берутся из тех же локализованных строк, что экран сборки. Вступление явно требует сундук после выполнения условий.</p>'''
h+=fig('cache-help-ru-960.png','Настоящий экран героев RU960. Все шесть рецептов, правило сундука и объяснение объединения показаны в интерфейсе. Для открытия экрана использован debug startup selector.')
h+='''<details><summary>Английская справка</summary>'''+fig('cache-help-en-960.png','EN960: тот же источник шести рецептов, без старого обещания автоматического превращения.')+'</details></section>'
h+='''<section><h2>СОХРАНЕНЫ ДЕТАЛИ — И ГРАНИЦЫ ДОКАЗАТЕЛЬСТВ</h2><ul><li>522теста, строгий Clippy/all-targets обоих crates, fmt, проверка ресурсов и desktop build — PASS.</li><li>3красных проверки нового контракта награды;2красных проверки ошибочной справки до исправления.</li><li>32 headless-сочетания биомов/seed.24настоящих Linux-кадра: куча/остаток/готовность/справка/сборка.</li><li>2304 одиночных сундука побайтно совпали с замороженной выпущенной0.22. Это не глобальный паритет боевых исходов.</li><li>Исходные спрайты, шрифты, карты и палитры прежние; стопка — максимум2задних слоя прежней анимации, не частица на каждый сундук.</li><li>До9999 указатель точный, затем ограниченное ×9999+; внутри остаётся u64. Теоретический предел счётчика насыщается.</li><li>Сохранения profilev4, Android ID/версии/Java-shell и Cargo.lock неизменны.</li></ul><aside>Android с патчем не собран. Нет испытаний телефона/эмулятора, реального обновления, touch/lifecycle, FPS/PSS/нагрева. Консолидация может перенести награду от места смерти к существующей куче. Запас живёт только в забеге; это не восстановление прерванной игры. Обещаний универсального ускорения нет.</aside><p><small>2026-12-07 · Автономный обзор: изображения встроены, внешних ресурсов нет. Кадры используют подготовленные состояния и не подменяют боевые тесты.</small></p></section></main></html>'''
(R.parent/'EMBERFIELD-next-rewards.html').write_text(h)
print('PASS rewards audit',counts,'24frames /2304treasure parity /104source pins; no APK claim')
