//! Thin display of the production interpreter, no separate cost/parser rules.
use emberfield_sim::cave_wand::Wand;
pub(super) fn preview(w: &Wand) -> String {
    let p = w.preview_available();
    let shots = p
        .projectiles()
        .iter()
        .map(|s| match s.kind {
            1 => "УГОЛЬ",
            2 => "БОМБА",
            5 => "БУР",
            _ => "ИСКРА",
        })
        .collect::<Vec<_>>()
        .join(" + ");
    let stats = p
        .projectiles()
        .iter()
        .map(|s| {
            format!(
                "{} {:.0} / СКОР {:.0} / {:.2}с{}{}{}{}",
                if s.kind == 2 {
                    "ВЗРЫВ"
                } else {
                    "УРОН"
                },
                s.damage,
                s.speed,
                s.life,
                if s.flight.bounces > 0 {
                    " ОТСКОК"
                } else {
                    ""
                },
                if s.flight.homing { " НАВОД" } else { "" },
                if s.flight.gravity > 0. {
                    " ДУГА"
                } else {
                    ""
                },
                if s.flight.pierce > 0 {
                    " ПРОБОЙ"
                } else {
                    ""
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" + ");
    let slots = p.slots[..p.reads]
        .iter()
        .enumerate()
        .map(|(i, s)| format!("{}{}", s + 1, if p.skipped[i] { "x" } else { "" }))
        .collect::<Vec<_>>()
        .join("→");
    let skips = p.skipped[..p.reads].iter().filter(|v| **v).count();
    let status = if skips > 0 {
        "ЕСТЬ ПРОПУСКИ"
    } else {
        "МАНЫ ХВАТАЕТ"
    };
    let shots = if p.count == 0 {
        "НЕТ СНАРЯДА / ХОЛОСТОЙ ХОД".into()
    } else {
        shots
    };
    let stats = if p.count == 0 {
        if w.editable_projectile() {
            "Не хватило маны на снаряд; оплаченные карты расходуются.".into()
        } else {
            "Модификаторы сами не стреляют. Добавь снаряд.".into()
        }
    } else {
        stats
    };
    format!(
        "СЛЕД.: {shots} · {:.0} МАНЫ · {status}\nКАРТЫ {slots}{} (x: МАЛО МАНЫ) · КАСТ {:.2} / ЦИКЛ {:.2}с\nТАЙМЕРЫ: КАСТ {:.2} / ЦИКЛ {:.2}с (НЕ СУММА)\nОТДАЧА {:.0} · {stats}",
        p.cost,
        if p.wrapped { " / ВОЗВРАТ" } else { "" },
        p.cast_delay,
        p.recharge_time,
        w.cast_wait,
        w.recharge_wait,
        p.recoil
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use emberfield_sim::cave_wand::Rune;
    #[test]
    fn mixed_group_is_named_and_costed_from_actual_plan() {
        let mut w = Wand::starter(0);
        w.deck = [Rune::Twin, Rune::Spark, Rune::Ember];
        let text = preview(&w);
        assert!(
            text.contains("ИСКРА + УГОЛЬ") && text.contains("15 МАНЫ") && text.contains("1→2→3")
        );
    }
    #[test]
    fn skipped_no_mana_cards_and_empty_attempt_are_visible() {
        let mut w = Wand::starter(0);
        w.deck = [Rune::Spark, Rune::Twin, Rune::Ember];
        w.cursor = 1;
        w.mana = 0.;
        let text = preview(&w);
        assert!(
            !text.contains("ВОЗВРАТ")
                && text.contains("2x→3x")
                && text.contains("ПРОПУСКИ")
                && text.contains("НЕТ СНАРЯДА")
        );
    }
    #[test]
    fn no_projectile_is_not_a_free_cast() {
        let mut w = Wand::starter(0);
        w.deck = [Rune::Haste; 3];
        assert!(preview(&w).contains("НЕТ СНАРЯДА"));
    }
    #[test]
    fn preview_is_pure_even_when_wand_is_waiting() {
        let mut w = Wand::starter(0);
        w.cast_wait = 2.;
        w.recharge_wait = 1.;
        let before = w.clone();
        assert!(preview(&w).contains("КАСТ 2.00 / ЦИКЛ 1.00"));
        assert_eq!(before, w);
    }
}

#[cfg(test)]
mod tests62 {
    use super::*;
    use emberfield_sim::cave_wand::Rune;
    #[test]
    fn poor_wand_shows_actual_plain_spark_and_skipped_modifier() {
        let w = Wand {
            deck: [Rune::Power, Rune::Spark, Rune::Ember],
            mana: 3.,
            ..Wand::starter(0)
        };
        let s = preview(&w);
        assert!(s.contains("ИСКРА · 3 МАНЫ") && s.contains("1x→2") && s.contains("УРОН 9"));
    }
    #[test]
    fn paid_empty_attempt_is_explicit_not_false_no_cost() {
        let w = Wand {
            deck: [Rune::Power, Rune::Spark, Rune::Ember],
            mana: 7.,
            ..Wand::starter(0)
        };
        let s = preview(&w);
        assert!(
            s.contains("ХОЛОСТОЙ ХОД") && s.contains("7 МАНЫ") && s.contains("оплаченные карты")
        );
    }
    #[test]
    fn preview_never_promises_unaffordable_bomb() {
        let w = Wand {
            deck: [Rune::Twin, Rune::Spark, Rune::Bomb],
            mana: 7.,
            ..Wand::starter(0)
        };
        let s = preview(&w);
        assert!(s.contains("ИСКРА · 7 МАНЫ") && !s.contains("СЛЕД.: ИСКРА + БОМБА"));
    }
}
