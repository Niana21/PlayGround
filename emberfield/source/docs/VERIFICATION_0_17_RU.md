# EMBERFIELD0.17.0 — завершённые проверки

VersionCode18 · development APK / unsigned AAB.

## Код и ресурсы

- **402 теста PASS: 338 sim + 64 game**,13 новых. fmt, строгий Clippy обоих crates со всеми targets, desktop build — PASS.
- Два новых теста воспроизводят затирание списка одновременных сундуков на0.16:0passed/2failed. После исправления все7treasure-регрессий проходят. Награды раньше выдавались; терялся именно предыдущий feedback.
- Проверены сброс следующего пакета,32сундука/не более160наград,заморозка Choosing,баны/активированные эволюции,чистота запроса готовности без расхода RNG. UI-тесты:эволюция не первая в списке,агрегация/лимит строк,пустой список;RU/EN. Рендер-тесты:пауза/5fps/фазаID/reduced.
- Пять перерисованных предметов × четыре разных упакованных кадра + статичный знак готового рецепта.596disjoint regions вместо580,но та же страница2048×1728 и прежние координаты всех областей.
- RGBA трёх страниц20.6875МиБ,+0байт. Это не PSS. Повторная генерация ресурсов детерминирована;grid/alpha/bounds/font/i18n/placeholders/previewcards — PASS.
- **2304 состояния одиночных сундуков побайтно совпали с полной sim0.16**:64seed ×3сборки ×12сундуков. Варьируются ранги шести принадлежащих пассивов;сравниваются список наград,угли,эволюции и Player. Ограниченный replay,не все RNG-состояния. В обоих исполнялся один и тот же исходник treasurereplay.rs,скопированный в извлечённый baseline. Исходный ZIP0.16 SHA256:43d10b592896e6a037033eeb284a6ee32e5e683d1da819e77ed34718ba47be3f.

## Запущенная игра

**43 текущих Linux-кадра**:25обычных map/survey/pause,2развивающегося боя,8showcase/settings и8новых treasure-fixtures. Хеши файлов проверены. Не Android и не художественная оценка автоматом.

QA-инъекции раскрыты в JSON:обычные карты seed42/position480,320/1000HP;combat elapsed41/Orbit1,затем реальные AI;showcase elapsed80/6уровней/3актора. Treasure:TimeStop10000/отключённые естественные спавны/1000HP;ready Orbit5/magnet118 и5предметов;blocked стартовая сборка;batch3сундука/2готовых рецепта;full32сундука/6оружийrank5/6принадлежащих пассивов/введённые вспомогательные пороги. Награды выдаёт настоящий collector. Это не естественное прохождение. Настройки reduced переключаются реальным указателем;проверены запись на диск и сохранность прежней статистики.

## Симуляция

288/288изолированных и1440/1440расширенных маршрутов;840сценариев сборок;96смертных scripted-runs:17Won/79Lost.8×300секунд CPUstress — PASS. Во время теста работали сборки:тайминги не чистое performanceA/B и не phoneFPS. ДиагностическиеCSV/логи имеют суффиксv17;старыеv16 — история.

## Android

APK:`artifacts/emberfield-0.17.0-arm64-debug.apk`,51114200байт.

SHA256:`bebf0b6c3f35132e3526b8c0601c2557f598fee056930c157d1a0900cdd9f565`.

AAB:`artifacts/emberfield-0.17.0-arm64-unsigned.aab`,15874779байт,unsigned.

ID`org.emberfield.prototype.remains`;API26+/target36/ARM64/Vulkan1.1/sensorLandscape. ПодписьAPK,CRC,16КБ ZIP/ELF alignment,тождество nativeAPK/AAB,актуальные embeddedassets/font/JSON/i18n,immersiveDEX/JNI,отсутствиеQA-hooks — PASS.

Сертификат`6afc39f2780cf7ef46cd89fd229d6c23b4a2df8a5044503ba54c409f0edc8c1b` — тот же0.6.1+ и0.16. Профильv4 сохранён. Обновлять без удаления старой игры для сохранения профиля;физическая установка-обновление не испытана.

## Воспроизведение и ограничения

`scripts/verify.sh`,`check_assets.py`,`check_previews.py`,`review_pickups_v17.py`,`treasurereplay`(baseline/current),diagnosticbins,`capture_maps.py`,`check_map_captures.py`,`capture_combat.py`,`capture_effects.py`,`capture_treasure.py`,`android.sh`,`check_android.py`,`release_audit_v17.py`,`package.py`,`verify_package.py`. Галерея требует сохранённыйsourceZIP0.16с указаннымSHA256;генератор ресурсов его не требует. НужныRust1.90,SDK/NDK,JDK21;дляruntime Vulkan/Xvfb/xdotool/ImageMagick. Ключи подписи/SDK/targets/caches не архивируются.

Нет физическогоAndroid/эмулятора,phoneFPS/PSS/нагрева,multitouch/Back/focus/surface lifecycle,испытания16КБkernel-device/покрытия80%устройств. Не заявлены универсальное ускорение,готовый баланс,магазинная готовность или отсутствие всех ошибок. Звук/восстановление забега не добавлены. ReducedFlashes — частичное подавление,не полноеFlash-off и не медицинская гарантия. Останки3–4наубийство/cap768/noTTL/расталкивание сохранены. Разбор:`PICKUPS_AND_TREASURE_0_17_RU.md`.
