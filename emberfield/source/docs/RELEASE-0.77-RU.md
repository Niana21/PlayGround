# Emberfield 0.77.0 — «Факт и следствие»

Code 78 / gen14. Следующий **комплексный этап**, а не утверждение об исчерпывающей проверке всех возможных ошибок. База — поставленная 0.76.0, 326 SHA-входов заморожены до правок. **30 содержательных изменений**: графика, состояние акторов, жидкости/колба, геометрия путей и согласование физики с visual events. Документы, тесты, номер версии и прежние 32 пункта не входят в 30.

## Главный результат

Рендер теперь читает материал и скорость **события**, а не пытается заново угадать прошлый контакт по уже изменившемуся миру. Контроль пути отличает видимый воздух за стеной от воздуха, куда могла попасть косметическая частица. Сохраняется разделение косметики и реальных материальных клеток.

Исправлены wet/oil статус, таймеры stagger/sleep, последний fuel tick, Mixed outlet при резерве воды, разные muzzle/flash origins, закрытые диагональные углы, клип колбы, glyphs при нулевой скорости. Добавлены независимые покрытия, оригинальные Rise/Fall позы и отдельная визуальная грамматика реальных Cast/Hit/Damage/Cache/Seal/Rest.

## Доказательства и честность эксперимента

- **1416 пройдено / 0 ошибок**,19 специальных ignored по умолчанию. Нужные light CPU/sequence и новый objects CPU выполнены отдельно. Workspace fmt/clippy и audit42 PASS.
- **330 SHA-входов** текущей сборки; frozen0.60 terrain oracle не изменялся, допуски не расширялись. Current slow terrain oracle также точен.
- 14 первичных контрактов прогнаны на production0.76: **13 FAIL/1 PASS**; после правок все PASS. Это 13 красных исходных контрактов, **не** заявление о 13 одинаково серьёзных багах или 30 найденных багах. Rise/Fall и совместные покрытия также являются требованиями визуального улучшения. Death-контроль прошёл на старом коде, не засчитан.
- Quiet/Land тест сначала зависел от других объектов. Он изолирован сравнением одинаковых кадров с событием и без; повтор на baseline подтвердил FAIL.
- Обнаружен ложный повтор baseline из общей same-version Cargo cache. Прогон 14 PASS **отброшен**, лог помечен invalid. Принудительная пересборка baseline дала корректные 13 FAIL/1 PASS. Для финального сравнения SHA baseline и общий cfg(test) benchmark module проверяются отдельно,0.76/0.77 бинарники имеют разные SHA. Подробности в CROSS-SYSTEM-SOURCE-AUDIT.
- 66 карт generation JSON совпадают с 0.76; gen14 не менялся. Основные 8/8 input-маршрутов Escaped. Все прежние успешные natural/seam cases сохранены по точной геометрии/seed, не только по доле успехов. Симуляционные исходники при этом **намеренно изменены**, их идентичность старой версии не заявляется.
- Prepared 30/38, natural 7/7 — прежний явно расширенный 3000-тиковый пилот; это не новая победа над 0.76. Контрольные старые 1500:16/38 и 4/7. Нет телепорта/лечения/перезапуска для улучшения результата.
- Reach/depth/combat/material/flask/wand audits PASS;4096 колод/1 978 368 oracle-состояний. APK signature/CRC/16 KZIP/ELF/compile+strip/source pins PASS; новый aerial bank встроен, diagnostic hooks отсутствуют.
- 41 кадр настоящего Linux-клиента:28 UI/title, 5 surface, 8 province; подготовленные камеры обозначены. Отдельно 3 общие подготовленные renderer fixtures старой и новой версии — **диагностика**, не screenshot естественного прохождения. Кнопки проверенных малых страниц внутри viewport,≥44 px, без проверенных пересечений.

## Сравнение CPU — не FPS

### Объектный слой

Три чередующиеся пары, 20 warm+180 measured на сцену. Слой emissive/objects/hero/flask, **без terrain/shading/UI/GPU**. Одинаковый общий набор входных данных. У legacy0.76 нет новых medium/velocity snapshots; это явно ограничивает fixture. Сцена 0 — sparse/aerial actor,1 —20 foes+32 shots+120 motes,2 — wall/water/events. Визуальные digests намеренно отличаются: это не same-pixel optimization.

|Сцена|0.76 p50,мс|0.77 p50,мс|0.77 p95,мс|
|---|---:|---:|---:|
|0|0.00912|0.00916|0.00943|
|1|0.23916|0.24330|0.27411|
|2|0.15739|0.18528|0.21501|

### Симуляция

