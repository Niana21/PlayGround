#!/usr/bin/env python3
"""Generate0.15 factual acceptance report from audited artifacts."""
from pathlib import Path
import json
R=Path(__file__).resolve().parents[1]
s=json.loads((R/'artifacts/improvement-summary-v15.json').read_text());a=json.loads((R/'artifacts/package-integrity-v15.json').read_text());art=s['art']
assert s['version']==a['version']=='0.15.0'
t=f'''# EMBERFIELD0.15.0 — приёмка визуального прохода

07.12.2026 · versionCode16 · Rust1.90/Bevy0.17.3 · Android landscape · RU/EN.

## Проверенный объём

- **379тестов =328sim +51game**,11новых. Прежние тесты не удалялись; тест мгновенного залпа лесного босса обновлён под новый предупреждаемый контракт.
- fmt/strictClippy обоих crates/all-targets:PASS. Desktop/release diagnostics/Android debugAPK/unsignedAAB:PASS.
- **156изменённых областей главного атласа:**144кадра24существующих врагов/боссов +12кадров атак3героев. Новых видов0.
- Новая action-page:96кадров способностей24типов +4знака угроз,100непересекающихся областей.
- Изменены8ground-textures и8финальных карточек. Районы/столкновения/props-placement не менялись.
- 327RU/ENключей, glyph/placeholder parity,2×2grid,4alpha-levels,палитры/границы/непересечение регионов и различие поз:PASS. У24перерисованных walk-clips минимум3разных кадра; у3героев4разные attack-позы; все пары windup/release имеют разные кадры.
- Повторная генерация арта детерминирована по полным хешам assets/icon.

Разбор дизайна, исследования VS и ограничений: `PIXEL_READABILITY_0_15_RU.md`. Галерея **ART_REVIEW.html — исходный арт, не runtime-скриншоты**.

## Бюджет

Основной2048×1728=13.5МиБRGBA,окружение1024×1280=5МиБ,новая1024×560=2.1875МиБ;итого20.6875МиБ трёх страниц против18.5. Не PSS/VRAM-измерение; не включены другие ресурсы, выравнивание и драйвер. Отдельная страница может менять batching; универсальный ростFPS не заявлен.

## Доказанный старый дефект и новые состояния

`warning-regression-before-v15.log`: новый тест на0.14 воспроизводит отсутствие подготовки лесного босса. В0.15 он сначала0.7с предупреждает/стоит, затем выпускает8снарядов, после чего cooldown2.3с. Номинальная сумма3с,с квантованием30Гц. Полный пул снарядов не переполняется; новая попытка предупреждается заново.

`action_left`0.18с связан с реальным разрешением/очередью способности. Проверены TimeStop/истечение, отсутствие pose-release при подавленном боссовом залпе. Summon-поза означает постановку попытки в очередь, не гарантию нового врага при полном enemy-pool.

Подготовка выше hit-flash; кадр определяется симуляционным временем состояния, а не wall-clock. Фиксированный рывок/веер смотрит поdash_dir даже при переходе игрока на другую сторону. Кастер с живым наведением сохраняет наведение.

Проверки culling: частичная видимость большой графики, отбрасывание маленьких полностью невидимых спрайтов, поворот длинной угрозы. Общий cull теперь использует AABBsize/angle вместо固定180/190. Ранний enemy-cull не удаляет offscreen-источник до построения его предупреждений. Это не полная гарантия всех будущих per-effect предварительных отсечений.

ПолосыHP/statusmarker больше не проходят по голове:позиция считается по высоте текущего кадра иscale,с8единицами запаса. Тест80/96px×5масштабов. Промежуточный реальный кадр до исправления:`artifacts/healthbar-before-fix-v15.png`;финальные35кадров захвачены повторно после изменения.

## Самопроверка предварительного диагноза

Подозрение на старые props в финальных preview **опровергнуто**: старый промежуточный рисунок уже перезаписывался корректной финальной стадией. Первый тест проверял не тот формат композиции. Он отброшен, его лог явно помечен как невалидный (`preview-audit-invalid-test-v15.log`). Правильный `check_previews.py` проходит и0.14,и0.15 (`previews-before/after-v15.log`). Удалена лишь неиспользуемая работа генератора. Нельзя считать это исправленным игровым багом.

## Регрессии симуляции

| Проверка |0.14|0.15|
|---|---:|---:|
| Изолированные маршруты /288 |{s['isolated']['before']}|{s['isolated']['after']}|
| Расширенные /1440 |{s['extended']['before']}|{s['extended']['after']}|
| Контакт движущейся толпы /1024 |{s['crowds']['contact_before']}|{s['crowds']['contact_after']}|

Ни одного потерянного успешного маршрута.8биомов×5seed×радиусы10/16/30×12стартов/до60с/прибытие<80. Это конечный набор, не доказательство всех seed/тел/толп.

Crowd16×64врага×1800тиков:стеновых нарушений0. Контакт<100хотя бы однажды; не баланс-тест естественного забега. XPchase:collected={s['gem']['after']['collected']},time={s['gem']['after']['seconds']}s,XP={s['gem']['after']['xp']}.

840сценариев сборок×1800тиков=50400симулированных секунд.96смертных scripted-runs: **{s['mortal_outcomes']['Won']}Won/{s['mortal_outcomes']['Lost']}Lost**. Новый боссовый warning меняет бой; сравнение исходов не является доказательством баланса.

Baseline — доставленный0.14sourceZIP SHA256 `{art['baseline_source_sha256']}`. BeforeCSV взяты из финальных артефактов0.14; хеши/тождественность fixture-source зафиксированы в`baseline-provenance-v15.json`. Результаты не получены пересборкой старого и нового кода в общем target.

## CPUstress

8×300с/9000тиков, invulnerable герой, desktopCPU; **не AndroidFPS**. Старые числа даны для контекста, не чистое идентичное performance A/B. Популяция/бой и шум сервера различаются; не обещаем ускорение всех карт.

|Биом|p99 CPUtick,мс|max,мс|
|---|---:|---:|
'''
for row in s['stress']:t+=f"|{row['biome']}|{row['p99']:.4f}|{row['max']:.4f}|\n"
t+=f'''
## Runtime

25кадров текущего Linux Bevy-билда:8карт,RU/EN,960×540/1280×720/2400×1080;проверены центр героя/Back,непустые края,различие8карт,отсутствиеpanic/ERROR. QA:seed42/позиция480,320/1000HP,обычное стартовое оружие/режиссёр. `reports/v0.15/runtime-checks.json`.

Ещё8реальных окон — **явные action-fixtures**:те жеseed/позиция,TimeStop10000с,3местныхактора с заданнымиwindup0.6/action_left0.16. Это постановочные состояния для просмотра поз/направлений, не естественные забеги, не баланс и неFPS. `reports/v0.15/action-runtime-checks.json`.

Ещё2сцены развивающегося боя:Forest/Storm,elapsed41с/1000HP/Orbit1 инъецированы,затем30с wall-time с реальнымиAI/director и клавишей1каждые2с и короткой финальной серией для разрешения очереди level-choice. Windup/TimeStop не инъецированы. Это не естественная прогрессия с нуля и неFPS. `reports/v0.15/combat-runtime-checks.json`.

Первая попытка runtime в восстановленной среде прервалась из-за отсутствующей Linux-библиотекиlibxkbcommon-x11,а не найденной игровой ошибки. Зависимости libxkbcommon-x11/libxcb-xkb извлечены изDebianпакетов в scratchLD_LIBRARY_PATH; затем захват повторён. Первый лог сохранён `runtime-first-attempt-missing-library-v15.log`. Итоговые логи относятся к завершённому повтору. QAпеременные отсутствуют вAndroidnative.

Сборочный pipeline первой попытки был остановлен проверкойJAVA_HOME:в среде сохраниласьJRE21,но не полныйJDK21. В scratch восстановлены согласованныеJDK/JRE21пакеты;Androidсборка повторена. Это проблема среды,не исправленный игровой баг. Итоговые fmt/tests/Clippy/desktop-логи пересозданы после последней правки healthbar;диагностический sim-код от неё не менялся.

## Android package

- APK:`artifacts/emberfield-0.15.0-arm64-debug.apk`,{a['apk_bytes']}bytes.
- SHA256:`{a['apk_sha256']}`.
- AAB:`artifacts/emberfield-0.15.0-arm64-unsigned.aab`,{a['aab_bytes']}bytes, **unsigned**.
- ID:`{a['application_id']}`,versionCode16,label:`{a['launcher_label']}`,sensorLandscape,target36/API26+,ARM64,Vulkan1.1.
- СертификатSHA256:`{a['certificate_sha256']}`,тот же0.6.1+.
- ПодписьAPK,CRCAPK/AAB,16КБZIP/ELFalignment,одинаковыйnativeвAPK/AAB,встроенныеактуальныеatlas/actions/environment/terrain/i18n/font,JNI/DEXimmersive bridge,отсутствиеQA-hooks:PASS.

Устанавливать поверх0.14/0.13/0.12 без удаления для сохранения профиля; фактическая установка-обновление на телефоне не проверена. Ключ подписи не архивируется. APKdevelopment/debug,неproduction/store-ready.

## Сохранённый контракт

8земель,3героя,6атакующих систем/эволюций,6пассивных слотов/5рангов,8оригинальных обетов,RU/EN,пиксельный шрифт/арт,непрерывный бой.3–4куска мяса с костями на убийство,cap768,безTTL;толкают герой И живые враги. Настройки качества/контраста/чисел урона сохранены;Particles не является полным FlashingVFX-off.

## Повторение проверки

`scripts/verify.sh`,диагностическиеbins,`check_assets.py`,`check_previews.py`,`android.sh`,`check_android.py`,`capture_maps.py`,`check_map_captures.py`,`capture_actions.py`,`capture_combat.py`,`check_improvements.py`,`make_verification.py`,`make_overview.py`,`package.py`,`verify_package.py`.

Для воспроизведения самой галереи before/after дополнительно нужен прежнийsourceZIP0.14с указаннымSHA256 (`make_art_review.py PATH`). Для генерации актуальных игровых ресурсов старый архив не нужен. ДляAndroidнужныRusttarget/SDK/NDK/JDK21и свойdevelopmentkeystore; дляruntimeLinux/Xvfb/xdotool/ImageMagick/Vulkan/X11libs. Кэши/targets/SDK/ключи не включены.

Полный/sourceZIP проверяются после упаковки поCRC,безопасным уникальным путям иSHA256каждогочлена. Внешний `EMBERFIELD-0.15.0-PACKAGE-REPORT.txt` содержит финальные хеши. Он создаётся после упаковки, без изменения checksummedtree.

## Не подтверждено

ФизическийAndroid/эмулятор,FPS/PSS/нагрев/энергия/80%устройств,multitouch/Back/focus/surface lifecycle/16КБkernel-device,готовыйбаланс,production-signing/store-readiness. Звук,полныйFlashingVFX-off и восстановление незаконченного забега не реализованы. RuntimeLinux/серверныйCPU/статическаяAPK-проверка не заменяют эти испытания.
'''
t=t.replace('固定','фиксированных')
(R/'docs/VERIFICATION_RU.md').write_text(t)
print('PASS verification report',len(t.encode()),'bytes')
