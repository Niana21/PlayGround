# Сравнительный аудит Emberfield и открытых исследований Noita

Дата проверки: 2026-12-18  
Проверенная база: ветка `vibe/emberfield-noita-materials-615ed2`, commit `56891366c76c053e5b999bdc55e28fc431a87db3`.  
Статус: статический аудит GitHub-исходников и открытой документации. Это не заявление о прохождении сборки или физическом тестировании Android.

## 1. Что фактически находится в проекте

Проект — самостоятельная 2D action-RPG с Noita-подобными системами, а не порт Noita и не реализация её закрытого движка.

- Workspace Rust 2024, версии workspace `0.77.0`; клиент построен на Bevy 0.17.3.
- Симуляция и клиент разделены на `crates/sim` и `crates/game`.
- Пещера: сетка 1184×1728, шаг симуляции 30 Гц; активное окно материалов — 448×256 около игрока.
- Материалы представлены фиксированным enum из 18 значений; состояние клетки содержит материал, lifetime, heat и fuel.
- Мир — граф 8×12 (96 комнат), три слоя/биома и процедурная растеризация.
- Графический клиент использует собственные RGBA-банки, программный pixel raster и отдельные слои освещения/окклюзии/эффектов.
- Ветка содержит релизные артефакты и исторические baseline/эксперименты. Их нельзя считать активным runtime-кодом только по факту наличия в дереве.

## 2. Сопоставление с Noita

| Область | Что есть в Emberfield | Что раскрывают источники Noita | Разрыв / вывод |
|---|---|---|---|
| Каталог материалов | 18 статических типов и вручную заданные свойства в Rust | `materials.xml`: типы клеток, наследование, теги, графика, Wang-цвета, реакции и множество параметров | Нет импортируемой базы материалов, наследования, tag-expansion и универсальной таблицы реакций. Это крупнейший системный разрыв |
| Жидкости и порошки | Падение, боковое течение, плотность, ограничение движения клетки за тик | Разные классы материалов, плотность, статические/текучие среды, специальные свойства | Есть рабочая упрощённая модель, но нет эквивалентного набора параметров и полного поведения материалов |
| Тепло и горение | Целочисленная теплопередача, источники тепла, воспламенение, пар/дым, отдельная химическая фаза | Настраиваемые температуры, горение, кислород, продукты реакций, свойства материалов | Нет общей data-driven модели всех реакций и свойств; текущие правила — авторская ограниченная подсистема |
| Взрывы | Ограниченный радиус, дискретные лучи, поглощение материалами, отложенная мутация | Ray energy, HP/прочность и durability материалов, несколько типов урона/взаимодействия | Уже есть осмысленная модель лучей, но нет полной параметризации из материалов и точной Noita-модели |
| Генерация мира | Детерминированный граф комнат, seed-домены, собственная геология и rasterize | Wang tiles + pixel scenes, biome maps, специальные сцены и таблицы появления | Нет Wang-тайлового генератора, пиксельных сцен Noita и совместимости seed/worldgen |
| RNG | Собственный hash/roll и домены генератора | `noita_rng`: позиционный Bob-Jenkins hash + Park-Miller; отдельно описан MSVC LCG для клеточной симуляции | RNG не совместим с Noita; переносить его следует только при цели воспроизводимости, а не ради внешнего сходства |
| WAK/data pipeline | Ветка содержит собственные игровые assets; в активном Cargo workspace не обнаружен слой чтения Noita WAK/XML | `noita-data` описывает WAK и виртуальную файловую систему disk-over-wak; extractor/reversing repos исследуют формат | Нет собственного проверяемого импорта/снимка открытых игровых данных Noita |
| Жезлы и заклинания | Собственный bounded spell/wand код | Deck/draw, shuffle, multicast, payload shot states, trigger/timer, mana, cast delay, recharge и статистики | Не подтверждён полный стековый интерпретатор заклинаний и все состояния/правила Noita |
| Визуал и анимация | Собственные пиксельные спрайты, позы, покрытия, освещение, окклюзия и косметические эффекты | Sprite/animator/emitter declarations, Wang-материалы, pixel scenes, отдельные параметры графики | Хорошая собственная основа, но нет общего sprite/animation/emitter pipeline уровня Noita и динамического материала-шейдера |
| Карта и инструменты | Внутриигровой chart открытых комнат | mapcap/noitamap — инструменты съёмки и просмотра больших карт | Это инструменты наблюдения/анализа, не готовая игровая генерация; их ценность — QA и сравнение карт |

## 3. Что важно в перечисленных внешних проектах

- `noita.wiki.gg` — основной актуальный справочный источник для публичных деклараций, материалов, генерации и wand mechanics. Wiki описывает наблюдаемое/моддерское поведение, но не раскрывает весь native engine.
- `noita.fandom.com` — дополнительный исторический источник; спорные и устаревшие сведения нужно сверять с wiki.gg и версиями файлов игры.
- `Xkeeper0/noita-data` — скрипты/шима для чтения распакованных данных и анализа Lua/data, а не готовый движок симуляции.
- `NathanSnail/noitadata` — зеркало/снимок игровых data-файлов (в описании отмечено, что часть крупных audio bank файлов отсутствует); полезно для инвентаризации контента, но не заменяет проверку установленной версии.
- `noita-player/noitadocs` — материалы по reverse engineering, включая структуру WAK; это исследование формата, не спецификация полного игрового поведения.
- `dextercd/Noita-Wak-Extractor` — узкий инструмент извлечения архива.
- `dextercd/NoitaPatcher` — unofficial modding API extension; полезен для понимания точек расширения/хуков, но не является эталоном механик.
- `Hedede/noita-reversing` и `necauqua/noita-utility-box` — reverse-engineering/memory-inspection инструменты. Их результаты требуют привязки к версии игры и не должны напрямую превращаться в gameplay assumptions.
- `docs.rs/noita_rng` — полезен для точной проверки позиционного RNG и отдельного MSVC LCG.
- `docs.rs/noita-data` и `docs.rs/noita-materials` — наиболее пригодные архитектурные ориентиры для чтения WAK, typed material database, наследования, tag-expanded reactions и компактной сериализации.
- `TwoAbove/noita-tools` — анализ seed/worldgen и карт; полезен как методология независимых проверок генерации.
- `Dadido3/noita-mapcap` и `acidflow-noita/noitamap` — захват и просмотр больших карт; полезны для визуального регрессионного контроля, не для копирования runtime.