Девять чередующихся пар Cave.step, 30 warm+120 measured тиков. Одинаковые начальные gen14 fixtures, но новые clock/feedback/cosmetic contracts допускают отличия последующего состояния. Это не рендеринг и не стоимость полного кадра.

|Сцена|0.76 p50,мс|0.77 p50,мс|0.77 p95,мс|
|---|---:|---:|---:|
|idle71|0.52181|0.52060|0.68842|
|combat71|0.53109|0.52400|0.70954|
|crowd71|0.61439|0.60533|0.85152|
|stress-dig72|0.64557|0.64227|0.83746|
|stress-homing72|1.00643|0.99809|1.23770|
|stress-bounce72|0.55562|0.54870|0.72417|

Сырые пары и SHA — `artifacts/v77/paired-objects-cpu.json` и `paired-sim-cpu.json`. На насыщенной effects-сцене объектный слой подорожал 0.15739→0.18528 мс (+0.02789 мс, около 17.7%). Это известная цена новых форм и path checks, не ускорение. Небольшие колебания sim CPU не доказывают ускорение. Универсальное ускорение не заявляется. Результаты 0.76 terrain-бенчмарка не выдаются за измерение нового 0.77 object pass.

## Все 30 изменений: причина → код → проверка

### 1. Раздельные позы подъёма и падения

**Причина:** Rise/Fall возвращали один grounded-кадр.

**Код:** `crates/game/src/cavern_style76.rs` — Новые собственные aerial77 банки выбираются по авторитетной Pose.

**Проверка:** `rising_and_falling_do_not_use_identical_grounded_bank` — PASS полного прогона.

### 2. Вода не скрывает масло на теле

**Причина:** При wet>0 oil визуально полностью игнорировалось.

**Код:** `crates/game/src/cavern_style76.rs` — Независимые перемежающиеся source-alpha кластеры двух покрытий.

**Проверка:** `wet_coating_does_not_hide_additional_oil` — PASS полного прогона.

### 3. Тихий режим убирает landing dust

**Причина:** Land отсутствовал в списке подавляемой декоративной обратной связи.

**Код:** `crates/game/src/cavern_view66.rs` — Live Land cue пропускается при quiet.

**Проверка:** `quiet_mode_suppresses_landing_dust` — PASS полного прогона.

### 4. Верный индикатор мокрого противника

**Причина:** Условие !current ошибочно отправляло live wet status в oil-purple.

**Код:** `crates/game/src/cavern_view66.rs` — Wet colour выбирается и в current ветке.

**Проверка:** `wet_enemy_status_bar_is_not_oil_purple` — PASS полного прогона.

### 5. Хвост не срезает закрытый угол

**Причина:** Короткий sampled sight ray не проверял обе клетки диагонального угла.

**Код:** `crates/game/src/cavern_style76.rs` — Trace использует строгий короткий supercover.

**Проверка:** `trail_cannot_cut_a_closed_diagonal_corner` — PASS полного прогона.

### 6. Предупреждение не срезает закрытый угол

**Причина:** Warning-tip использовал тот же недостаточный sampled ray.

**Код:** `crates/game/src/cavern_view66.rs` — Декоративный отрезок останавливается по conservative contact ray.

**Проверка:** `aim_warning_cannot_cut_a_closed_diagonal_corner` — PASS полного прогона.

### 7. Колба не перекрашивает камень

**Причина:** После object pass у hero/flask не оставалось terrain clip.

**Код:** `crates/game/src/cavern_style76.rs` — Scoped flask terrain clip с возвратом маски вызывающей стороны.

**Проверка:** `flask_drawing_does_not_paint_over_rock` — PASS полного прогона.

### 8. Руны неподвижного снаряда не заменяют головку

**Причина:** Нулевой direction сводил боковые glyphs в один центральный пиксель.

**Код:** `crates/game/src/cavern_style76.rs` — Стабильный ортонормальный basis при скорости 0.

**Проверка:** `stationary_modified_shot_keeps_glyphs_outside_head` — PASS полного прогона.

### 9. Cast flash у реального spawn

**Причина:** Feedback находился на 12 px, а projectile появлялся на 2 px.

**Код:** `crates/sim/src/cave.rs` — Cast position совпадает с реальным исходным spawn2 без переноса самого снаряда.

**Проверка:** `cast_flash_is_at_the_simulation_spawn_not_twelve_cells_ahead` — PASS полного прогона.

### 10. Последний расход топлива виден как тяга

**Причина:** После расхода остатка до 0 motion проверял уже пустой бак.

**Код:** `crates/sim/src/cave.rs` — Передаётся факт thrust_used, а не повторно вычисленное намерение.

