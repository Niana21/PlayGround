# Emberfield0.76.0 — «Силуэт и отклик»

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

|Сцена|0.75 p50, мс|0.76 p50, мс|0.76 p95, мс|
|---|---:|---:|---:|
|0|6.7085|5.9931|8.3790|
|1|10.1947|9.2928|14.0688|
|2|6.0933|5.6426|8.2619|
|3|4.5418|4.1411|6.2001|
|4|5.9105|5.6313|8.2526|

Сцены0–3 фиксированы,4 — движущаяся камера. Ленивое вычисление нужной Rock/Soil ink family сокращает избыточную работу промахов; фактический эффект оценивается по этим числам, не по одному названию оптимизации. Измерения общей стоимости нового actor/particle слоя отдельно не проводились. Результат не доказывает устранение каждой исторической CPU-регрессии или универсальное ускорение игры.

## Все32 изменения: причина → код → проверка

### 1. Нулевая линия: один blend

**Причина:** Совпавшие концы линии смешивали пиксель дважды.

**Код:** `crates/game/src/cavern.rs` — Paint::line: один write для совпавших концов.

**Проверка:** `zero_length_line_blends_once_not_twice` — PASS в полном прогоне.

### 2. Дробная alpha исходного спрайта

**Причина:** Любая ненулевая source alpha считалась непрозрачной.

**Код:** `crates/game/src/cavern.rs` — write_coverage объединяет source alpha, visibility и opacity.

**Проверка:** `sprite_uses_source_alpha_not_just_nonzero` — PASS в полном прогоне.

### 3. Маска механизмов не теряется

**Причина:** fixtures затирал terrain_clip вызывающей стороны.

**Код:** `crates/game/src/cavern_graphics74.rs` — Сохранение и восстановление исходной маски.

**Проверка:** `fixtures_restore_caller_terrain_mask` — PASS в полном прогоне.

### 4. Маска собственного следа не теряется

**Причина:** trail сбрасывал исходный terrain_clip.

**Код:** `crates/game/src/cavern_graphics74.rs` — Возврат прежней маски после маркеров следа.

**Проверка:** `own_trace_restores_caller_terrain_mask` — PASS в полном прогоне.

### 5. Маска объектного прохода не теряется

**Причина:** Объектный проход возвращал None вместо caller mask.

**Код:** `crates/game/src/cavern_view66.rs` — draw_style возвращает clip и visibility floor вызывающей стороны.

**Проверка:** `object_layer_restores_caller_terrain_mask` — PASS в полном прогоне.

### 6. Преломление не раскрывает невидимое

**Причина:** Water refraction писал напрямую без visibility destination/source.

**Код:** `crates/game/src/cavern_graphics74.rs` — Проверка обеих alpha и ослабление по destination alpha/opacity.

**Проверка:** `water_refraction_does_not_ignore_zero_visibility` — PASS в полном прогоне.

### 7. Обод пузыря остаётся в жидкости

**Причина:** Проверялся центр, но не каждый пиксель обода.

**Код:** `crates/game/src/cavern_graphics73.rs` — Проверка liquid для каждого пикселя обода.

**Проверка:** `bubble_rim_does_not_escape_its_liquid` — PASS в полном прогоне.

### 8. Видимый снаряд получает emissive slot

**Причина:** Первые четыре невидимых снаряда съедали весь бюджет.

**Код:** `crates/game/src/cavern_art52.rs` — Бюджет расходуется только на конечные видимые on-screen источники.

**Проверка:** `visible_emissive_not_starved_by_offscreen_shots` — PASS в полном прогоне.

### 9. Световой ореол не проходит сквозь преграду

**Причина:** Air за тонкой стенкой мог получить прямое свечение.

**Код:** `crates/game/src/cavern_art52.rs` — sight::clear для пары источник–пиксель.

**Проверка:** `emissive_respects_solid_shadow_and_caller_opacity` — PASS в полном прогоне.

### 10. Сдержанный радиальный emissive

**Причина:** Грубые ступени интенсивности и прямой write без opacity.

**Код:** `crates/game/src/cavern_art52.rs` — Целочисленный radial falloff с source/destination visibility и caller opacity.

**Проверка:** `emissive_respects_solid_shadow_and_caller_opacity` — PASS в полном прогоне.

### 11. Внутренний выборочный контур персонажей

**Причина:** Плоские кластеры тела сливались с грунтом.

**Код:** `crates/game/src/cavern_style76.rs` — sprite: затемнение нижней/теневой и подсветка верхней кромки внутри alpha.

**Проверка:** `selective_contour_changes_values_not_body_coverage` — PASS в полном прогоне.