## 4. Подтверждённые границы текущего релиза

Собственная документация релиза 0.77 прямо ограничивает заявления: нет whole-world material solver, полной Noita parity, disk save для забега/журнала/настроек, полноценного аудиобэкенда и доказательств физического Android FPS/touch/lifecycle/thermal. Эти ограничения следует считать открытыми задачами, а не скрытыми недочётами, которые можно объявить исправленными по статическому просмотру.

Релизный README сообщает 1416 passed / 0 failed и 19 ignored для описанного validation-прогона. Это опубликованное проектом свидетельство, но в этой проверке я не запускал Rust/Gradle toolchain и не воспроизводил эти числа. GitHub Actions runs endpoint для репозитория вернул 0 runs; это не доказывает отсутствие локальных проверок, но автоматический CI в доступной истории не подтверждён.

## 5. Исправление, внесённое в отдельную ветку аудита

В `crates/sim/src/cave_world.rs` публичный `World::route(from, to)` индексировал фиксированный массив `prev` до проверки диапазона. Передача `from >= COUNT` или `to >= COUNT` могла вызвать panic. Добавлена проверка диапазона с возвратом пустого маршрута и regression test для `COUNT` и `usize::MAX`.

Изменение находится в отдельной ветке `audit/noita-world-route-guard`, не затрагивает исходную ветку. Патч повторно прочитан из GitHub после записи. Сборка и тест не запускались, поэтому исправление пока подтверждено просмотром diff, а не исполнением теста.

## 6. Рекомендуемая последовательность дальнейшей разработки

1. **Материалы как данные:** описать schema для MatterDef, MaterialState, tags, density, hardness/durability, thermal, ignition, graphics и reactions; загрузчик + валидация + стабильные ID. Сначала сохранить текущие 18 материалов как baseline-датасет.
2. **Реакции:** перейти от разрозненных ветвей к декларативным правилам с приоритетом, вероятностью, запретами повторной реакции в тик и тестами сохранения массы/энтальпии там, где это физически применимо.
3. **Симуляционные чанки:** отделить размер мира от активного окна, добавить dirty regions/sleeping chunks и детерминированное возобновление; измерять CPU/память на Android, а не только на desktop.
4. **Жезлы:** формализовать deck/draw/shot-state/payload stack, shuffle boundaries, mana accounting, cast/recharge clocks; затем покрыть oracle-тестами каждую комбинацию.
5. **Генерация:** оставить собственный graph generator, но сделать отдельный data-driven pipeline Wang-like tiles/pixel scenes/biome layers; сравнивать seed determinism и проходимость.
6. **Графика:** унифицировать sprite metadata, anchors, animation state machine, emitter descriptors, material overlays, lighting masks и occlusion. Отделить cosmetic particles от физической симуляции.
7. **QA и поставка:** добавить CI workflow, воспроизводимые Linux tests, Android build job, device/emulator smoke tests, touch/lifecycle/memory/thermal профилирование и подписанный release manifest.

## 7. Источники

- [Noita Wiki — CellData/material properties](https://noita.wiki.gg/wiki/CellData)
- [Noita Wiki — Materials](https://noita.wiki.gg/wiki/Material)
- [Noita Wiki — World generation](https://noita.wiki.gg/wiki/World_generation)
- [Noita Wiki — Guide: Wand Mechanics](https://noita.wiki.gg/wiki/Guide:Wand_Mechanics)
- [Noita Wiki — Wand Generation](https://noita.wiki.gg/wiki/Wand_Generation)
- [Noita Wiki — Data.wak](https://noita.wiki.gg/wiki/Data.wak)
- [noita_rng](https://docs.rs/noita-rng/latest/noita_rng/)
- [noita-data](https://docs.rs/noita-data/latest/noita_data/)
- [noita-materials](https://docs.rs/noita-materials/latest/noita_materials/)
- [Xkeeper0/noita-data](https://github.com/Xkeeper0/noita-data)
- [NathanSnail/noitadata](https://github.com/NathanSnail/noitadata)
- [noita-player/noitadocs — Reversing data.wak](https://github-wiki-see.page/m/noita-player/noitadocs/wiki/Reversing-data.wak)
- [dextercd/Noita-Wak-Extractor](https://github.com/dextercd/Noita-Wak-Extractor)
- [dextercd/NoitaPatcher](https://github.com/dextercd/NoitaPatcher)
- [necauqua/noita-utility-box](https://github.com/necauqua/noita-utility-box)
- [TwoAbove/noita-tools](https://github.com/TwoAbove/noita-tools)
- [Dadido3/noita-mapcap](https://github.com/Dadido3/noita-mapcap)
- [acidflow-noita/noitamap](https://github.com/acidflow-noita/noitamap)

---
Это техническая карта разрывов и план, а не заявление о полной реализации перечисленных систем.