**Проверка:** `last_fuel_tick_still_has_thrust_animation` — PASS полного прогона.

### 11. Hit flash затухает при оглушении

**Причина:** continue при stagger/burial обходил уменьшение flash timer.

**Код:** `crates/sim/src/cave.rs` — Таймер уменьшается один раз на active tick до ранних выходов.

**Проверка:** `stagger_does_not_freeze_hit_flash_forever` — PASS полного прогона.

### 12. Единая заморозка таймеров sleeping-врага

**Причина:** Recovery уменьшался вне awake area, остальные active timers нет.

**Код:** `crates/sim/src/cave.rs` — Recovery переведён под тот же awake guard.

**Проверка:** `sleeping_enemy_recovery_uses_same_frozen_clock_as_stagger` — PASS полного прогона.

### 13. Резерв воды не блокирует доступное масло

**Причина:** Mixed outlet выбирал зарезервированную воду и прекращал весь batch.

**Код:** `crates/sim/src/cave_flask.rs` — При резерве смешанный outlet сначала выбирает оставшееся масло; вода сохраняется.

**Проверка:** `water_reserve_does_not_block_available_oil_in_mixed_outlet` — PASS полного прогона.

### 14. Критические cues защищены от пыли

**Причина:** Полная FIFO могла вытеснить Damage/Blast/Seal ради Step.

**Код:** `crates/sim/src/cave_feedback.rs` — Bounded32 admission по приоритету, oldest-first внутри минимального приоритета.

**Проверка:** `low_priority_footsteps_cannot_evict_damage_or_blast` — PASS полного прогона.

### 15. Материал шага фиксируется в событии

**Причина:** Рендер пересчитывал материал после разрушения/перемещения опоры.

**Код:** `crates/sim/src/cave_journey73.rs` — Snapshot ближайшей фактической контактной клетки в Cue.medium.

**Проверка:** `step_snapshot_does_not_recolour_after_support_is_removed` — PASS полного прогона.

### 16. Всплеск сохраняет покинутую среду

**Причина:** После выхода из воды live resampling мог окрашивать splash в Rock/Oil.

**Код:** `crates/sim/src/cave_journey73.rs` — При выходе сохраняется old_medium, при входе текущая жидкость.

**Проверка:** `splash_keeps_the_departed_water_when_current_cell_becomes_air` — PASS полного прогона.

### 17. Пузырь не перескакивает в другой бассейн

**Причина:** Проверялся лишь конечный liquid pixel, не пройденный путь/тип жидкости.

**Код:** `crates/game/src/cavern_style76.rs` — Snapshot среды и непрерывный same-medium путь до обода.

**Проверка:** `tagged_bubble_cannot_teleport_into_a_disconnected_upper_pool` — PASS полного прогона.

### 18. Пыль шага несёт горизонтальный импульс

**Причина:** Событие не хранило скорость, dust всегда расходился неподвижно.

**Код:** `crates/game/src/cavern_style76.rs` — Направленный дрейф от записанной actor velocity.

**Проверка:** `step_dust_carries_actor_horizontal_momentum` — PASS полного прогона.

### 19. Приземление читает силу удара

**Причина:** После столкновения vertical velocity уже 0, все Land выглядели одинаково.

**Код:** `crates/sim/src/cave.rs` — Запись fall_speed до обнуления; ограниченный impact fan.

**Проверка:** `real_landing_event_records_impact_before_vertical_velocity_is_zeroed` — PASS полного прогона.

### 20. Высота всплеска зависит от пересечения

**Причина:** Медленное касание и быстрый вход имели одну декоративную дугу.

**Код:** `crates/game/src/cavern_style76.rs` — Ограниченная дуга от сохранённой vertical crossing speed.

**Проверка:** `splash_height_depends_on_recorded_crossing_velocity` — PASS полного прогона.

### 21. Contact particles не появляются за стенкой

**Причина:** Air destination не гарантировал доступности из event source.

**Код:** `crates/game/src/cavern_style76.rs` — Строгий source-to-pixel ray для пыли и брызг.

**Проверка:** `dust_does_not_resume_behind_a_thin_local_wall` — PASS полного прогона.

### 22. Косметические motes сталкиваются с сеткой

**Причина:** Motes перемещались напрямую и могли выйти из дальней стороны стены.

**Код:** `crates/sim/src/cave.rs` — Сегмент движения проверяется; столкновение завершает только cosmetic lifetime.

**Проверка:** `cosmetic_motes_do_not_cross_grid_walls` — PASS полного прогона.

### 23. Головка payload вращается вместе с хвостом

**Причина:** Боковые Fire/Drill pixels оставались привязаны к экранным осям.