### 12. Одинаковая реакция на урон во всех позах

**Причина:** Раздельные idle/action банки давали несовместимый hurt signal.

**Код:** `crates/game/src/cavern_style76.rs` — Единый tint применяется после выбора позы без изменения silhouette.

**Проверка:** `all_hero_pose_banks_receive_the_same_invulnerability_signal` — PASS в полном прогоне.

### 13. Влага и масло на теле героя

**Причина:** Фиксированные точки не совпадали с повёрнутым телом и action-позами.

**Код:** `crates/game/src/cavern_style76.rs` — coat использует source pixels выбранного кадра и facing.

**Проверка:** `hero_finish_stays_inside_authored_silhouette` — PASS в полном прогоне.

### 14. Покрытия на телах врагов

**Причина:** У enemy coatings не было согласованного силуэтного отображения.

**Код:** `crates/game/src/cavern_style76.rs` — Влажные/масляные отметки ограничены alpha enemy frame и terrain clip.

**Проверка:** `enemy_coating_and_contour_keep_solid_pixels_untouched` — PASS в полном прогоне.

### 15. Плавное ослабление покрытий

**Причина:** Слабая остаточная wetness выглядела как полная влажность.

**Код:** `crates/game/src/cavern_style76.rs` — Coverage покрытия масштабируется реальной оставшейся силой.

**Проверка:** `coating_strength_follows_authoritative_remaining_amount` — PASS в полном прогоне.

### 16. Индивидуальные часы тела и придатков врага

**Причина:** Общий tick синхронизировал соседних противников.

**Код:** `crates/game/src/cavern_style76.rs` — enemy_clock учитывает origin/kind/state и передаётся телу/anatomy.

**Проверка:** `individual_idle_clocks_reach_distinct_rendered_frames` — PASS в полном прогоне.

### 17. Разворот тела по атаке

**Причина:** Тело всегда смотрело в одну сторону независимо от locked aim.

**Код:** `crates/game/src/cavern_style76.rs` — Flip по locked aim при warning/recovery, иначе по remembered target.

**Проверка:** `aiming_left_flips_enemy_body_coverage` — PASS в полном прогоне.

### 18. Объёмные кластеры предметов

**Причина:** Тринадцать prop-банков не имели согласованной светотеневой кромки.

**Код:** `crates/game/src/cavern_style76.rs` — Оригинальные prop banks проходят inside finish без расширения силуэта.

**Проверка:** `prop_finish_preserves_all_thirteen_authored_silhouettes` — PASS в полном прогоне.

### 19. Жезл не пересекает стену от руки

**Причина:** Проверка nozzle не гарантировала видимость всего отрезка от hand.

**Код:** `crates/game/src/cavern_style76.rs` — wand_tip проверяет видимость полного hand–tip segment.

**Проверка:** `hand_to_wand_segment_cannot_cross_a_wall` — PASS в полном прогоне.

### 20. Даже одна клетка содержимого видна

**Причина:** Округление вниз рисовало почти пустую колбу пустой.

**Код:** `crates/game/src/cavern_style76.rs` — Ceil occupancy в диапазоне 1..6 для любого amount>0.

**Проверка:** `one_real_liquid_cell_is_not_drawn_as_an_empty_bottle` — PASS в полном прогоне.

### 21. Правильное соотношение воды и масла

**Причина:** Water rows относительно полной ёмкости искажали неполные смеси.

**Код:** `crates/game/src/cavern_style76.rs` — Строки воды выводятся из fraction water/actual amount.

**Проверка:** `mixed_bottle_is_quantized_from_real_fraction_not_capacity` — PASS в полном прогоне.

### 22. Длина хвоста зависит от скорости

**Причина:** Почти неподвижный shot имел ложный фиксированный хвост.

**Код:** `crates/game/src/cavern_style76.rs` — tail_length=clamp(speed/35,0,7).

**Проверка:** `stationary_projectile_has_no_false_four_pixel_tail` — PASS в полном прогоне.

### 23. Хвост обрывается у первой стены

**Причина:** Линия могла возобновляться на воздухе за препятствием.

**Код:** `crates/game/src/cavern_style76.rs` — Пошаговый backwards trace останавливается на первом перекрытии.

**Проверка:** `projectile_trail_stops_at_first_obstruction` — PASS в полном прогоне.

### 24. Различимые головки payload

**Причина:** Огонь, spark и drill имели одинаковую геометрию значка.

**Код:** `crates/game/src/cavern_style76.rs` — Компактные отдельные fire/drill кластеры.

**Проверка:** `spark_fire_and_drill_do_not_share_the_same_head_icon` — PASS в полном прогоне.

