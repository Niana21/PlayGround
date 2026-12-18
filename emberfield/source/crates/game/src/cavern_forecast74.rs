//! Event timeline and explicitly counterfactual mana comparison on clones.
use super::*;
use emberfield_sim::cave_wand::Wand;
#[derive(Debug, PartialEq)]
pub(super) struct Moment {
    pub tick: u32,
    pub count: usize,
    pub mana: f32,
    pub wait: f32,
}
pub(super) fn moments(original: &Wand) -> Vec<Moment> {
    let mut w = original.clone();
    let mut out = Vec::with_capacity(8);
    for tick in 1..=150 {
        w.tick(cave::STEP);
        if w.wait() <= 0. {
            let count = w.preview_available().count;
            w.cast();
            if out.len() < 8 {
                out.push(Moment {
                    tick,
                    count,
                    mana: w.mana,
                    wait: w.wait(),
                });
            }
        }
    }
    out
}
pub(super) fn timeline(w: &Wand) -> String {
    let events = moments(w);
    let mut s = String::from("ПЕРВЫЕ 8 ГОТОВЫХ ПОПЫТОК ЗА 5с\n");
    for row in events.chunks(2) {
        for e in row {
            s.push_str(&format!(
                "{:.2}с: {}сн / М{:.0} / жд{:.2}  ",
                e.tick as f32 * cave::STEP,
                e.count,
                e.mana,
                e.wait
            ));
        }
        s.push('\n');
    }
    s
}
pub(super) fn diagnostic(w: &Wand) -> String {
    let real = forecast73::predict(w);
    let mut funded = w.clone();
    funded.maximum = 1_000_000.;
    funded.mana = funded.maximum;
    funded.regen = 0.;
    let ceiling = forecast73::predict(&funded);
    format!(
        "5с СЕЙЧАС: {} снар. / {} холостых / мана {:.0}\n5с БЕЗ ДЕФИЦИТА МАНЫ: {} снар. (условный, не обещание)\n{}",
        real.shots,
        real.dry,
        real.final_mana,
        ceiling.shots,
        if !w.editable_projectile() {
            "В колоде нет снаряда: одна мана это не исправит."
        } else if ceiling.shots > real.shots {
            "Мана ограничивает результат: проверь цену, приток и ритм."
        } else {
            "В этом окне дефицит маны не уменьшил число снарядов."
        }
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeline_uses_wait_not_every_frame() {
        let w = Wand::starter(0);
        let m = moments(&w);
        assert!(m.len() <= 8);
        assert!(m.windows(2).all(|p| p[1].tick > p[0].tick));
        assert!(m.iter().all(|m| m.mana >= 0. && m.wait >= 0.));
    }
    #[test]
    fn diagnostic_cannot_mutate_loadout() {
        let w = Wand::starter(0);
        let b = format!("{w:?}");
        let a = diagnostic(&w);
        assert_eq!(diagnostic(&w), a);
        assert_eq!(format!("{w:?}"), b);
    }
}
