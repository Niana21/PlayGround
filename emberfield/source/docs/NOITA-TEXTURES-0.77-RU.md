# Noita-текстуры 0.77 — полупрозрачные жидкости, пятна, жилы

Источник характеристик: `data.wak`-производные материалы (`artifacts/research-noita/material-observations.json`,
снимок materials.xml) и `docs.rs/noita-materials`/noita.wiki.gg — графическая модель материалов Noita.

## Что именно у Noita (измерено, не придумано)

1. **Альфа жидкостей задана прямо в `<graphics color>` materials.xml:**
   - вода `A0376259` → альфа 160/255
   - кислота `4B00ed32` → альфа 75/255
   - масло `e63D3728` → альфа 230/255
   - лава — непрозрачная (светится сама), огонь `7fff6000`.
   Фон биома просвечивает сквозь жидкость — это основной «ноитовский» вид воды.

2. **`liquid_stains` у материалов** (вода 1, масло 4, кровь 2, радиоактивная жидкость 2):
   жидкость оставляет след на стенках, которых касается.

3. **`materials_gfx/*.png` + прожилки**: стены угольной шахты Noita несут жилы золота и угля
   в толще породы (материалы `gold`, `coal` в spawn-таблицах coalmine, см.
   `biome-animation-observations.json`).

## Что внесено в наш код

| № | Изменение | Код | Контракт-тест |
|---|---|---|---|
| 1 | Полупрозрачные тела жидкостей с альфой из materials.xml: вода 160, кислота 75, масло 230, спирт 150, жижа 238, кровь 235; лава непрозрачна | `cavern_look57.rs::liquid_alpha/translucent_liquid`, вызов в обоих растеризаторах (`cavern.rs`, `cavern_reference60.rs`) | `liquid_alphas_come_from_noita_materials_xml`, `translucent_liquid_blends_toward_backdrop_and_lava_stays_opaque` |
| 2 | Пятна жидкостей на породе (liquid_stains): кровь — красный след, кислота — выбеливание, масло — тёмный глянец, жижа — муть, спирт — светлый налёт, лава — обугливание. Замороженная формула воды сохранена байт-в-байт | `cavern_look57.rs::water_stain/chemical_stain`, зеркально в `stone60` | `chemical_stains_need_a_touching_liquid_and_water_keeps_frozen_formula` |
| 3 | Жилы золота и угля в породе шахтного слоя (как coalmine): отдельные шумовые поля → редкие кластеры; золото — яркие самородки в тёплой матрице, уголь — тёмные вкрапления | `cave_habitat.rs` (`Deposit::Gold/Coal`), `cavern_look57.rs::vein_glint` | `mine_veins_stay_in_the_mine_band_and_hold_clusters`, `vein_glints_are_rare_inside_dimmed_matrix` |

## Гарантии

- Frozen-оракул: оба растеризатора (быстрый и reference60) изменены зеркально;
  `historical60_raster_has_only_documented75_rock_deposit_delta` — PASS попиксельно.
- Пятна и жилы не меняют симуляцию: только цвет существующих клеток, без мутаций поля.
- Формула воды (r·79/100, g·9/10, b+5) не изменена — старые материалы вне новых жил и пятен
  новых жидкостей выглядят как раньше.

## Границы

- Паттерны `materials_gfx/*.png` не импортированы (референс-ассеты не используем) —
  жилы/пятна процедурные, по наблюдаемым характеристикам.
- Это не exact parity рендера Noita (шейдерная модель закрыта).

## Дополнение: горение жижи (slime) — второй химический проход

По materials.xml Noita slime (`[burnable]`) горит. Внесено в симуляцию:

| Изменение | Код | Тест |
|---|---|---|
| Жижа загорается от контактового тепла (порог 300, ниже дерева 240) и горит долго (`SLUDGE_LIFE=34`), превращаясь в дым | `cave_thermal.rs::ignition_heat`, `cave_materials.rs::ignite/thermal_sweep` | `sludge_ignites_at_contact_heat_and_burns_to_smoke` |
| Горящая жижа — источник огня (свет, поджиг акторов) наравне с деревом/маслом | `cave_materials.rs::hot`, `cave_combat_materials.rs::Contact::sample` | `lava_sets_adjacent_sludge_alight` |
| Лава поджигает жижу при контакте (как спирт) | `cave_materials.rs::lava_reaction` | `lava_sets_adjacent_sludge_alight` |
| Вода тушит горящую жижу форсированным теплообменом (k=16) | `cave_thermal.rs::exchange_pair/wetted` | `water_extinguishes_burning_sludge` |
| Кислота растворяет жижу (p=3) и спирт (p=2) — `[corrodible]` органика | `cave_materials.rs::acid_reaction` | `acid_dissolves_sludge_and_alcohol` |
| Горящая жижа пульсирует в рендере (зеркально в обоих растеризаторах) | `cavern.rs`, `cavern_reference60.rs` | оракул raster61 попиксельно |

Старые материалы (дерево/масло/вода) не затронуты: все условия добавочные.

## Дополнение: кровь — третий химический проход

По materials.xml Noita кровь (`blood`, wang `aa830000`) — красящая жидкость с
`liquid_stains=2`: пачкает тела, не горит, медленно подсыхает, смывается водой.
Внесено в симуляцию и рендер:

