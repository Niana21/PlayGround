#!/usr/bin/env python3
from pathlib import Path
import json,html,base64,re
from readable_release77 import readable
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v77';load=lambda p:json.loads(p.read_text());e=html.escape
r=load(A/'release-audit.json');f=load(A/'feature-ledger.json');apk=load(A/'apk-integrity.json')
def mdtable(rows):
 return '|Сцена|0.76p50,мс|0.77p50,мс|0.77p95,мс|\n|---|---:|---:|---:|\n'+''.join(f'|{x["scene"]}|{x["baseline76_p50_ms"]:.5f}|{x["candidate77_p50_ms"]:.5f}|{x["candidate77_p95_ms"]:.5f}|\n'for x in rows)
changes='\n'.join(f'### {j}. {x["title"]}\n\n**Причина:** {x["cause"]}.\n\n**Код:** `{x["code"]}` — {x["change"]}.\n\n**Проверка:** `{x["verification"]}` — PASS полного прогона.\n'for j,x in enumerate(f['features'],1))
notes=f'''# Emberfield0.77.0 — «Факт и следствие»

Code78 / gen14. Следующий **комплексный этап**, а не утверждение об исчерпывающей проверке всех возможных ошибок. База — поставленная0.76.0,326SHA-входов заморожены до правок. **30 содержательных изменений**: графика, состояние акторов, жидкости/колба, геометрия путей и согласование физики с visual events. Документы, тесты, номер версии и прежние32пункта не входят в30.

## Главный результат

Рендер теперь читает материал и скорость **события**, а не пытается заново угадать прошлый контакт по уже изменившемуся миру. Контроль пути отличает видимый воздух за стеной от воздуха, куда могла попасть косметическая частица. Сохраняется разделение косметики и реальных материальных клеток.

Исправлены wet/oil статус, таймеры stagger/sleep, последний fuel tick, Mixed outlet при резерве воды, разные muzzle/flash origins, закрытые диагональные углы, клип колбы, glyphs при нулевой скорости. Добавлены независимые покрытия, оригинальные Rise/Fall позы и отдельная визуальная грамматика реальных Cast/Hit/Damage/Cache/Seal/Rest.

## Доказательства и честность эксперимента

- **1416passed/0failed**,19специальных ignored по умолчанию. Нужные light CPU/sequence и новый objects CPU выполнены отдельно. Workspace fmt/clippy и audit42 PASS.
- **330SHA-входов** текущей сборки; frozen0.60terrain oracle не изменялся, допуски не расширялись. Current slow terrain oracle также точен.
-14первичных контрактов прогнаны на production0.76: **13FAIL/1PASS**; после правок все PASS. Это13красных исходных контрактов, **не** заявление о13одинаково серьёзных багах или30найденных багах. Rise/Fall и совместные покрытия также являются требованиями визуального улучшения. Death-контроль прошёл на старом коде, не засчитан.
- Quiet/Land тест сначала зависел от других объектов. Он изолирован сравнением одинаковых кадров с событием и без; повтор на baseline подтвердил FAIL.
- Обнаружен ложный повтор baseline из общей same-version Cargo cache. Прогон14PASS **отброшен**, лог помечен invalid. Принудительная пересборка baseline дала корректные13FAIL/1PASS. Для финального сравнения SHA baseline и общий cfg(test) benchmark module проверяются отдельно,0.76/0.77бинарники имеют разные SHA. Подробности в CROSS-SYSTEM-SOURCE-AUDIT.
-66карт generation JSON совпадают с0.76; gen14не менялся. Основные8/8input-маршрутов Escaped. Все прежние успешные natural/seam cases сохранены по точной геометрии/seed, не только по доле успехов. Симуляционные исходники при этом **намеренно изменены**, их идентичность старой версии не заявляется.
-Prepared {r['prepared_roundtrips']}/{r['prepared_attempts']}, natural {r['natural_roundtrips']}/{r['natural_attempts']} — прежний явно расширенный3000-тиковый пилот; это не новая победа над0.76. Контрольные старые1500:16/38и4/7. Нет телепорта/лечения/перезапуска для улучшения результата.
-Reach/depth/combat/material/flask/wand audits PASS;4096колод/1 978 368oracle-состояний. APK signature/CRC/16KZIP/ELF/compile+strip/source pins PASS; новый aerial bank встроен, diagnostic hooks отсутствуют.
-41кадр настоящего Linux-клиента:28UI/title,5surface,8province; подготовленные камеры обозначены. Отдельно3общие подготовленные renderer fixtures старой и новой версии — **диагностика**, не screenshot естественного прохождения. Кнопки проверенных малых страниц внутри viewport,≥44px, без проверенных пересечений.

## Сравнение CPU — не FPS

### Объектный слой

Три чередующиеся пары,20warm+180measured на сцену. Слой emissive/objects/hero/flask, **без terrain/shading/UI/GPU**. Одинаковый общий набор входных данных. У legacy0.76нет новых medium/velocity snapshots; это явно ограничивает fixture. Сцена0 — sparse/aerial actor,1 —20foes+32shots+120motes,2 — wall/water/events. Визуальные digests намеренно отличаются: это не same-pixel optimization.

{mdtable(r['paired_objects_summary'])}
### Симуляция

Девять чередующихся пар Cave.step,30warm+120measured тиков. Одинаковые начальные gen14fixtures, но новые clock/feedback/cosmetic contracts допускают отличия последующего состояния. Это не рендеринг и не стоимость полного кадра.

{mdtable(r['paired_sim_summary'])}
Сырые пары и SHA — `artifacts/v77/paired-objects-cpu.json` и `paired-sim-cpu.json`. На насыщенной effects-сцене объектный слой подорожал0.15739→0.18528мс (+0.02789мс, около17.7%). Это известная цена новых форм и path checks, не ускорение. Небольшие колебания sim CPU не доказывают ускорение. Универсальное ускорение не заявляется. Результаты0.76terrain-бенчмарка не выдаются за измерение нового0.77object pass.

## Все30изменений: причина → код → проверка

{changes}

## Документация и оставшиеся границы

Прочитаны5страниц: SpriteComponent, ProjectileComponent(chunk0/2), ParticleEmitterComponent, SpriteAnimatorComponent, CharacterPlatformingComponent. Матрица «декларация→наш код→ограничение» и ссылки: `docs/CROSS-SYSTEM-SOURCE-AUDIT-77-RU.md`; реестр — `artifacts/v77/source-ledger.json`.

Точная Noita-parity не доказана: нет закрытого native engine/source, полного animation stack, сохранённой истории каждой projectile trajectory, whole-world physics или неограниченного overworld. Наши артефакты/банки/коэффициенты оригинальные, reference assets не импортированы. Документированный configurable флаг не означает, что каждый Noitaэффект использует его.

Android8+/ARM64/Vulkan1.1, development/debug; не проверены установка/обновление на physicalAndroid/emulator, multitouch/lifecycle, FPS/PSS/нагрев. Нет дискового сохранения забега/настроек и нового аудиобэкенда. Локальная SHA/CRC не подтверждает получение пользователем — проблема старых загрузок не объявлена решённой.

## Файлы

`EMBERFIELD-0.77.0.apk` — {apk['apk_bytes']:,}байт, отдельно от source ZIP.

SHA256: `{apk['apk_sha256']}`.

`emberfield77-source.zip` — соответствующие исходники/assets/тесты/доказательства, **без копии APK внутри**. Нет ключа подписи, SDK/NDK, caches или промежуточных.so. SOURCE_SHA256SUMS и APK_SHA256SUMS внутри; окончательный delivery.json рядом с пакетом создаётся после ZIP-проверки. Автономный визуальный обзор — START_HERE.html.
'''
notes=re.sub(r'(\d)([А-Яа-яЁё])',r'\1 \2',notes).replace('1416passed/0failed','1416 пройдено / 0 ошибок').replace('Noitaэффект','эффект Noita').replace('Emberfield0.77','Emberfield 0.77')
notes=readable(notes)
notes+='\n\nПодробные исходные FAIL-логи с большими RGBA-дампами без потерь сжаты в `artifacts/v77/audit-verbose-logs.zip`. SHA и инструкция восстановления: `audit-log-index.json` рядом с архивом.\n'
(R/'docs/RELEASE-0.77-RU.md').write_text(notes)
figures=[('reports/v0.77-landscape/surface-descent.png','Настоящий клиент0.77: естественный спуск, без подготовки героя/terrain'),('reports/v0.77-landscape/province-mycelium.png','Настоящий клиент0.77: подготовленная камера, неизменённый terrain'),('reports/v0.77-landscape/objects-76-2.png','Диагностический renderer0.76, общий подготовленный fixture, НЕ игровой screenshot'),('reports/v0.77-landscape/objects-77-2.png','Диагностический renderer0.77, тот же fixture, НЕ игровой screenshot')]
gallery=''
for path,label in figures:
 p=R/path;gallery+=f'<figure><img src="data:image/png;base64,{base64.b64encode(p.read_bytes()).decode()}" alt="{e(label)}"><figcaption>{e(label)}</figcaption></figure>'
