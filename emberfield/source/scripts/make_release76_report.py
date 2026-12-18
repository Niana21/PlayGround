#!/usr/bin/env python3
"""Offline current release report; genuine captures only, no concept art."""
from pathlib import Path
import json,html,base64
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v76';load=lambda p:json.loads(p.read_text());e=html.escape
r=load(A/'release-audit.json');f=load(A/'feature-ledger.json');i=load(A/'apk-integrity.json')
rows=r['paired_raster_summary'];table='|Сцена|0.75 p50, мс|0.76 p50, мс|0.76 p95, мс|\n|---|---:|---:|---:|\n'+''.join(f'|{x["scene"]}|{x["baseline75_p50_ms"]:.4f}|{x["candidate76_p50_ms"]:.4f}|{x["candidate76_p95_ms"]:.4f}|\n'for x in rows)
changes='\n'.join(f'### {j}. {x["title"]}\n\n**Причина:** {x["cause"]}.\n\n**Код:** `{x["code"]}` — {x["change"]}.\n\n**Проверка:** `{x["verification"]}` — PASS в полном прогоне.\n'for j,x in enumerate(f['features'],1))
notes=f'''# Emberfield0.76.0 — «Силуэт и отклик»

Android code77 / gen14. База — **поставленная0.75.0**, не незавершённая ветка. **32 содержательных изменения** рабочего кода: восемь заранее воспроизведённых дефектов и24другие визуальные/конвейерные доработки. Тесты, документация, номер версии, исследование, диагностический atlas, рефакторинг колбы и сохранённые механики не входят в32.

## Что проверено

- 1380passed,0failed;18специализированных тестов по умолчанию ignored. Light CPU/sequence и terrain CPU запущены отдельно. fmt, clippy workspace/all-targets/-Dwarnings и audit42.
- 326 SHA256-входов сборки; предыдущие324проверены и заморожены до правок.
- 8/8 заранее воспроизведённых FAIL→PASS: см.`artifacts/v76/before.log`, `after-second.log`, финальный `release-tests-all.log`.
- Замороженный0.60oracle неизменен. Допуски не расширены; сохранено только ограниченное ещё в0.75 RockClay/Humus отклонение≤8RGB. Независимый current slow oracle также проверяет cache.
- 66карт: simulation sources SHA-идентичны0.75; JSON generation/routes совпадают, кроме метаданных версии. Основные8/8маршрутов Escaped; reach/depth/flask/combat/material/wand audit PASS.4096колод и1 978 368oracle-состояний.
- Prepared30/38 и natural7/7 — **те же** результаты прежнего расширенного3000-тикового пилота, не новая победа над0.75. Старый1500бюджет16/38и4/7. Ни контроль, ни ресурсы, ни геометрия не изменены.
- 41настоящий кадр Linux:28title/UI,5surface,8province. UI assertions проверяют соответствующие кнопки≥44px, нахождение внутри малых viewport и отсутствие пересечений. Подготовленные камеры/сцены явно отмечены. Отдельный atlas — прямой вызов настоящих render-функций, **не** screenshot естественного забега.
- APK: прежний сертификат, подпись, CRC,16KBZIP/ELF, native соответствует compile+strip, assets встроены, диагностические hooks отсутствуют.

## Остановленные регрессии

Экспериментальное затемнение нижнего контакта камня с водой нарушило два frozen raster теста. Эффект удалён, не посчитан улучшением, эталон и допуски не переписаны. Сохранено эквивалентное переиспользование соседних чтений.

Тест локализаций поймал устаревшую edition-строку после смены версии: исправлены оба каталога и Android label. Это обслуживание релиза, не один из32 пунктов. Сравнение route JSON учитывает смену поля version и требует точного равенства остальных данных; первая чересчур строгая проверка метаданных не была регрессией симуляции.

## Производительность — только terrain CPU

Три чередующиеся пары75/76 без параллельных сборок/игрового клиента. Одинаковый gen14,300измерений на сцену после20прогревочных; медиана трёхp50/p95. Внутри каждой версии current slow oracle точен. SHA бинарников и входов записаны. Это **не** полный кадр, не shader/GPU, не Android и не FPS. Проверка идентичности terrain digest проводится отдельно.

{table}
Сцены0–3 фиксированы,4 — движущаяся камера. Ленивое вычисление нужной Rock/Soil ink family сокращает избыточную работу промахов; фактический эффект оценивается по этим числам, не по одному названию оптимизации. Измерения общей стоимости нового actor/particle слоя отдельно не проводились. Результат не доказывает устранение каждой исторической CPU-регрессии или универсальное ускорение игры.

## Все32 изменения: причина → код → проверка

{changes}

## Источники и границы

`docs/STYLE-SOURCE-AUDIT-76-RU.md` — SpriteComponent, ConfigExplosion и8закреплённых публичных XML, их URL/SHA/тайминги. Публичные декларации не раскрывают native engine. Наши assets/контур/коэффициенты/палитры собственные; **точное совпадение с Noita не доказано**. HEAD зеркала не подтверждает последний игровой релиз. Reference assets не входят в APK/исходники.

Android8+/ARM64/Vulkan1.1, development/debug. Нет physicalAndroid/emulator install/update, touch/lifecycle, thermal/PSS/FPS-доказательства. Нет дискового сохранения забега/настроек, нового аудиобэкенда, полной whole-world физики или неограниченного overworld. Сохраняется конечный физический восточный buttress; изменена только его декоративная exposed stripe. Для8непройденных подготовленных seam-попыток универсальное решение не заявлено.

Проблема скачивания старых сборок не объявлена решённой. Проверка целостности локального файла не доказывает его получение пользователем.

## Доставка

APK отдельно: `EMBERFIELD-0.76.0.apk` ({i['apk_bytes']:,}байт).

SHA256: `{i['apk_sha256']}`.

`emberfield76-source.zip` — соответствующие исходники, assets, тесты и доказательства; **без копии APK внутри**, чтобы не заставлять скачивать один бинарник дважды. Внутри SOURCE_SHA256SUMS и APK_SHA256SUMS. Ключ подписи/SDK/NDK/промежуточные.so не включены. Окончательные SHA/CRC/source manifest и snapshotbudget — в `artifacts/v76/delivery.json` рядом с пакетом.
'''
(R/'docs/RELEASE-0.76-RU.md').write_text(notes)
gallery=''
for path,label in [('reports/v0.76-release/01-title-desktop.png','Титул · настоящий клиент'),('reports/v0.76-landscape/surface-entrance.png','Естественный вход · реальное управление'),('reports/v0.76-landscape/province-mycelium.png','Мицелий · подготовленная камера, terrain не редактирован'),('reports/v0.76-landscape/province-timber.png','Крепи · подготовленная камера'),('reports/v0.76-landscape/style76-actual-renderer.png','Диагностический atlas · render-функции, не игровой screenshot')]:
 p=R/path;gallery+=f'<figure><img src="data:image/png;base64,{base64.b64encode(p.read_bytes()).decode()}" alt="{e(label)}"><figcaption>{e(label)} · Linux, не телефон</figcaption></figure>'
