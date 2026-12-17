# 0.77 — перекрёстный аудит: состояние, материал, событие, изображение

База — поставленная 0.76.0/code77/gen14. Перед изменениями проверены все 326 SHA-входов и сохранены `artifacts/v77/baseline76-source.zip` и `baseline76.json`. Предыдущие 32 изменения не засчитываются повторно.

## Прочитанные документы и конкретные выводы

|Документ|Подтверждённый факт декларации|Сопоставление с нашим кодом|Ограничение|
|---|---|---|---|
|[SpriteComponent, oldid58480](https://noita.wiki.gg/wiki/Documentation:_SpriteComponent?oldid=58480)|Alpha/visible, emissive/additive/fog-hole и именные анимации независимы|Совместное покрытие воды/масла не должно терять второе состояние; косметический эффект не раскрывает fog|Наш inside contour и tint не являются исходным shader Noita|
|[ProjectileComponent](https://noita.wiki.gg/wiki/Documentation:_ProjectileComponent), прочитан chunk0/2|Lifetime задаётся в frames; muzzle-flash ориентируется по пути; rotation/scale/animation могут зависеть от velocity|Исправлены расходящиеся spawn/flash, orientation головки/хвоста/glyph и нулевой basis|У нас float-seconds/30 Hz; значения frame-count Noita напрямую не переносятся. Хвост — velocity approximation, не сохранённая история всех bounce|
|[ParticleEmitterComponent, oldid81326](https://noita.wiki.gg/wiki/Documentation:_ParticleEmitterComponent?oldid=81326)|Real/cosmetic particles раздельны; доступны collide_with_grid, lifetime fade, is_trail, image_animation_raytrace_from_center|Отделены событие/снимок среды от последующего рендера; косметические частицы проверяют путь/стену и не добавляют массу/тепло/урон|Это конфигурируемые возможности декларации, не доказательство поведения каждого эффекта Noita. У нас нет полного emitter engine|
|[SpriteAnimatorComponent, oldid26674](https://noita.wiki.gg/wiki/Documentation:_SpriteAnimatorComponent?oldid=26674)|Есть target sprite, animation states и finished-message machinery|Render читает единственную авторитетную Pose; Rise/Fall получают собственные оригинальные банки|Мы не реализуем внутренний animation stack закрытого движка|
|[CharacterPlatformingComponent, oldid58789](https://noita.wiki.gg/wiki/Documentation:_CharacterPlatformingComponent?oldid=58789)|Раздельные swim/fly параметры, run thresholds и turning/animation state; turning использует flip X scale|Факт применённой тяги сохраняется до расхода остатка топлива, а не вычисляется заново по опустевшему баку|Наши locomotion coefficients и момент разворота собственные, turning buffer Noita не скопирован|

Страницы прочитаны в этой сессии. Остальные chunks ProjectileComponent здесь не выдаются за прочитанные. Публичные декларации и прежние закреплённые XML — не native source и не доказательство последней версии игры. Новые заимствованные reference assets не вводились.

## Найденные цепочки конфликтов

1. `surface state → current branch → status colour`: wet bar всегда попадал в oil-purple из-за `!current`.
2. `active tick → early continue → flash/recovery`: stagger/burial замораживали flash, sleeping enemy продолжал recovery при замороженных остальных active clocks.
3. `movement → fuel subtraction → journey_tick → Pose`: последний реальный thrust tick изображался как отсутствие тяги.
4. `Mixed outlet → reserved water → break`: вода сохранялась, но доступное масло тоже не выпускалось.
5. `shot/source → sampled sight → diagonal tie`: короткие декоративные rays проходили закрытый угол, хотя actual contact sweep его запрещал.
6. `impact → zero velocity → effect`: терялась скорость Land. Теперь fall speed записывается до обнуления.
7. `contact → material tick → later render`: повторное определение материала меняло цвет старой пыли/всплеска. Event snapshot сохраняет факт, но не замораживает физику.
8. `cue queue cap → ordinary Step → critical cue lost`: теперь bounded admission учитывает приоритет. Хранилище 32, без роста/allocation в обычном tick; одинаковый приоритет сохраняет новые события, вытесняя самое старое.
9. `destination Air → draw`: воздух за стеной не означает, что cosmetic branch могла долететь туда от источника. Проверяются source-to-pixel paths.

## Проверки проверок

- Первая группа:14 контрактов на замороженной 0.76. **13 FAIL/1 PASS** после корректной изоляции. Прошедший контроль смерти не объявлен багом: все четыре death RGBA frame в существующем банке уже идентичны.
- В исходном тесте Quiet/Land результат смешивался с другими объектами сцены. Исправлен тест: сравниваются одинаковые кадры с Land и без Land, затем тест повторён на старом коде. Этот тестовый ремонт не входит в 30 изменений.
- Первый повтор baseline с общей Cargo target cache ошибочно переиспользовал same-version candidate binary и дал 14 PASS. Этот прогон **отброшен**, сохранён как `before-shared-target-invalid.log`. Baseline принудительно пересобран; корректный лог `before-isolated.log` содержит compilation из baseline и 13 FAIL/1 PASS. База архива не изменялась.
- Для финальных CPU-пар версии различаются 0.76/0.77; производственные baseline SHA проверяются перед запуском. Допускается только один явно добавленный cfg(test) benchmark module, общий текст которого SHA-идентичен в обеих копиях. Измеряемые бинарники копируются отдельно и имеют разные SHA.
- Визуальный контроль/эталоны не ослабляются ради новой графики. Frozen0.60 terrain oracle и текущий slow terrain oracle должны оставаться прежними. Часы/колба/visual events проверяются отдельно от terrain.

## Что сознательно НЕ заявляется

Не доказана точная Noita-parity, не скопированы её textures/engine. Не добавляются реальные частички жидкости из feedback, здоровье из визуального отдыха, повреждения из hit-spрайтов или тепло из glow. Motes — косметика: их столкновение только завершает lifetime. Полноценный historical projectile trail, Noita event stack, whole-world simulation, disk save, physicalAndroid FPS/touch/lifecycle/thermal остаются за пределами доказанного результата. Локальная целостность APK не подтверждает скачивание пользователем.


Подробные ранние логи: `artifacts/v77/audit-verbose-logs.zip`; SHA/восстановление: `artifacts/v77/audit-log-index.json`. Сжатие обратимо, исходные FAIL-доказательства не удалены.