**Код:** `crates/game/src/cavern_style76.rs` — Общий velocity tangent/normal basis для всей геометрии shot.

**Проверка:** `head_and_tail_share_the_velocity_basis` — PASS полного прогона.

### 24. Направленный cast-конус

**Причина:** Cast был общим четырёхточечным крестом без направления реального выстрела.

**Код:** `crates/game/src/cavern_effects77.rs` — Короткий source-clipped конус по записанной оси.

**Проверка:** `cast_cone_is_oriented_by_the_emitted_projectile_direction` — PASS полного прогона.

### 25. Направленные hit-осколки

**Причина:** Hit не отражал incident velocity и выглядел как прочие события.

**Код:** `crates/game/src/cavern_effects77.rs` — Два коротких веера относительно tangent/normal попадания.

**Проверка:** `hit_splinters_follow_actual_incident_direction` — PASS полного прогона.

### 26. Урон обозначен около тела

**Причина:** Damage cross визуально напоминал исходящий удар/взрыв.

**Код:** `crates/game/src/cavern_effects77.rs` — Внутрь сходящиеся боковые brackets, без полноэкранной вспышки.

**Проверка:** `damage_is_a_body_bracket_not_a_top_bottom_cross` — PASS полного прогона.

### 27. Открытый тайник: локальные блики

**Причина:** Cache использовал универсальный радиальный крест.

**Код:** `crates/game/src/cavern_effects77.rs` — Пять коротких восходящих glints от фактического Cache event.

**Проверка:** `cache_glints_rise_from_the_actual_opened_cache` — PASS полного прогона.

### 28. Печать: ограниченный эллипс

**Причина:** Seal повторял грамматику Hit/Blast.

**Код:** `crates/game/src/cavern_effects77.rs` — Восемь вращающихся пиксельных кластеров с конечным lifetime.

**Проверка:** `seal_uses_a_bounded_eight_cluster_ellipse` — PASS полного прогона.

### 29. Отдых: два спокойных потока

**Причина:** Rest изображался как очередная ударная вспышка.

**Код:** `crates/game/src/cavern_effects77.rs` — Два малых восходящих зелёных потока без gameplay частиц.

**Проверка:** `rest_has_two_green_updrafts_not_a_fake_blast` — PASS полного прогона.

### 30. Полное исчезновение важных cues

**Причина:** Уменьшение RGB оставляло затемняющий след вместо нулевого coverage.

**Код:** `crates/game/src/cavern_effects77.rs` — Lifetime-scaled opacity для Blast и остальных one-shot cues с возвратом caller opacity.

**Проверка:** `expired_blast_and_all_other_cues_leave_no_black_cross` — PASS полного прогона.


## Документация и оставшиеся границы

Прочитаны 5 страниц: SpriteComponent, ProjectileComponent(chunk0/2), ParticleEmitterComponent, SpriteAnimatorComponent, CharacterPlatformingComponent. Матрица «декларация→наш код→ограничение» и ссылки: `docs/CROSS-SYSTEM-SOURCE-AUDIT-77-RU.md`; реестр — `artifacts/v77/source-ledger.json`.

Точная Noita-parity не доказана: нет закрытого native engine/source, полного animation stack, сохранённой истории каждой projectile trajectory, whole-world physics или неограниченного overworld. Наши артефакты/банки/коэффициенты оригинальные, reference assets не импортированы. Документированный configurable флаг не означает, что каждый эффект Noita использует его.

Android8+/ARM64/Vulkan1.1, development/debug; не проверены установка/обновление на physicalAndroid/emulator, multitouch/lifecycle, FPS/PSS/нагрев. Нет дискового сохранения забега/настроек и нового аудиобэкенда. Локальная SHA/CRC не подтверждает получение пользователем — проблема старых загрузок не объявлена решённой.

## Файлы

`EMBERFIELD-0.77.0.apk` — 51,102,916 байт, отдельно от source ZIP.

SHA256: `a7fd4beece756c065f57e2e683933946ca540cb408d79681cdc218a700fcef21`.

`emberfield77-source.zip` — соответствующие исходники/assets/тесты/доказательства, **без копии APK внутри**. Нет ключа подписи, SDK/NDK, caches или промежуточных.so. SOURCE_SHA256 SUMS и APK_SHA256 SUMS внутри; окончательный delivery.json рядом с пакетом создаётся после ZIP-проверки. Автономный визуальный обзор — START_HERE.html.


Подробные исходные FAIL-логи с большими RGBA-дампами без потерь сжаты в `artifacts/v77/audit-verbose-logs.zip`. SHA и инструкция восстановления: `audit-log-index.json` рядом с архивом.
