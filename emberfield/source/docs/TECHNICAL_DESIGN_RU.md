> **Актуально 0.22:** [решения, таймеры, DPS и ограничения](DEVELOPMENT_0_22_RU.md), [приёмка](VERIFICATION_0_22_RU.md). Ниже — история предыдущих этапов, не текущие числа.

> **Дополнение 0.21:** эфемерный CombatStats — фиксированные восемь SourceStats, effective HP после модификаторов без overkill. Все восемь damage paths передают тип источника; накопление не вызывает RNG и не хранит события. Таблица доступна из Build/Results, guard и возврат проверены. DPS по всему simulation elapsed; профиль v4 не меняется. [Решения](DEVELOPMENT_0_21_RU.md). Ниже — исторический основной дизайн.

> Актуальная0.15: [визуал,состоянияспособностей,исправления/ограничения](PIXEL_READABILITY_0_15_RU.md),[приёмка](VERIFICATION_RU.md).24существующихcreatureclips/12heroattackкадров,96поз,8материалов,+2.1875МиБRGBA. Тексты ниже — история прежних этапов.

> Актуальная0.14: [геометрия, элитные spawn и читаемость](GEOMETRY_AND_READABILITY_0_14_RU.md), [приёмка](VERIFICATION_RU.md). Расширенная матрица1440/1440;368тестов;25кадров. Тексты ниже сохраняют историю, в том числе прежние ограничения и результаты.

> Актуально0.13: [тело, маршруты, полёт и аудит тестов](PURSUIT_AND_FLIGHT_0_13_RU.md), [приёмка](VERIFICATION_RU.md). Два поля97×73, скользящие маски, расширенные1440 сценариев и движущаяся толпа. Один маршрут Crypt остаётся нерешённым. Дальше — история предыдущих этапов.

> Текущее обновление0.12: [навигация/XP/измерения](NAVIGATION_AND_XP_0_12_RU.md), [проверки](VERIFICATION_RU.md). Поле49×37, магнит с полётом,48000проверок эквивалентностиколлизии. Остаются31/288неуспешных одиночных маршрутов; Android-device testing и баланс не завершены. Материал ниже сохраняет историю прежних этапов.

# Архитектура · EMBERFIELD0.11

## Изменения0.8

`builds.rs`: finite passive ranks[14],6slots,4persistent evolution flags, treasure reward Vec cap5, skip2charges/run, no-op-free eligible upgrade API. Chests use independent seed/counter hash rather than combatRNG;1/3/5prizes. End-run bonus embers paid by existing idempotent settlement, profile schema remains4.

`Screen::Build`: paused journal, actual stats/recipes/last rewards; Back→Paused. Fixed sizes verified against compact runtime. New upgrade icons/gem tiers use existing atlas page572cells2048×1728, no new texture allocation. Guide examines25districts×2candidates plus≤32loot rather than scanning terrain.

## Сохранено из0.7

`display.rs`: bounded render target1536×720 max,640×360base; реальный aspect определяет half-view. DisplayLayout управляет обеими проекциями, Sprite canvas и видимыми тайлами. UI/ввод в координатах всего окна; physical safe insets / window scale / UiScale. Android Java NativeActivity — window flags/API26+; nativeSetInsets использует bounded атомики, не разыменовывает JNI pointers.

`supplies.rs`: ближайшие периодические центры на проходимых дорогах, swept dash34, награда с site-hash,64 вскрытых места,32 слота добычи. Не смешивается с RNG боя. `remains.rs`: settled-флаг убирает только повторные static wall probes; актёры всё ещё проверяются и будят часть. `rendering.rs`: переиспользуемые stale buffers и условные component writes.

Атлас572cells2048×1728 (13,5МиБRGBA),283RU/ENключей. Задокументированные ниже механики0.5/0.6 сохранены; текущая проверка — VERIFICATION_RU.md.

## Слои

- `emberfield-sim`: детерминированная модель Rust без Bevy/GPU. Фиксированный шаг 30 Гц, RNG с seed, правила боя, процедурная геометрия, профиль и словари.
- `emberfield`: Bevy 0.17.3, интерполяция, атласные спрайты, интерфейс, ввод, файловое сохранение. Одна cdylib для Android NativeActivity; отдельный desktop executable.
- `assets/data/balance.ron`: валидируемый баланс, 39 упорядоченных определений врагов. Имена, количество и диапазоны проверяются загрузчиком.
- `scripts/generate_art.py`: оригинальная пиксельная графика. Коммерческие ресурсы из референсов не извлекаются.

## Симуляция и границы

Фаза Running → Choosing / Lost / Won. Вне Running tick не изменяет время и кулдауны. На выборе уровня игра приостанавливается. Настройки и пауза принадлежат frontend; перед возобновлением аккумулятор времени очищается. До пяти фиксированных шагов за кадр, избыток учитывается как discarded_time, а не вызывает неограниченный catch-up.