features=''.join(f'<li><strong>{e(x["title"])}</strong><small>{e(x["cause"])} → {e(x["change"])}<br>PASS: {e(x["verification"])}</small></li>'for x in f['features'])
def table(rows):return '<table><tr><th>Сцена</th><th>0.76p50</th><th>0.77p50</th><th>0.77p95</th></tr>'+''.join(f'<tr><td>{e(str(x["scene"]))}</td><td>{x["baseline76_p50_ms"]:.4f}</td><td>{x["candidate77_p50_ms"]:.4f}</td><td>{x["candidate77_p95_ms"]:.4f}</td></tr>'for x in rows)+'</table>'
s='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Emberfield0.77 — Факт и следствие</title><style>:root{color-scheme:dark}*{box-sizing:border-box}body{margin:0;background:#101718;color:#dce1d1;font:16px/1.7 system-ui,sans-serif}main{max-width:1140px;margin:auto;padding:30px 22px}header{padding:36px;border:1px solid #647b6d;background:linear-gradient(135deg,#2c3d35,#1c292d)}h1{font-size:clamp(40px,7vw,78px);line-height:1.07;margin:20px 0}h2{margin-top:42px;color:#b7ccb1}.eyebrow{font-size:12px;letter-spacing:.2em;color:#afc0ac}.pills{display:flex;flex-wrap:wrap;gap:10px}.pills b{background:#384d40;padding:8px 12px}.warning{border-left:4px solid #bba06c;padding:18px;background:#292f27}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,440px),1fr));gap:16px}figure{margin:0;background:#1b292b;border:1px solid #3b514a;align-self:start}img{display:block;width:100%;image-rendering:pixelated}figcaption{padding:12px 15px;font-size:13px}small{display:block;color:#a8bcaf;overflow-wrap:anywhere}li{margin:15px 0}table{width:100%;border-collapse:collapse}th,td{text-align:left;padding:8px;border-bottom:1px solid #3c5149;font-variant-numeric:tabular-nums}code{overflow-wrap:anywhere}footer{color:#9fb3a7;font-size:13px;margin-top:35px}</style><main><header><div class="eyebrow">EMBERFIELD / 0.77.0 / CODE78 / GEN14</div><h1>Факт<br>и следствие</h1><p>Скорость до удара. Материал в момент контакта. Эффект только там, куда он мог попасть. Комплексный проход по связям симуляции и изображения.</p><div class="pills"><b>30 изменений кода</b><b>1416 тестов</b><b>41 реальный кадр</b></div></header><p class="warning"><strong>Android8+/ARM64/Vulkan1.1 · development/debug.</strong> Подпись/структура APK проверены. Телефон, установка, касания, lifecycle и FPS не проверены. Точная Noita-parity не доказана, дискового сохранения нет.</p><h2>Главные конфликты</h2><p>Мокрый враг показывал цвет масла; оглушение замораживало flash. Последний расход топлива скрывал реально применённую тягу. Mixed outlet останавливался на резервной воде, хотя масло оставалось доступно. Короткие sampled rays срезали закрытый диагональный угол. Это исправления связей, не только палитры.</p><p>Теперь события сохраняют материал и скорость, визуальная FIFO защищает важные сигналы, косметические motes сталкиваются с сеткой без передачи тепла/массы. Rise/Fall имеют собственные позы; Cast/Hit/Damage/Cache/Seal/Rest — разные ограниченные формы с конечной прозрачностью.</p><h2>Настоящий клиент и контролируемое сравнение</h2><div class="grid">'''+gallery+'''</div><h2>30 причин → изменений → проверок</h2><p>Тесты/документы/версия/сохранённые механики не считаются улучшениями.13исходных красных контрактов и1прошедший контроль на baseline; это не заявление о30найденных багах.</p><ol>'''+features+'''</ol><h2>Аудит самого аудита</h2><p>Изолирован Quiet/Land тест, зависевший от других объектов. Отброшен ложный baseline-прогон из общей same-version Cargo cache; после принудительной пересборки старой версии13FAIL/1PASS. Контроль смерти прошёл и не засчитан. Финальные baseline SHA, общий benchmark module и разные0.76/0.77бинарники проверены.</p><h2>CPU объектного слоя, мс</h2><p>3чередующиеся пары,20warm+180measured. Только emissive/objects/hero/flask, не terrain/UI/GPU/полный кадр. Одинаковые общие fixtures; старые cues не имеют новых medium/velocity snapshots. Визуальные digests намеренно отличаются.</p>'''+table(r['paired_objects_summary'])+'''<h2>CPU симуляции, мс</h2><p>9чередующихся пар Cave.step,30warm+120measured. Одинаковые начальные gen14fixtures; clocks/feedback/cosmetics намеренно изменены. Это не FPS телефона. Effects-сцена объектного слоя:0.15739→0.18528мс (+17.7%, +0.02789мс), то есть дороже. Малые колебания sim CPU не считаются доказанным ускорением.</p>'''+table(r['paired_sim_summary'])+'''<h2>Не ослабляя эталоны</h2><p>1416passed/0failed,330SHA-входов, неизменный frozen0.60terrain oracle и прежние допуски.66generation maps совпадают;8основных маршрутов Escaped. Все ранее успешные natural/seam cases сохранены. Старый расширенный пилот3000тиков не выдан за новую победу.</p><h2>Документация и границы</h2><p>5прочитанных страниц: SpriteComponent, ProjectileComponent(chunk0/2), ParticleEmitterComponent, SpriteAnimatorComponent, CharacterPlatformingComponent. Полная матрица фактов/нашей реализации/ограничений: docs/CROSS-SYSTEM-SOURCE-AUDIT-77-RU.md. Декларации не раскрывают закрытый native engine. Новых заимствованных reference assets нет.</p><p>Нет полного animation stack, исторической траектории каждого projectile bounce, whole-world solver, безграничного overworld, disk save или physicalAndroid доказательства. Этот этап не означает, что найдены все возможные дефекты.</p><p class="warning">Получение файлов пользователем пока не подтверждено. SHA/CRC локального APK не доказывают исправление старой проблемы загрузки. APK скачивается отдельно от исходников.</p><footer>Все30пунктов: docs/RELEASE-0.77-RU.md<br>APK SHA256: <code>'''+apk['apk_sha256']+'''</code><br>Автономный отчёт: стили и настоящие изображения встроены.</footer></main></html>'''
(R/'START_HERE.html').write_text(s)
print('Generated0.77release notes and offline overview',len(s.encode()))
