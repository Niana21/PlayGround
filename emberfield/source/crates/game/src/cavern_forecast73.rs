//! Pure five-second use of the production wand interpreter, never ideal DPS.
use emberfield_sim::{cave::STEP, cave_wand::Wand};
#[derive(Debug, Default, PartialEq)]
pub(super) struct Forecast {
    pub casts: u32,
    pub shots: u32,
    pub damage: f32,
    pub dry: u32,
    pub final_mana: f32,
}
pub(super) fn predict(original: &Wand) -> Forecast {
    let mut w = original.clone();
    let mut f = Forecast::default();
    for _ in 0..150 {
        w.tick(STEP);
        if w.wait() <= 0. && w.mana.is_finite() && w.mana >= 0. {
            f.casts += 1;
            // The production interpreter commits paid zero-projectile plans but returns None.
            // Count the ready zero-projectile plan, not every frame spent waiting.
            if w.preview_available().count == 0 {
                f.dry += 1;
            }
            if let Some(c) = w.cast() {
                for p in c.projectiles() {
                    f.shots += 1;
                    f.damage += p.damage;
                }
            }
        }
    }
    f.final_mana = w.mana;
    f
}
pub(super) fn acquired_line(original: &Wand) -> String {
    let mut w = original.clone();
    w.reset_cycle();
    line(&w)
}
pub(super) fn line(w: &Wand) -> String {
    let f = predict(w);
    format!(
        "5с удержания: {} снар. / {} холостых\nМана к концу {:.0}; урон по карте {:.0}\nБез учёта стен, попаданий и лимита снарядов.",
        f.shots, f.dry, f.final_mana, f.damage
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pure_repeatable_and_nonnegative() {
        for i in 0..3 {
            let w = Wand::starter(i);
            let before = format!("{w:?}");
            assert_eq!(predict(&w), predict(&w));
            assert_eq!(before, format!("{w:?}"));
            assert!(predict(&w).final_mana >= 0.);
        }
    }
    #[test]
    fn paid_empty_attempts_are_counted_not_wait_frames() {
        use emberfield_sim::cave_wand::Rune;
        let mut w = Wand::starter(0);
        w.deck = [Rune::Focus, Rune::Focus, Rune::Focus];
        let f = predict(&w);
        assert!(f.dry > 0 && f.dry < 150);
        assert_eq!(f.shots, 0);
        assert_eq!(f.casts, f.dry);
    }
    #[test]
    fn purchase_forecast_uses_real_reset_cycle_wait() {
        let w = Wand::starter(0);
        let mut acquired = w.clone();
        acquired.reset_cycle();
        assert_eq!(acquired_line(&w), line(&acquired));
        assert_eq!(w.wait(), 0.);
    }
}