Лимиты: до 900 врагов по bundled balance, 128 вражеских снарядов, 600 гемов, 96 чисел, 12 областей огня, 32 цепных дуги, 32 предмета добычи. Кэш геометрии ограничен 512 чанками. Графический профиль не меняет эти правила.

Пространственная сетка ускоряет соседние запросы; swept circle/segment столкновения защищают быстрые снаряды от туннелирования. Геометрия биома детерминированно разрешает препятствия и перемещения. Все восемь биомов имеют отдельный seed-dependent ландшафт и таблицы врагов.

## Бой и дополнения 0.5

`progression.rs` содержит постоянные таланты и новые самостоятельные действия:
- dash: только Running, cooldown 5 с, движение 650 единиц/с в течение 0,18 с, invulnerability минимум 0,25 с; heading зафиксирован на время движения;
- frost: до 5 рангов, период 3,2/√haste, радиус 130+8×rank, урон (12+7×rank)×damage; chill 2,5 с и множитель скорости 0,55;
- critical: проверка в единой функции hit для атак героя; ×1,7 до брони sentinel; метрика critical_hits, флаг числа урона;
- `is_boss`: виды 3,16,17, общий учёт капа/добычи/полос здоровья/HUD.

Тень заранее сохраняет target вне препятствий и показывает его при windup; после телепорта prev=pos устраняет интерполяцию через всю карту. Звонарь/сирена: windup 1 с и 8/12 снарядов. Регент: направленный windup, рывок и веер. Все дополнительные спрайты привязаны к стабильным ID; нет неограниченной системы частиц.

Новые эволюции: Eternal Winter (frostV + regen≥0,5 + chest) и Inferno (flameV + crit≥15% + chest). Hourglass обновляет4с остановки вражеского движения/атак/снарядов, контакт безопасен; пауза не расходует таймер. Bomb наносит180 базового урона в радиусе520, очищает только близкие hostile shots. Применение hit общее, погибшие от бомбы удаляются с выдачей обычной добычи до следующих атак врагов. Наземная еда не может воскресить погибшего героя.

## Профиль v4 и кузница

Профиль v1–v4 → текущая схема v4. Валюта u64 с saturating arithmetic, 6 талантов u8 с допустимыми рангами 0–5; невалидные ранги/будущие версии отклоняются. Старым профилям не выдаётся произвольная валюта.

Применение героя и талантов допускается до начала ticks; защита от повторного применения. Таланты не изменяют текущий забег из меню. Стоимость 20+15×текущий ранг; максимальный ранг не продаётся.

`claim_result` принимает только Lost/Won и выставляет result_claimed: повторное settlement не начисляет награду/статистику ещё раз. Награда зависит от времени, убийств, сундуков и победы. Выход в меню не считается результатом.

Покупка: clone → проверить цену → записать кандидата → заменить профиль в памяти. Запись через временный файл, sync_all, rename, directory sync на Unix. При обнаруженной ошибке сохранения frontend показывает предупреждение и перестаёт перезаписывать файл; автоматического восстановления/редактора повреждённого профиля нет. Это локальный single-process прототип, не защищённая от редактирования online-экономика и не межпроцессная транзакционная БД.

Профиль сохраняет настройки и постоянный прогресс, но **не текущий забег**. Возврат после lifecycle-паузы и восстановление после полного уничтожения процесса — разные функции: вторая не реализована.

## Ввод и интерфейс

UI Scale зависит от размеров окна; камера вписывает 1280×720 с letterbox. Динамический джойстик фиксирует touch ID. Обычный UI Bevy следует первому указателю; для боевых кнопок дополнительно используется hit-test каждого нового касания по ComputedNode/UiGlobalTransform с учётом viewport origin и scale factor. Это кодовая поддержка второго пальца, не замена реальным испытаниям Android.

Новые меню: кузница 3×2, карты 4×2, бестиарий по 9 карточек. Locale — 195 ключа в каждом из RU/EN с совпадающими placeholders; Emberfield Pixel (172 глифа, лицензированный производный DejaVu Sans) покрывает используемые глифы. Язык и настройки меняются без рестарта; настройки из паузы возвращаются в паузу.

## Рендер

270 ячеек атласа 2048×1024 RGBA8 (8 МиБ декодированной текстуры, не оценка PSS); 3 набора hero idle/walk/attack, 18 шестикадровых врагов, эффекты, 32 obstacle и 32 ground decoration. Дополнительно 8 terrain и 8 preview PNG. PNG встроены в бинарник.

Повторное использование sprite entities / draw buffers; отсечение невидимых врагов до сборки Draw. Ступенчатые полупрозрачные восьмиугольные световые спрайты, без физического освещения. Мир — отдельный render target640×360 с nearest-композицией; UI — на выходной камере без сглаживания. Позиции/камера на сетке2 единицы; float-симуляция не округляется. Все8 грунтов —16px-тайлы с ограниченными палитрами. Подробности: PIXELBOUND_RU.md. Дополнительные эффекты: dash echoes, frost ring/chill icon, blink target, критические числа; верхние границы привязаны к уже ограниченным массивам симуляции. Настройка particles отключает атмосферные точки/дождевые штрихи, но не обязательные предупреждения.