| Изменение | Код | Тест |
|---|---|---|
| Смерть врага даёт брызги жидкой крови (в дополнение к искрам) — как в Noita каждый смертельный удар оставляет лужу | `cave.rs::spawn_blood` в цикле смертей | `defeated_foes_splash_blood_into_open_air` |
| Контакт с кровью (footprint 7×9) ставит покрытие `blood` актору — и герою, и врагам | `cave_combat_materials.rs::Contact::body/sample`, `Coating.blood` | `blood_contact_coats_slowly_dries_and_water_washes_it` |
| Кровь медленно подсыхает (0.08/тик против 0.10 у масла), вода смывает форсированно | `Coating::surface_tick` | тот же тест |
| Кровь не горюча и не меняет модель урона | `Coating::tick` | `blood_coating_is_inert_fuel_wise` |
| Статус «В КРОВИ» не перекрывает «В МАСЛЕ»/«ГОРИТ» | `Coating::name` | `blood_coating_never_hides_simultaneous_oil_status` |
| Спрайты героя и врагов окрашиваются кровью (RGB 131,0,0 из wang) независимыми кластерами, не залезая на контур | `cavern_style76.rs::coat` | `blood_coating_does_not_create_rectangular_or_floating_pixels` |

Существующие брызги крови при ранении героя и попаданиях выстрелов сохранены;
новый проход добавляет только смертельный всплеск и стойкое покрытие тел.

## Дополнение: живые штольни — структура пещер и провинциальная жизнь

По наблюдениям Noita coalmine несёт деревянные крепи на потолках, корни свисают
с потолков изгибами, а провинции имеют собственную «живую» атмосферу. Внесено:

| Изменение | Код | Тест |
|---|---|---|
| Деревянные крепи: горизонтальный брус по фактическому потолку шахтных комнат (вариант-гейт `variant%4==1`, убежище исключено), с гнилью-разрывом; дерево горит и взрывается — это разрушаемое укрытие | `cave_nature.rs::timbering` (после всех поздних вырезок) | `mine_rooms_get_roof_timbering_with_decay_gaps` (24 сида) |
| Свисающие корни изгибаются квадратичной дугой (`j²/14`), сторона изгиба из бита варианта; в Timber/Mycelium вдвое длиннее | `cave_nature.rs::detail_materials` kind 4 | `hanging_roots_curve_with_depth_and_fill_only_air`, `root_sway_side_follows_the_variant_bit` |
| Провинциальная жизнь: светлячки в Timber (пульсирующие, дрейф у потолка), споры в Mycelium (медленный подъём с покачиванием); только Air-маска, не излучают материал/тепло/свет | `cavern_look57.rs::weather` | `provincial_ambient_life_stays_in_its_province_and_air_masked` |
| Баг: HUD героя не показывал покрытие кровью (проход 6) — добавлен статус «КРОВЬ n%» с тем же приоритетом, что и в Coating::name | `cavern_hud63.rs::combat_text` | `combat_text_reports_blood_coating_after_wet_and_oil` |

## Дополнение: срез растений — проход 8 (багфикс разрушения флоры)

Баг: при выстреле огромный гриб (древний древовидный экземпляр) распадался на
деревянные палки, а все мягкие растения просто исчезали (`alive=false`). По
наблюдениям Noita срезанное растение падает как то же самое растение. Внесено:

| Изменение | Код | Тест |
|---|---|---|
| Любое растение срезается в точке попадания: живой пень остаётся под срезом, срезанная часть падает физическим телом | `cave_flora.rs::sever` | `cut_mushroom_keeps_a_living_stump_and_falls_as_frond` |
| Срез у корня: растение целиком падает одним куском вместо исчезновения | `sever` | `low_cut_mushroom_is_fully_harvested_without_vanishing_debris` |
| Древний гриб: ствол падает кусками с фиолетовой палитрой складок (как у стоячего ствола), верхний кусок несёт свою шляпку (`crown`) | `sever`, `cavern_biomes.rs::living_flora` | `severed_ancient_trunk_falls_with_its_crown`, `severed_ancient_crown_and_frond_debris_render_as_the_same_plant` |
| Мягкие растения падают органикой (`BodyKind::Frond`, палитра по виду), а не деревом; горит как сухая флора; не превращается в клетки Wood — лежит как рыхлый обломок | `cave_bodies.rs::BodyKind::Frond`, `Branch.species/ancient/crown` | `frond_debris_burns_without_becoming_wood_cells` |
| Стрельба по падающим обломкам толкает их (уже существующая ветка веток теперь принимает и органику) | `Flora::hit` | `grass_is_targetable_and_finite` (обновлён) |

## Дополнение: живой цикл грибов — проход 9 (внимательный багфикс)

| Изменение | Код | Тест |
|---|---|---|
| Баг высоты пня: `height *= t` при `growth = 1` делал пень длиннее реального среза на долю `(1-growth)` — пень вылезал выше точки среза и перекрывал падающий кусок. Теперь пень заканчивается ровно на срезе (`height = length·t`) | `cave_flora.rs::sever` | `stump_ends_exactly_at_the_cut_not_higher` |
| Живой цикл: отдохнувший (уснувший на грунте) грибной обломок один раз прорастает спорами — новая маленькая грибница на жизнеспособной почве, без роста сквозь породу, не ближе 6px к другим растениям, в пределах глобального лимита | `cave_flora.rs::sprout_spores`, `Branch.sprouted` | `rested_fungus_debris_sprouts_exactly_one_new_fungus` |
