#!/usr/bin/env python3
"""32 substantive runtime changes, not test/doc/version tasks."""
from pathlib import Path
import json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v76'
rows=[
('Нулевая линия: один blend','Совпавшие концы линии смешивали пиксель дважды','cavern.rs','Paint::line: один write для совпавших концов','zero_length_line_blends_once_not_twice'),
('Дробная alpha исходного спрайта','Любая ненулевая source alpha считалась непрозрачной','cavern.rs','write_coverage объединяет source alpha, visibility и opacity','sprite_uses_source_alpha_not_just_nonzero'),
('Маска механизмов не теряется','fixtures затирал terrain_clip вызывающей стороны','cavern_graphics74.rs','Сохранение и восстановление исходной маски','fixtures_restore_caller_terrain_mask'),
('Маска собственного следа не теряется','trail сбрасывал исходный terrain_clip','cavern_graphics74.rs','Возврат прежней маски после маркеров следа','own_trace_restores_caller_terrain_mask'),
('Маска объектного прохода не теряется','Объектный проход возвращал None вместо caller mask','cavern_view66.rs','draw_style возвращает clip и visibility floor вызывающей стороны','object_layer_restores_caller_terrain_mask'),
('Преломление не раскрывает невидимое','Water refraction писал напрямую без visibility destination/source','cavern_graphics74.rs','Проверка обеих alpha и ослабление по destination alpha/opacity','water_refraction_does_not_ignore_zero_visibility'),
('Обод пузыря остаётся в жидкости','Проверялся центр, но не каждый пиксель обода','cavern_graphics73.rs','Проверка liquid для каждого пикселя обода','bubble_rim_does_not_escape_its_liquid'),
('Видимый снаряд получает emissive slot','Первые четыре невидимых снаряда съедали весь бюджет','cavern_art52.rs','Бюджет расходуется только на конечные видимые on-screen источники','visible_emissive_not_starved_by_offscreen_shots'),
('Световой ореол не проходит сквозь преграду','Air за тонкой стенкой мог получить прямое свечение','cavern_art52.rs','sight::clear для пары источник–пиксель','emissive_respects_solid_shadow_and_caller_opacity'),
('Сдержанный радиальный emissive','Грубые ступени интенсивности и прямой write без opacity','cavern_art52.rs','Целочисленный radial falloff с source/destination visibility и caller opacity','emissive_respects_solid_shadow_and_caller_opacity'),
('Внутренний выборочный контур персонажей','Плоские кластеры тела сливались с грунтом','cavern_style76.rs','sprite: затемнение нижней/теневой и подсветка верхней кромки внутри alpha','selective_contour_changes_values_not_body_coverage'),
('Одинаковая реакция на урон во всех позах','Раздельные idle/action банки давали несовместимый hurt signal','cavern_style76.rs','Единый tint применяется после выбора позы без изменения silhouette','all_hero_pose_banks_receive_the_same_invulnerability_signal'),
('Влага и масло на теле героя','Фиксированные точки не совпадали с повёрнутым телом и action-позами','cavern_style76.rs','coat использует source pixels выбранного кадра и facing','hero_finish_stays_inside_authored_silhouette'),
('Покрытия на телах врагов','У enemy coatings не было согласованного силуэтного отображения','cavern_style76.rs','Влажные/масляные отметки ограничены alpha enemy frame и terrain clip','enemy_coating_and_contour_keep_solid_pixels_untouched'),
('Плавное ослабление покрытий','Слабая остаточная wetness выглядела как полная влажность','cavern_style76.rs','Coverage покрытия масштабируется реальной оставшейся силой','coating_strength_follows_authoritative_remaining_amount'),
('Индивидуальные часы тела и придатков врага','Общий tick синхронизировал соседних противников','cavern_style76.rs','enemy_clock учитывает origin/kind/state и передаётся телу/anatomy','individual_idle_clocks_reach_distinct_rendered_frames'),
('Разворот тела по атаке','Тело всегда смотрело в одну сторону независимо от locked aim','cavern_style76.rs','Flip по locked aim при warning/recovery, иначе по remembered target','aiming_left_flips_enemy_body_coverage'),
('Объёмные кластеры предметов','Тринадцать prop-банков не имели согласованной светотеневой кромки','cavern_style76.rs','Оригинальные prop banks проходят inside finish без расширения силуэта','prop_finish_preserves_all_thirteen_authored_silhouettes'),
('Жезл не пересекает стену от руки','Проверка nozzle не гарантировала видимость всего отрезка от hand','cavern_style76.rs','wand_tip проверяет видимость полного hand–tip segment','hand_to_wand_segment_cannot_cross_a_wall'),
('Даже одна клетка содержимого видна','Округление вниз рисовало почти пустую колбу пустой','cavern_style76.rs','Ceil occupancy в диапазоне 1..6 для любого amount>0','one_real_liquid_cell_is_not_drawn_as_an_empty_bottle'),
('Правильное соотношение воды и масла','Water rows относительно полной ёмкости искажали неполные смеси','cavern_style76.rs','Строки воды выводятся из fraction water/actual amount','mixed_bottle_is_quantized_from_real_fraction_not_capacity'),
('Длина хвоста зависит от скорости','Почти неподвижный shot имел ложный фиксированный хвост','cavern_style76.rs','tail_length=clamp(speed/35,0,7)','stationary_projectile_has_no_false_four_pixel_tail'),
('Хвост обрывается у первой стены','Линия могла возобновляться на воздухе за препятствием','cavern_style76.rs','Пошаговый backwards trace останавливается на первом перекрытии','projectile_trail_stops_at_first_obstruction'),
('Различимые головки payload','Огонь, spark и drill имели одинаковую геометрию значка','cavern_style76.rs','Компактные отдельные fire/drill кластеры','spark_fire_and_drill_do_not_share_the_same_head_icon'),
('Руны полёта ориентированы по движению','Экранные боковые метки теряли смысл при вертикальном выстреле','cavern_style76.rs','Homing/bounce/pierce glyphs строятся в tangent/normal basis velocity','flight_modifiers_rotate_with_velocity_not_screen_axes'),
('Исчезновение частиц по реальному lifetime','Motes обрывались с полной интенсивности','cavern_style76.rs','Coverage плавно уменьшается в последние0.18s с возвратом caller opacity','particle_expiry_fades_and_restores_caller_opacity'),
('Пыль шага соответствует опоре','Одинаковая пыль скрывала различие Soil/Sand/Wood/Rock','cavern_style76.rs','Реальный Step event выбирает локальный support material','footstep_dust_uses_the_actual_support_material'),
('Приземление: контактный веер','Сплошная линия выглядела как платформа/геометрия','cavern_style76.rs','Восемь разлетающихся частиц только в Air по реальному Land event','landing_is_a_contact_fan_not_a_solid_horizontal_bar'),
('Масляные и водяные всплески различаются','Splash не отражал фактическую среду','cavern_style76.rs','Material-aware palette и симметричные траектории с lifetime fade','oil_splash_is_not_painted_like_water'),
('Ленивая отдельная фактура Rock/Soil','Cache промаха вычислял обе дорогие фактуры для одной требуемой породы','cavern.rs','Запрашивается только нужная ink family; обе инвалидируются при смене ring key','lazy_ink_can_switch_material_without_stale_or_speculative_family'),
('Нет открытой полосы восточной опоры','Физическая Bedrock опора получала яркую exposed skin','cavern_surface54.rs','Подавление только декоративной skin на известной восточной опоре; физика неизменна','buried_east_buttress_does_not_draw_a_bright_exposed_stripe'),
('Титульная дымка не перечёркивает гору','Движущиеся горизонтальные полосы рисовались поверх массива/ближних деревьев','cavern_graphics74.rs','Слабая дымка только над общей ridge geometry и вне тёмных foreground pixels','title_motion_is_bounded_deterministic_and_separate'),
]
features=[dict(id=f'76-{i:02}',title=t,cause=c,code='crates/game/src/'+f,change=ch,verification=test,classification='reproduced_fix'if i<=8 else'visual_or_pipeline_improvement')for i,(t,c,f,ch,test)in enumerate(rows,1)]
assert len(features)==32
report=dict(version='0.76.0',baseline='delivered0.75.0/code76/gen14,324 SHA-pinned inputs frozen before edits',features=features,excluded_from_count=['tests','documentation','version bump','source research','reverted underside wetness experiment','neighbor sample reuse','diagnostic atlas','flask pose refactor','style bubble palette'],limits=['Exact Noita engine/art parity is not established. Original assets only.','No physical Android install/touch/lifecycle/thermal/FPS proof.','No disk save; local near-player material simulation remains bounded.','Visual head/glyph/cue changes do not add gameplay impacts.','Download receipt remains unconfirmed.'])
(A/'feature-ledger.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print('32 substantive runtime entries, each cause/change/code/verification')