### 25. Руны полёта ориентированы по движению

**Причина:** Экранные боковые метки теряли смысл при вертикальном выстреле.

**Код:** `crates/game/src/cavern_style76.rs` — Homing/bounce/pierce glyphs строятся в tangent/normal basis velocity.

**Проверка:** `flight_modifiers_rotate_with_velocity_not_screen_axes` — PASS в полном прогоне.

### 26. Исчезновение частиц по реальному lifetime

**Причина:** Motes обрывались с полной интенсивности.

**Код:** `crates/game/src/cavern_style76.rs` — Coverage плавно уменьшается в последние0.18s с возвратом caller opacity.

**Проверка:** `particle_expiry_fades_and_restores_caller_opacity` — PASS в полном прогоне.

### 27. Пыль шага соответствует опоре

**Причина:** Одинаковая пыль скрывала различие Soil/Sand/Wood/Rock.

**Код:** `crates/game/src/cavern_style76.rs` — Реальный Step event выбирает локальный support material.

**Проверка:** `footstep_dust_uses_the_actual_support_material` — PASS в полном прогоне.

### 28. Приземление: контактный веер

**Причина:** Сплошная линия выглядела как платформа/геометрия.

**Код:** `crates/game/src/cavern_style76.rs` — Восемь разлетающихся частиц только в Air по реальному Land event.

**Проверка:** `landing_is_a_contact_fan_not_a_solid_horizontal_bar` — PASS в полном прогоне.

### 29. Масляные и водяные всплески различаются

**Причина:** Splash не отражал фактическую среду.

**Код:** `crates/game/src/cavern_style76.rs` — Material-aware palette и симметричные траектории с lifetime fade.

**Проверка:** `oil_splash_is_not_painted_like_water` — PASS в полном прогоне.

### 30. Ленивая отдельная фактура Rock/Soil

**Причина:** Cache промаха вычислял обе дорогие фактуры для одной требуемой породы.

**Код:** `crates/game/src/cavern.rs` — Запрашивается только нужная ink family; обе инвалидируются при смене ring key.

**Проверка:** `lazy_ink_can_switch_material_without_stale_or_speculative_family` — PASS в полном прогоне.

### 31. Нет открытой полосы восточной опоры

**Причина:** Физическая Bedrock опора получала яркую exposed skin.

**Код:** `crates/game/src/cavern_surface54.rs` — Подавление только декоративной skin на известной восточной опоре; физика неизменна.

**Проверка:** `buried_east_buttress_does_not_draw_a_bright_exposed_stripe` — PASS в полном прогоне.

### 32. Титульная дымка не перечёркивает гору

**Причина:** Движущиеся горизонтальные полосы рисовались поверх массива/ближних деревьев.

**Код:** `crates/game/src/cavern_graphics74.rs` — Слабая дымка только над общей ridge geometry и вне тёмных foreground pixels.

**Проверка:** `title_motion_is_bounded_deterministic_and_separate` — PASS в полном прогоне.


## Источники и границы

`docs/STYLE-SOURCE-AUDIT-76-RU.md` — SpriteComponent, ConfigExplosion и8закреплённых публичных XML, их URL/SHA/тайминги. Публичные декларации не раскрывают native engine. Наши assets/контур/коэффициенты/палитры собственные; **точное совпадение с Noita не доказано**. HEAD зеркала не подтверждает последний игровой релиз. Reference assets не входят в APK/исходники.

Android8+/ARM64/Vulkan1.1, development/debug. Нет physicalAndroid/emulator install/update, touch/lifecycle, thermal/PSS/FPS-доказательства. Нет дискового сохранения забега/настроек, нового аудиобэкенда, полной whole-world физики или неограниченного overworld. Сохраняется конечный физический восточный buttress; изменена только его декоративная exposed stripe. Для8непройденных подготовленных seam-попыток универсальное решение не заявлено.

Проблема скачивания старых сборок не объявлена решённой. Проверка целостности локального файла не доказывает его получение пользователем.

## Доставка

APK отдельно: `EMBERFIELD-0.76.0.apk` (51,104,052байт).

SHA256: `1be2b6a6271f1352ee8c1797e30e93b51166c1541ddd38028030a15ad21e53e4`.

`emberfield76-source.zip` — соответствующие исходники, assets, тесты и доказательства; **без копии APK внутри**, чтобы не заставлять скачивать один бинарник дважды. Внутри SOURCE_SHA256SUMS и APK_SHA256SUMS. Ключ подписи/SDK/NDK/промежуточные.so не включены. Окончательные SHA/CRC/source manifest и snapshotbudget — в `artifacts/v76/delivery.json` рядом с пакетом.