features=''.join(f'<li><strong>{e(x["title"])}</strong><br><small>{e(x["cause"])} → {e(x["change"])}<br>Проверка: {e(x["verification"])}</small></li>'for x in f['features'])
t='<table><tr><th>Сцена</th><th>0.75p50</th><th>0.76p50</th><th>0.76p95</th></tr>'+''.join(f'<tr><td>{x["scene"]}</td><td>{x["baseline75_p50_ms"]:.3f}</td><td>{x["candidate76_p50_ms"]:.3f}</td><td>{x["candidate76_p95_ms"]:.3f}</td></tr>'for x in rows)+'</table>'
s='''<!doctype html><html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Emberfield0.76 — Силуэт и отклик</title><style>:root{color-scheme:dark}*{box-sizing:border-box}body{margin:0;background:#101718;color:#dce1d1;font:16px/1.7 system-ui,sans-serif}main{max-width:1100px;margin:auto;padding:30px 22px}header{padding:36px;border:1px solid #60776d;background:linear-gradient(130deg,#283c36,#1b272b)}h1{font-size:clamp(38px,7vw,76px);line-height:1.08;margin:20px 0}h2{margin-top:42px;color:#b5c8ae}.eyebrow{font-size:12px;letter-spacing:.18em;color:#acbeb2}.pills{display:flex;flex-wrap:wrap;gap:10px}.pills b{background:#354842;padding:8px 12px}.warning{border-left:4px solid #bda06a;padding:18px;background:#292e26}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,430px),1fr));gap:16px}figure{margin:0;background:#1c292b;border:1px solid #3b514a;align-self:start}img{display:block;width:100%;image-rendering:pixelated}figcaption{padding:12px 15px;font-size:13px}li{margin:14px 0}small{color:#a8bcb0;overflow-wrap:anywhere}code{overflow-wrap:anywhere}table{width:100%;border-collapse:collapse}td,th{text-align:left;padding:9px;border-bottom:1px solid #3a5148;font-variant-numeric:tabular-nums}footer{margin:35px 0;color:#9fb3a7;font-size:13px}</style><main><header><div class="eyebrow">EMBERFIELD / 0.76.0 / CODE77 / GEN14</div><h1>Силуэт<br>и отклик</h1><p>Видимость, исходная прозрачность, состояние тела и материал под ногами — согласованный визуальный проход, а не только новая палитра.</p><div class="pills"><b>32 изменения кода</b><b>1380 тестов</b><b>41 реальный кадр</b></div></header><p class="warning"><strong>Android8+ / ARM64 / Vulkan1.1 · development/debug.</strong> Подпись и структура проверены; установки/касания/lifecycle/FPS на телефоне не проверялись. Точное совпадение с Noita не доказано. Забег не сохраняется на диск.</p><h2>Что увидишь</h2><p>Выборочный контур внутри силуэтов, согласованный hurt signal, влажность и масло на реальных пикселях тела; индивидуальные часы и разворот врагов. Различимые payloads, скоростные хвосты с обрывом у стены, настоящая доля смеси в колбе; пыль/всплески читают материал события. Исправлены потеря draw-mask, пропадание source alpha, невидимое преломление, пузырь вне среды и световой бюджет.</p><h2>Настоящий рендер</h2><p>Подготовленные камеры обозначены. Atlas — прямой вызов реальных render-функций; не proof естественного прохождения. Ни один кадр не дорисован.</p><div class="grid">'''+gallery+'''</div><h2>32 причины → изменения → проверки</h2><p>Восемь дефектов воспроизведены FAIL до правок, затем PASS. Остальные пункты — содержательные визуальные/конвейерные улучшения, не заявление о32найденных багах. Документация/тесты/номер версии не посчитаны.</p><ol>'''+features+'''</ol><h2>Проверки не ослаблялись</h2><p>Замороженный0.60oracle неизменен, допуски не расширены. Нижний wet-contact эксперимент, нарушивший эталон, отклонён.1380тестов,326SHA-входов,66карт и8основных маршрутов Escaped. Симуляционные исходники/gen14 сохранены; seam/natural цифры прежнего расширенного пилота, не новая победа.</p><h2>Terrain CPU, мс — не FPS</h2><p>Медиана3чередующихся пар на одинаковых gen14сценах;300измерений/сцену после20прогревочных. Собственный current slow oracle в обеих версиях. Фиксированные сцены0–3, движущаяся камера4. Нет измерения полного кадра, нового actor-pass, GPU или телефона; универсальное ускорение не заявляется.</p>'''+t+'''<h2>Документация и ограничения</h2><p>Изучены SpriteComponent/ConfigExplosion и8закреплённых публичных XML. Наши текстуры и алгоритмы оригинальные; декларации не раскрывают закрытый native engine. HEAD зеркала не подтверждает последний релиз Noita. Нет whole-world solver, неограниченного overworld или дискового сохранения.</p><p>Полный разбор: docs/RELEASE-0.76-RU.md. Реестр: artifacts/v76/feature-ledger.json. Источники: docs/STYLE-SOURCE-AUDIT-76-RU.md.</p><p class="warning">Проблема скачивания старых APK не объявлена решённой. Локальный SHA/CRC не доказывает получение файла пользователем. APK скачивается отдельно; source ZIP не дублирует его.</p><footer>APK SHA256: <code>'''+i['apk_sha256']+'''</code><br>Автономный отчёт: изображения и стили встроены; сеть не требуется.</footer></main></html>'''
(R/'START_HERE.html').write_text(s)
print('Generated RELEASE-0.76 and offline overview',len(s.encode()))
