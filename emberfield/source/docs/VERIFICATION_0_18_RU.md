# EMBERFIELD 0.18.0 — завершённые проверки

VersionCode 19 · development APK / unsigned AAB.

## Код, графика и регрессии

- **411 тестов PASS: 346 sim + 65 game**, 9 новых. fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Перерисованы 42 кадра трёх героев и 18 кадров fire/ice/blink. Добавлены 3 отдельных dash-клипа × 4 кадра: всего 72 текущих кадра в 15 затронутых клипах. Все упакованные кадры различны внутри своего клипа.
- Main atlas: 596 областей, прежние размеры/координаты. Actions: 112 областей вместо 100, прежние 100 по пикселям и размещению идентичны0.17; новые12в прежних свободных слотах. Environment/terrain неизменны. Launcher нарисован из нового героя.
- RGBA трёх страниц 20.6875 МиБ, +0 байт; не PSS. Повторная генерация ресурсов и launcher детерминирована. Grid/alpha/bounds/disjoint/font/i18n/placeholders/previewcards — PASS.
- Два новых теста сначала воспроизведены на0.17: rapid volleys не достигали recovery-позы; часы сокращали заданную8sостановку до4s. Первый дефект относится к реальной скорострельности; второй — защитный сценарий, естественный источник0.17не превышал4s. Логи fail→pass сохранены.
-7pickup-policy тестов: запас при полномHP, несколько флаконов в одномподборе, отложенное лечение, дальность, смерть, Choosing, refresh/max-duration. Изменение траты лечения — намеренная доработка механики.
- **288 baseline/current combat fixtures ×90ticks =25920ticks**: совпали хеши последовательностей Player без attack_flash/врагов/снарядов/зон/дуг/фазы/убийств и число разныхID снарядов. 32seed ×3героя ×haste1/3/5. Это конечная hash-регрессия, не побайтовое сравнение всего Game и не доказательство отсутствия коллизий хеша. Намеренный резерв лечения проверяется отдельно.
- Baseline: sourceZIP0.17 SHA256 `98a1c2a2d50fe7ecd99a0b34b462f3286949a3ad3dd2b6791d5197f416af436e`; код симуляции извлечён из настоящего доставленного архива, не воссоздан вручную.

## Запущенная игра

**55 текущих Linux-кадров**:25map/survey/pause,2развивающегося боя,8showcase/settings,8treasure и12hero(idle/walk/dash/journal). Файлы проверены поSHA256, значимые кадры дополнительно осмотрены. Это не автоматическое доказательство художественного качества.

Инъекции раскрыты вJSON: обычные карты seed42/position480,320/1000HP; combat elapsed41/Orbit1, затем настоящий AI; showcase elapsed80/заданные уровни/3актора. Treasure:TimeStop10000/без естественных спавнов/1000HP, отдельные3/32сундука, подготовленные рецепты. Heroes читают hero из профиляv4; используют ready-fixture, движениеD и настоящий Shift-dash, не вставленныйтаймерпозы. Все три героя, High/Balanced/Low, reducedon/off. Это не естественные прохождения с нуля. Настройка reduced переключается указателем; проверяются немедленная запись и сохранность статистики.

Рендергероя и его dash-следов выбирает actions-page для новых кадров и возвращается к main-page после рывка. Проверка переноса всех прежних action-pixels исключает незаметную замену enemywarnings. Читаемость densecombat не гарантирована на всех дисплеях.

## Симуляция и нагрузка

288/288изолированных и1440/1440расширенных маршрутов;840сценариевсборок;96смертных scripted-runs: **17Won / 79Lost**. 8×300sCPUstress — PASS. Параллельно работали сборки: тайминги не чистоеperformanceA/B и не phoneFPS. Не доказаны универсальный баланс/ускорение/отсутствиеошибок.

## Android

APK: `artifacts/emberfield-0.18.0-arm64-debug.apk`, 51122992 байт.

SHA256: `ad89fb732cf3309e47552e2d054443e12bf5a1ede38f34c08125b47518b74d3c`.

AAB: `artifacts/emberfield-0.18.0-arm64-unsigned.aab`, 15884199 байт, unsigned.

ID `org.emberfield.prototype.remains`; API26+/target36/ARM64/Vulkan1.1/sensorLandscape. ПодписьAPK/CRC/16КБ ZIP и ELFalignment/тождествоnativeAPK-AAB/актуальныеembeddedassets иfont/JSON/i18n/launchericon/immersiveDEX-JNI/отсутствиеdebugQA-hooks — PASS.

Сертификат `6afc39f2780cf7ef46cd89fd229d6c23b4a2df8a5044503ba54c409f0edc8c1b` — тот же0.6.1+ и0.17. Формат профиляv4 не менялся. Обновлять без удаления для сохранения прогресса; фактическая установка-обновление на телефоне не испытана.

## Воспроизведение и ограничения

`scripts/verify.sh`, `check_assets.py`, `check_previews.py`, `review_heroes_v18.py`, `animationreplay`(baseline/current), diagnosticbins, `capture_heroes.py`, `capture_maps.py`, `check_map_captures.py`, `capture_combat.py`, `capture_effects.py`, `capture_treasure.py`, `android.sh`, `check_android.py`, `release_audit_v18.py`, `check_offline_v18.py`, `package.py`, `verify_package.py`.

Галерея требует sourceZIP0.17 с указаннымSHA256; генерация текущихassets его не требует. НужныRust1.90, JDK21, AndroidSDK/NDK; дляruntime Vulkan/Xvfb/xdotool/ImageMagick. SDK/targets/кеши/ключи подписи не архивируются. Старыеv17отчёты — только история.

Нет физическогоAndroid/эмулятора, phoneFPS/PSS/нагрева/multitouch/Back/focus/surface lifecycle, испытаний16КБkernel-device или охвата80%устройств. Нет магазинной подписи, звука и восстановления забега, новых карт/врагов/оружия. ReducedFlashes — частичное подавление, не полныйmotionoff и не медицинская гарантия. Останки3–4наубийство/cap768/noTTL/расталкивание сохранены.

Подробный разбор: `ART_DIRECTION_0_18_RU.md`. CRC/хеши содержимого архивов проверяются после упаковки; внешний PACKAGE-REPORT содержит окончательные хешиZIP/APK/AAB и не включается внутрь самого себя.
