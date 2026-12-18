#!/usr/bin/env python3
"""Audit this development patch, not Android/released0.22. Write pinned evidence + offline overview."""
from pathlib import Path
from zipfile import ZipFile
import base64, hashlib, html, json, re
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'artifacts/next-pass';P=R/'reports/next-motion'
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p): return json.loads(p.read_text())
counts={}
for k,want in [('sim',423),('game',75)]:
 t=(A/f'tests-{k}.log').read_text();n=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))
 assert n==want and 'FAILED' not in t,(k,n);counts[k]=n
 c=(A/f'clippy-{k}.log').read_text();assert 'Finished `dev`' in c and 'error:' not in c
assert (A/'fmt.log').read_text()==''
assert 'Finished `dev`' in (A/'build-desktop.log').read_text()
assert (A/'assets.log').read_text().startswith('PASS:')
for n,want in [('hostile-before.log',4),('integration-before.log',6),('render-before.log',1)]:
 t=(A/n).read_text();assert len(re.findall(r'^test .+ \.\.\. FAILED$',t,re.M))==want,n
baseline=R.parent/'EMBERFIELD-0.22.0-source.zip'
assert sha(baseline)=='978c81c6bb00a32aebb2029fd734029394c788e3a54629ae8398dd3dd11f08db'
changed=[];unchanged={}
with ZipFile(baseline) as z:
 for f in z.namelist():
  n=f.removeprefix('emberfield/');p=R/n
  assert p.is_file(),n
  if z.read(f)!=p.read_bytes():changed.append(n)
  else:unchanged[n]=sha(p)
assert set(changed)=={'README_RU.md','crates/sim/src/lib.rs','crates/game/src/rendering.rs','crates/game/src/frontend.rs'},changed
assert all(n in unchanged for n in ['Cargo.toml','Cargo.lock','crates/sim/src/save.rs','android/app/build.gradle','android/app/src/main/AndroidManifest.xml'])
(A/'compatibility.json').write_text(json.dumps(dict(baseline_zip=baseline.name,baseline_sha256=sha(baseline),changed_existing_files=changed,unchanged_files=unchanged,apk_rebuilt=False,physical_android_tested=False),indent=2)+'\n')
rt=load(P/'runtime-checks.json');assert len(rt['checked'])==16
biomes={'forest','desert','frost','mire','crypt','abyss','volcano','storm'}
assert {(d['biome'],d['mode']) for d in rt['checked']}=={(b,m) for b in biomes for m in ['live','frozen']}
for d in rt['checked']:
 p=P/d['file'];assert sha(p)==d['sha256'];assert list(Image.open(p).size)==d['size']
 t=(A/f'runtime-{d["biome"]}-{d["mode"]}.log').read_text()
 assert not any(s in t for s in ['panicked','ERROR','Profile error:'])
