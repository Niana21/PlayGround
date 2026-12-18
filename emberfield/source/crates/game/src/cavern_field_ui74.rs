//! Fieldwork pages are rebuilt only on explicit navigation. No per-frame map scan.
use super::*;
use cave::fieldwork74::{FOES, REGIONS, TASKS};
use expedition73::Page;
fn pair(p: &mut ChildSpawnerCommands, font: &Handle<Font>, a: (&str, Action), b: (&str, Action)) {
    p.spawn(Node {
        column_gap: px(6),
        ..default()
    })
    .with_children(|r| {
        small_button(r, font, a.0, a.1);
        small_button(r, font, b.0, b.1);
    });
}
pub(super) fn page(
    p: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    state: &Run,
    book: &expedition73::Book,
    small: f32,
) -> bool {
    let g = &state.cave;
    let f = &g.fieldwork;
    match book.page {
        Page::Field => {
            p.spawn(text("ПОЛЕВАЯ СТАНЦИЯ", font, 20.));
            p.spawn(text("T — локальная проба · K — толчок · V — метка.\nДействие после закрытия, только в живом мире. Записи не сохраняются на диск.",font,small));
            pair(
                p,
                font,
                ("ЩУП / ПРОБА", Action::Probe),
                ("ПОСТАВИТЬ МЕТКУ", Action::Mark),
            );
            pair(
                p,
                font,
                ("ПРОБЫ МАТЕРИАЛОВ", Action::Book(Page::Samples(0))),
                ("ПУТЬ / ВОЗВРАТ", Action::Book(Page::Route)),
            );
            pair(
                p,
                font,
                ("ЗАПИСИ КОНТУРОВ", Action::Book(Page::Regions(0))),
                ("ВСТРЕЧЕННЫЕ", Action::Book(Page::Bestiary(0))),
            );
            pair(
                p,
                font,
                ("СОБЫТИЯ / УЧЁТ", Action::Book(Page::Incidents)),
                ("ПОЛЕВЫЕ ЗАДАЧИ", Action::Book(Page::Tasks)),
            );
        }
        Page::Samples(index) => {
            let index = index % 12;
            p.spawn(text(&format!("АРХИВ ПРОБ · {}/12", index + 1), font, 20.));
            if let Some(s) = f.samples[index] {
                p.spawn(text(&format!("{} · этаж {} · {}:{:02}\nКлетка ({:.0},{:.0}) · тепло {} · энтальпия {}\nТопливо {} · активное горение {}\nЭто сохранённое измерение в игровых единицах, не удалённый датчик.",s.cell.mat.name(),s.floor,s.tick/1800,(s.tick/30)%60,s.at.x,s.at.y,s.cell.heat,s.cell.enthalpy(),s.cell.fuel,s.cell.life),font,small));
                p.spawn(text(material_hint(s.cell.mat), font, small));
            } else {
                p.spawn(text("НЕ ИЗМЕРЕНО\nЩуп читает первую открытую клетку до 24 пикселей по прицелу.\nЗа камнем не видит; проба не извлекает и не нагревает материал.",font,small));
            }
            pair(
                p,
                font,
                ("< ПРОБА", Action::Book(Page::Samples((index + 11) % 12))),
                ("ПРОБА >", Action::Book(Page::Samples((index + 1) % 12))),
            );
            small_button(p, font, "НОВАЯ ЛОКАЛЬНАЯ ПРОБА", Action::Probe);
        }
        Page::Route => {
            p.spawn(text("СВОЙ ПУТЬ · ТЕКУЩИЙ ЭТАЖ", font, 20.));
            p.spawn(Node{column_gap:px(12),..default()}).with_children(|r|{
   r.spawn((Node{width:px(190),height:px(170),position_type:PositionType::Relative,border:UiRect::all(px(1)),..default()},BorderColor::all(Color::srgb(0.3,0.45,0.46)),BackgroundColor(INK))).with_children(|map|{
    for at in &f.trace{map.spawn((Node{position_type:PositionType::Absolute,left:percent(at.x/cave::W as f32*96.),top:percent(at.y/cave::H as f32*96.),width:px(2),height:px(2),..default()},BackgroundColor(Color::srgb(0.44,0.63,0.61))));}
    for (i,at)in f.marks.iter().enumerate(){map.spawn((Node{position_type:PositionType::Absolute,left:percent(at.x/cave::W as f32*96.),top:percent(at.y/cave::H as f32*96.),..default()},text(&format!("{}",i+1),font,12.)));}
    map.spawn((Node{position_type:PositionType::Absolute,left:percent(g.pos.x/cave::W as f32*96.),top:percent(g.pos.y/cave::H as f32*96.),width:px(5),height:px(5),..default()},BackgroundColor(Color::srgb(0.91,0.76,0.41))));
   });
   r.spawn(Node{width:percent(60),flex_direction:FlexDirection::Column,row_gap:px(4),..default()}).with_children(|info|{
    info.spawn(text("Точки — последние 128 отсчётов твоего пути.\nЭто не рельеф, не маршрут сквозь стены и не поиск тайников.\nДо 6 своих меток; старейшая заменяется.",font,small));
    for(i,at)in f.marks.iter().enumerate(){let d=*at-g.pos;info.spawn(text(&format!("{}: ({:.0},{:.0}) · Δ{:+.0}/{:+.0}",i+1,at.x,at.y,d.x,d.y),font,small));}
   });
  });
            pair(
                p,
                font,
                ("ОСТАВИТЬ МЕТКУ ЗДЕСЬ", Action::Mark),
                ("СВЕРКА ОТ УБЕЖИЩА", Action::Book(Page::Logistics)),
            );
        }
        Page::Logistics => {
            p.spawn(text("СВЕРКА ВЫЛАЗКИ", font, 20.));
            if let Some(s) = f.refuge {
                p.spawn(text(&format!("От последнего настоящего отдыха ({:.0},{:.0})\nПрошло {:.1} мин · удаление {:.0} пикселей по прямой\nHP {:+.0} · золото {:+} · вода {:+}\nПодтверждённых кастов {}\nПрямая дистанция — не длина безопасного обратного пути.",s.at.x,s.at.y,g.journey.ticks.saturating_sub(s.tick)as f32/1800.,(g.pos-s.at).length(),g.hp-s.hp,g.gold as i64-s.gold as i64,g.flask.count(Matter::Water)as i64-s.water as i64,g.journey.casts.saturating_sub(s.casts)),font,small));
            } else {
                p.spawn(text("Опорная сверка появится после настоящего отдыха у печати.\nПанель не лечит, не возвращает и не помечает неизвестное убежище.",font,small));
            }
            p.spawn(text(&format!("ВСЯ ЭКСПЕДИЦИЯ: {} обменов · {} золота потрачено\nЭти данные переносятся между этажами; оставленный жезл — нет.",f.purchases,f.spent),font,small));
        }
        Page::Regions(index) => {
            let i = index % 6;
            p.spawn(text(&format!("ЗАПИСЬ КОНТУРА · {}/6", i + 1), font, 20.));
            if f.regions & (1 << i) != 0 {
                p.spawn(text(
                    emberfield_sim::cave_world::Province::ALL[i].name(),
                    font,
                    small,
                ));
                p.spawn(text(REGIONS[i], font, small));
            } else {
                p.spawn(text("НЕИЗВЕСТНЫЙ КОНТУР\nЗапись открывается только после настоящего входа в подземную область.\nКоординаты и скрытое содержимое не показываются.",font,small));
            }
            pair(
                p,
                font,
                ("< КОНТУР", Action::Book(Page::Regions((i + 5) % 6))),
                ("КОНТУР >", Action::Book(Page::Regions((i + 1) % 6))),
            );
        }
        Page::Bestiary(index) => {
            let i = index % 5;
            p.spawn(text(&format!("ВСТРЕЧЕННЫЕ · {}/5", i + 1), font, 20.));
            if f.seen & (1 << i) != 0 || f.defeated[i] > 0 {
                p.spawn(text(FOES[i].0, font, small));
                p.spawn(text(FOES[i].1, font, small));
                p.spawn(text(&format!("Подтверждённых побед: {}\nНаблюдение не показывает текущие позиции или здоровье скрытых врагов.",f.defeated[i]),font,small));
            } else {
                p.spawn(text("НЕ ВСТРЕЧЕН\nЗапись появляется при близком прямом наблюдении или подтверждённой победе.\nКоличество врагов на карте не раскрывается.",font,small));
            }
            pair(
                p,
                font,
                ("< ВИД", Action::Book(Page::Bestiary((i + 4) % 5))),
                ("ВИД >", Action::Book(Page::Bestiary((i + 1) % 5))),
            );
        }
        Page::Incidents => {
            p.spawn(text("ХРОНИКА · ПОСЛЕДНИЕ СОБЫТИЯ", font, 20.));
            p.spawn(Node {
                column_gap: px(12),
                ..default()
            })
            .with_children(|r| {
                for chunk in f.log.iter().rev().take(12).collect::<Vec<_>>().chunks(6) {
                    r.spawn(Node {
                        width: percent(49),
                        row_gap: px(5),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|col| {
                        for e in chunk {
                            col.spawn(text(
                                &format!(
                                    "Э{} {}:{:02} · {}",
                                    e.floor,
                                    e.tick / 1800,
                                    (e.tick / 30) % 60,
                                    e.event.label()
                                ),
                                font,
                                small,
                            ));
                        }
                    });
                }
            });
            if f.log.is_empty() {
                p.spawn(text(
                    "Событий ещё нет. Фиксируются настоящие действия, не кадры анимации.",
                    font,
                    small,
                ));
            }
            small_button(
                p,
                font,
                "РАСХОДЫ / СВЕРКА ВЫЛАЗКИ",
                Action::Book(Page::Logistics),
            );
        }
        Page::Tasks => {
            p.spawn(text("ПОЛЕВОЙ ПРОТОКОЛ", font, 20.));
            for (i, label) in TASKS.iter().enumerate() {
                p.spawn(text(
                    &format!(
                        "{} {}",
                        if f.tasks & (1 << i) != 0 {
                            "[+]"
                        } else {
                            "[ ]"
                        },
                        label
                    ),
                    font,
                    small,
                ));
            }
            p.spawn(text("Необязательные наблюдения смены. Без награды из воздуха.\nРезультаты переносятся глубже; новый забег начинает их заново.",font,small));
        }
        Page::Palette(slot, bank) => {
            use emberfield_sim::cave_wand::Rune;
            let slot = slot.min(2);
            let bank = bank % 2;
            p.spawn(text(
                &format!("ВЫБОР КАРТЫ · ЖЕЗЛ {} / СЛОТ {}", state.wand + 1, slot + 1),
                font,
                20.,
            ));
            p.spawn(text("Выбор заменяет одну физическую карту только у верстака.\nМана не пополняется; текущее ожидание не сокращается.",font,small));
            for row in 0..3 {
                p.spawn(Node {
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|r| {
                    for col in 0..3 {
                        let offset = row * 3 + col;
                        if offset >= 8 {
                            continue;
                        }
                        let rune = Rune::ALL[bank * 8 + offset];
                        small_button(
                            r,
                            font,
                            &format!("{} · {:+.0} М", rune.name(), rune.mana_cost()),
                            Action::ChooseRune(slot, rune),
                        );
                    }
                });
            }
            small_button(
                p,
                font,
                "ДРУГИЕ 8 КАРТ >",
                Action::Book(Page::Palette(slot, (bank + 1) % 2)),
            );
        }
        Page::Exchange => {
            p.spawn(text("ПРЕЖНИЙ ЖЕЗЛ · ТОЧНЫЙ ОБМЕН", font, 20.));
            if let Some((at, w)) = &g.exchange {
                let current = &g.wands[state.wand];
                p.spawn(text(&format!("Оставлен на этом этаже ({:.0},{:.0}) · доступ {}\nМана {:.0}/{:.0} · +{:.0}/с · каст {:.2} / цикл {:.2}\n{} / {} / {}\nТВОЙ СЕЙЧАС: М{:.0}/{:.0} +{:.0}/с · каст {:.2} / цикл {:.2}",at.x,at.y,if g.exchange_in_reach(){"ДА"}else{"НЕТ"},w.mana,w.maximum,w.regen,w.delay,w.recharge,w.deck[0].name(),w.deck[1].name(),w.deck[2].name(),current.mana,current.maximum,current.regen,current.delay,current.recharge),font,small));
                p.spawn(text(&forecast73::acquired_line(w), font, small));
                if g.exchange_in_reach() {
                    small_button(p, font, "ОБМЕНЯТЬ БЕЗ ЗОЛОТА / ПОПОЛНЕНИЯ", Action::Reclaim);
                }
            } else {
                p.spawn(text("На этом этаже ещё не оставлен жезл.", font, small));
            }
        }
        Page::Forecast => {
            let w = &g.wands[state.wand];
            p.spawn(text("ЖЕЗЛ · РИТМ И МАНА", font, 20.));
            p.spawn(text(&forecast74::diagnostic(w), font, small));
            p.spawn(text(&forecast74::timeline(w), font, small));
            p.spawn(text("Один и тот же production-интерпретатор на клоне.\nНе предсказывает стены, попадания, предел пула или фактический взрывной урон.",font,small));
        }
        Page::Settings => {
            p.spawn(text("ПРЕДСТАВЛЕНИЕ / ОБРАТНАЯ СВЯЗЬ", font, 20.));
            small_button(
                p,
                font,
                if book.quiet {
                    "ЭФФЕКТЫ: СПОКОЙНЫЕ"
                } else {
                    "ЭФФЕКТЫ: ОБЫЧНЫЕ"
                },
                Action::Quiet,
            );
            small_button(
                p,
                font,
                if book.show_trace {
                    "СЛЕД В МИРЕ: ВКЛ"
                } else {
                    "СЛЕД В МИРЕ: ВЫКЛ"
                },
                Action::Trace,
            );
            p.spawn(text("Спокойный режим убирает декоративные вспышки, но не снаряды,\nфитили, подготовку атак, огонь и индикаторы опасности.\nСлед — только собственные отсчёты, с маской видимости и проверкой стен.\nНастройки действуют в этом процессе и не меняют физику / seed.",font,small));
        }
        _ => return false,
    }
    true
}
pub(super) fn material_hint(m: Matter) -> &'static str {
    match m {
        Matter::Water => {
            "Вода тушит и смывает масло. Клетки можно переносить сосудом; тепло/масса не исчезают при наборе."
        }
        Matter::Oil => {
            "Лёгкая горючая фаза. Не путай полное погружение с покрытием: масляное покрытие скользит и продлевает огонь."
        }
        Matter::Rock | Matter::Bedrock | Matter::Crystal => {
            "Твёрдая преграда. Щуп измеряет только открытую грань. Бур не режет камень или коренную породу."
        }
        Matter::Soil | Matter::Sand => {
            "Подвижная или мягкая порода. Потеря опоры может изменить проход; проба не гарантирует устойчивость крыши."
        }
        Matter::Wood => {
            "Конечное топливо; нагрев и активное горение — разные поля. Обломки имеют массу и вращение."
        }
        Matter::Steam | Matter::Smoke => {
            "Газ вытесняет воздух. Тепло пробы, а не название пара, определяет риск ожога."
        }
        Matter::Fire => {
            "Опасный активный материал. Щуп не защищает от контакта и не прекращает горение."
        }
        Matter::Lava => {
            "Постоянный источник жара: поджигает при контакте, вода и кровь обращаются в пар и камень."
        }
        Matter::Acid => {
            "Разъедает породу, почву и порох, расходуя себя; при контакте наносит постоянный урон."
        }
        Matter::Sludge => "Тяжёлая жижа: тонет в воде и масле, медленно вредит при контакте.",
        Matter::Blood => "Плотная жидкость существ: ведёт себя как вода, но тонет в ней.",
        Matter::Alcohol => {
            "Летучая жидкость: вспыхивает от слабого нагрева и покрывает тело, как масло."
        }
        Matter::Gunpowder => {
            "Порошок: детонирует от нагрева, разрушая породу вокруг; кислота может поджечь его."
        }
        Matter::Air => {
            "Открытый воздух может хранить тепло. Числа — внутренние игровые единицы, не градусы."
        }
    }
}