## Android

ID org.emberfield.prototype.pixel; versionCode 5; versionName 0.5.0; label Emberfield Pixel 0.5; sensorLandscape; API26+/target36; ARM64; NDK28.2. Сборка Vulkan1.1. Debug APK подписан тестовым ключом, AAB unsigned. Проверяются подпись, CRC, 16-КБ zipalign, ELF LOAD alignment, идентичность native в APK/AAB и отсутствие desktop smoke hooks.

GLES экспериментален, не протестирован как fallback. 32-битная архитектура не собирается. Совместимость на 80% устройств, PSS, реальные FPS/термальные ограничения и Android 16-КБ runtime не измерены.

**Отдельная установка0.5:** прежний debug-ключ недоступен в восстановленной среде, поэтому используется новый ID/ключ. Автоматического импорта private-прогресса Android0.2–0.4 нет. Старое приложение не удалять.

## Изменения 0.9

`director.rs`: State(clock,event_index,burst), пять Pressure профилей, явный bounded refill, timed Incursion. Без per-tick выделений/очереди событий. O(n) cleanup 2Гц, обычный подсчёт только при наступлении spawn-clock, reserve2 для регулярного пополнения. Призывы ограничены мягким пределом; death-splits и события живут до hard cap.

Дальний cull до rebuild_grid, только hp>0 ordinary. Priority actors перемещаются in-place с сохранением id/hp/maxhp/elite и сбросом attack/windup/dash/target. Рендер обновляет existing actor по прежнему ключу; prev=pos исключает интерполяционный пролёт. Босса помечаем созданным только по реальному изменению len. Геометрический edge_position возвращает Option, пропуск лучше видимого pop-in.

Рендер натиска: до30 Draw из art.solid, отдельная key group32, pixel-sized4×4, не зависит от lighting. HUD pressure отдельный Live, не ветка notification приоритета сундука/босса. 8новых bilingual ключей, без glyph/texture роста. Config profile schema4 не меняется.

Детальные числа/условия/ограничения и сценарная диагностика: COMBAT_DIRECTOR_RU.md.

## Изменения 0.10

`vows.rs`: 8typedVow, дваOption-слота, симметричная compatibility, атомарныйtoggle/commit. Selection толькоticks0/Running/once, никаких записей в профиль. Условные множители считаются на попадании; движение по actualposition, pause-freeze; damage prices передarmor. Vanguard pendingflag выполняется после актуальной grid rebuild. Blood привязан толькоcollect_deaths/реальномуkills иhp>0.

6явныхevolutionflags; новые Crossfire/Tempest втомже chest eligibility pipeline. Два противоположных bolt fans cap256; молния bounded visited[10],arcs32,новыйchill. Длительности и радиус льда общие для sim/render, без расходящихся дублированных формул.

`Screen::Vows` pre-run selector, `Screen::VowInfo` readonly/paused. Sessionselected[2] существует до закрытия приложения, не profilemigration. Book3recipes/page,Liveцены, Info→Build→Paused, selection не теряется. Вread-only нетButton/Action на карточках.

580atlasregions/576packingslots: последние4слота64×96 содержат по2непересекающиеся48×48печати. RGBApage остаётся2048×1728/13,5MiB. AssetQAдобавила all-pairs rectangle-overlapcheck.320RU/ENключей; новыеglyphsнепотребовались. Восемь обетов не являются восемью новыми текстурными страницами.

Полная спецификация/тесты/ограничения — VOWS_AND_EVOLUTIONS_RU.md. Не выдавать840инъецированныхсценариевзаестественныепрохожденияилиAndroidFPS.

##0.11: единый район, связанный рендер и survey

`stage-layouts.json` — канонические8×12×12авторских клеток, RustOnceLock/serde +Pythonодин источник. Reflectionsсохраняют0/6координаты дорог/награды. SurfaceAPIтолько декоративный. ConnectionsL/R/world-bottom/world-top — общий контракт окружения;7200visualfixturesплюс2808regionfixtures.

`art_environment.py`:1024×1280,5MiBRGBA,296regions. `Draw.environment` выбирает отдельныйHandleпри создании/переиспользованииспрайта; combatpageнерастёт. Все32propα-силуэтаразличны;главныеповерхности и48unitwallclearanceфильтруютchunkprops. Старыеgroundstampsнеотрисовываются.

`cartography.rs`:561cells,статическийснимокприперестроенииUI, boundedDijkstra;cost10dry/30water/40hazard,wallblocked. Routetargetберётсяизсуществующегоguide_target;неглобальныйnavmesh,неAIврагов. Маркерычитаютloot/usedsites/caps. `Screen::Survey` неactive,Back→Paused,выборуровнясохраняется;MитачизPause.

Подробныйконтракт/ограничения — MAPS_AND_ART_0_11_RU.md. Никакая структура данных нашегоRustкода не выдаётся за внутреннийисходникVampireSurvivors.