manual=load(A/'manual-review.json');assert len(manual['frames'])==16
for n,s in manual['frames'].items():assert sha(P/n)==s
# Include every current Rust/embedded asset/config input; finite final-source pins.
pins={p.relative_to(R).as_posix():sha(p) for root in ['crates','assets'] for p in (R/root).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.json','.ron','.png','.ttf','.otf'}}
for n in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:pins[n]=sha(R/n)
(A/'verified-source.json').write_text(json.dumps(pins,indent=2)+'\n')
summary=dict(status='development patch on0.22.0; not a new Android release',date='2026-12-07',tests=counts,total_tests=sum(counts.values()),new_tests=23,initial_kernel_failed=4,full_tick_baseline_failed=6,renderer_baseline_failed=1,runtime_frames=16,art_unchanged=True,save_format_unchanged=True,apk_rebuilt=False,physical_android_tested=False,limits=['Finite prepared trajectories, not all coordinates','Independent f64 oracle samples1024cases x1025times; ambiguous tangency band omitted','Movement inside a tick is one endpoint segment, not reconstructed wall-sliding substeps','New shots keep old full-step movement against current player position','Friendly shots/contact/terrain/reward order not rewritten','Render-only zero-damage injected shots and time_stop; not earned combat or FPS','Alternating High1280RU/Low960EN by biome, not all combinations'],evidence={p.name:sha(p) for p in sorted(A.glob('*')) if p.is_file() and p.name not in {'summary.json','offline.json','audit.log'}})
(A/'summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
def img(n,c):
 data=base64.b64encode((P/n).read_bytes()).decode()
 return '<figure><img src="data:image/png;base64,'+data+'" alt="'+html.escape(c)+'"><figcaption>'+html.escape(c)+'</figcaption></figure>'
h='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>EMBERFIELD — движение угроз</title><style>*{box-sizing:border-box}body{margin:0;background:#18252d;color:#d0d8ce;font:17px/1.7 system-ui;overflow-wrap:anywhere}main{max-width:1100px;margin:auto;padding:40px 24px}h1{color:#d5b6a1;font-size:clamp(38px,7vw,76px);line-height:1.05;font-weight:650}h2{color:#a5c9c2;font-size:25px}small,figcaption{color:#a7b8bb}section{border-top:1px solid #41525a;padding:26px 0}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:16px}.card,aside{padding:22px;background:#263943;border-left:3px solid #a6bbb0}.num{font-size:38px;color:#d5b6a1}img{width:100%;height:auto;image-rendering:pixelated;border:1px solid #41525a}figure{margin:24px 0}figcaption{font-size:14px}a{color:#a4d8ce}code{font-size:14px;color:#c6b99d}summary{cursor:pointer;color:#a4d8ce}li{margin:8px 0}</style><main><small>EMBERFIELD / СЛЕДУЮЩИЙ ПРОХОД / ПАТЧ ИСХОДНИКОВ ПОВЕРХ0.22</small><h1>УГРОЗЫ ДВИЖУТСЯ.<br>ПРАВИЛА — ВМЕСТЕ С НИМИ.</h1><p>Не ещё один набор характеристик: точечная проверка того, где герой и вражеский снаряд находились <b>в один и тот же момент</b>.</p><aside><b>Статус: патч разработки, не релиз0.23.</b> Новый Android APK не собирался. Опубликованный APK0.22 не содержит этих изменений. Ниже — новые результаты Linux/симуляции, а не повторная выдача прежних проверок.</aside><section><div class="grid"><div class="card"><div class="num">498</div>тестов прошли<br><small>423 sim +75 game; +23 новых</small></div><div class="card"><div class="num">16</div>настоящих Linux-кадров<br><small>восемь биомов ×live/frozen</small></div><div class="card"><div class="num">0</div>новых текстурных страниц<br><small>прежние спрайты и палитры</small></div></div></section><section><h2>ТРИ СПОСОБА ОШИБИТЬСЯ В ОДНОМ ШАГЕ</h2><div class="grid"><div class="card"><b>Пройти между кадрами</b><p>Герой пересёк живой снаряд, но конечная позиция уже снаружи. Раньше попадание пропускалось.</p></div><div class="card"><b>Получить удар из прошлого</b><p>Герой и снаряд движутся параллельно на безопасном расстоянии, но проверка против старой точки снаряда ошибочно снимает HP.</p></div><div class="card"><b>Дойти после исчезновения</b><p>Снаряд истёк в начале шага, а проверяется будущая позиция героя в конце. Длительность учитывалась только для одного объекта.</p></div></div><p>Теперь траектории сравниваются относительно друг друга на одинаковом живом интервале. Новые снаряды не получают права задним числом попадать в уже пройденный путь героя.</p><p>Радиус и неуязвимость не увеличены. Три регрессии воспроизводились при обычной ходьбе со штатными параметрами — это не только искусственный тест огромной скорости.</p></section><section><h2>ЗАМОРОЗИТЬ — НЕ ЗНАЧИТ РАЗВЕРНУТЬ</h2><p>Раньше остановка времени сбрасывала угол всех вражеских снарядов в0. Теперь диагональные и вертикальные угрозы сохраняют ориентацию. Кадр анимации и прежний оттенок остановки по-прежнему фиксируются, ярких вспышек не добавлено.</p>'''
h+=img('forest-frozen-ru.png','Настоящее окно Linux, RU1280/High. Render-only стенд: восемь подготовленных снарядов, нулевой урон, время1,17s, остановка4s. Это не естественно заработанный бой.')
h+=img('storm-live-en.png','Настоящее окно Linux, EN960/Low. Тот же стенд без остановки: исходные региональные снаряды и окружение. Кадр не является замером FPS.')
h+='''<p>Осмотрены пары live/frozen всех восьми биомов. High1280RU и Low960EN чередуются по биомам: это не полная матрица всех сочетаний. Часть снарядов пересекается с декорациями — не обещаем идеальную читаемость любого плотного боя.</p></section><section><h2>СНАЧАЛА КРАСНОЕ — ПОТОМ ЗЕЛЁНОЕ</h2><ul><li>Изолированные регрессии до правки:4 красных /4 зелёных.</li><li>Полный fixed-tick на точных исходниках0.22:6 красных /2 зелёных. Это варианты нескольких ошибок, не десять независимых дефектов.</li><li>Рендер: тест сохранения восьми направлений падал до исправления; теперь проходит.</li><li>Финальный набор498 тестов, строгий Clippy обоих crates/all-targets, fmt, проверка ресурсов и desktop build — PASS.</li><li>Oracle:1024 подготовленных траектории, независимые f64-отсчёты времени; неоднозначная полоса касания исключена. Не доказательство всех скоростей.</li></ul><details><summary>Что специально не переписывалось</summary><p>Сохранения profilev4, Java-shell, Android ID/версии, зависимости, карты, исходные спрайты и шрифты — побайтно прежние. Правила XP/сундуков/бомб и очередность контакта/снарядов/регионального урона не изменены. Нет нового Vec для разделения старых и новых снарядов.</p><p>Движение героя внутри шага — отрезок между реальными конечными позициями. Скользящий путь у стены по подшагам не реконструируется. Вылет нового снаряда сохраняет прежнюю модель полного шага относительно текущей позиции героя.</p></details></section><section><h2>ЧТО ПЕРЕДАЁТСЯ</h2><p><b>Патч исходников поверх0.22</b> с безопасной проверкой SHA перед применением, регрессиями, сырыми логами и кадрами. Он не меняет уже опубликованные архивы0.22 и не притворяется новым APK.</p><aside>Android с этими правками не собран. Телефон/эмулятор, установка поверх прежней версии, touch/lifecycle, FPS/PSS и нагрев не проверены. Глобальный паритет боевых исходов и прирост FPS не заявляются.</aside><p><small>2026-12-07 · Автономный обзор: изображения встроены, внешних ресурсов нет.</small></p></section></main></html>'''
(R.parent/'EMBERFIELD-next-motion.html').write_text(h)
print('PASS motion patch audit',counts,'16frames; baseline/source/assets/manual pins matched; no Android release claimed')
