//! Fixed-size, run-only combat ledger. Counts effective enemy HP removed,
//! never overkill. Run DPS and equipment-time DPS have explicit, separate clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageSource {
    Shots,
    Orbit,
    Nova,
    Lightning,
    Flame,
    Frost,
    Vanguard,
    Bomb,
}
impl DamageSource {
    pub const ALL: [Self; 8] = [
        Self::Shots,
        Self::Orbit,
        Self::Nova,
        Self::Lightning,
        Self::Flame,
        Self::Frost,
        Self::Vanguard,
        Self::Bomb,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Shots => "shots",
            Self::Orbit => "orbit",
            Self::Nova => "nova",
            Self::Lightning => "lightning",
            Self::Flame => "flame",
            Self::Frost => "frost",
            Self::Vanguard => "vanguard",
            Self::Bomb => "bomb",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SourceStats {
    pub damage: f64,
    pub hits: u64,
    pub critical_hits: u64,
    pub kills: u64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombatStats {
    pub sources: [SourceStats; 8],
    equipped_ticks: [u64; 8],
}
impl CombatStats {
    pub(crate) fn advance_equipment(&mut self, equipped: [bool; 8]) {
        for (ticks, present) in self.equipped_ticks.iter_mut().zip(equipped) {
            if present {
                *ticks = ticks.saturating_add(1);
            }
        }
    }
    /// Simulation time owned, including cooldown/empty battlefield, excluding menus.
    /// Consumable bombs have no equipment clock.
    pub fn equipped_seconds(&self, source: DamageSource) -> f64 {
        self.equipped_ticks[source.index()] as f64 * f64::from(crate::DT)
    }
    pub fn equipped_dps(&self, source: DamageSource) -> Option<f64> {
        let seconds = self.equipped_seconds(source);
        (seconds > 0.0).then(|| self.sources[source.index()].damage / seconds)
    }
    pub(crate) fn record(
        &mut self,
        source: DamageSource,
        effective: f32,
        critical: bool,
        killed: bool,
    ) {
        if !effective.is_finite() || effective <= 0.0 {
            return;
        }
        let row = &mut self.sources[source.index()];
        row.damage += f64::from(effective);
        row.hits = row.hits.saturating_add(1);
        row.critical_hits = row.critical_hits.saturating_add(u64::from(critical));
        row.kills = row.kills.saturating_add(u64::from(killed));
    }
    pub fn total_damage(&self) -> f64 {
        self.sources.iter().map(|s| s.damage).sum()
    }
    pub fn share(&self, source: DamageSource) -> f64 {
        let total = self.total_damage();
        if total > 0.0 {
            self.sources[source.index()].damage / total
        } else {
            0.0
        }
    }
    pub fn dps(&self, source: DamageSource, run_seconds: f32) -> f64 {
        if run_seconds.is_finite() && run_seconds > 0.0 {
            self.sources[source.index()].damage / f64::from(run_seconds)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Balance, Game, V2, vows::Vow};
    fn enemy() -> Game {
        let mut g = Game::new(42, Balance::bundled().unwrap());
        g.spawn_enemy(0, V2::new(100.0, 0.0));
        g
    }
    #[test]
    fn overkill_is_capped_and_a_dead_enemy_is_not_counted_twice() {
        let mut g = enemy();
        g.enemies[0].hp = 10.0;
        g.hit(0, 1000.0, DamageSource::Shots);
        g.hit(0, 1000.0, DamageSource::Bomb);
        let row = g.combat_stats.sources[DamageSource::Shots.index()];
        assert_eq!(row.damage, 10.0);
        assert_eq!(row.kills, 1);
        assert_eq!(row.hits, 1);
        assert_eq!(
            g.combat_stats.sources[DamageSource::Bomb.index()],
            SourceStats::default()
        );
        assert_eq!(g.metrics.damage_dealt, 10.0);
    }
    #[test]
    fn resistance_critical_and_vow_multipliers_are_recorded_after_adjustment() {
        let mut g = enemy();
        g.enemies[0].kind = 10;
        g.enemies[0].hp = 1000.0;
        g.enemies[0].chill = 1.0;
        g.apply_vows([Some(Vow::Rime), None]).unwrap();
        g.player.critical = 1.0;
        g.hit(0, 100.0, DamageSource::Frost);
        let row = g.combat_stats.sources[DamageSource::Frost.index()];
        assert!((row.damage - 112.2).abs() < 0.001);
        assert_eq!(row.critical_hits, 1);
        assert_eq!(row.kills, 0);
        assert!((row.damage - f64::from(g.metrics.damage_dealt)).abs() < 0.001);
    }
    #[test]
    fn zero_damage_does_not_inflate_hit_count_or_critical_statistics() {
        let mut g = enemy();
        g.player.critical = 1.0;
        g.hit(0, 0.0, DamageSource::Orbit);
        assert_eq!(g.combat_stats, CombatStats::default());
    }
    #[test]
    fn shares_sum_to_one_and_run_dps_is_not_equipment_dps() {
        let mut stats = CombatStats::default();
        stats.record(DamageSource::Shots, 60.0, false, false);
        stats.record(DamageSource::Bomb, 40.0, false, true);
        assert_eq!(stats.total_damage(), 100.0);
        assert_eq!(stats.share(DamageSource::Shots), 0.6);
        assert!(
            (DamageSource::ALL
                .into_iter()
                .map(|s| stats.share(s))
                .sum::<f64>()
                - 1.0)
                .abs()
                < 1e-12
        );
        assert_eq!(stats.dps(DamageSource::Shots, 30.0), 2.0);
    }
    #[test]
    fn zero_or_invalid_time_never_shows_nan_or_infinity() {
        let mut stats = CombatStats::default();
        stats.record(DamageSource::Shots, 12.0, false, false);
        for time in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(stats.dps(DamageSource::Shots, time), 0.0);
        }
        assert_eq!(CombatStats::default().share(DamageSource::Shots), 0.0);
    }
    #[test]
    fn invalid_record_is_ignored_and_source_keys_are_distinct() {
        let mut stats = CombatStats::default();
        for value in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            stats.record(DamageSource::Shots, value, true, true);
        }
        assert_eq!(stats, CombatStats::default());
        let keys: std::collections::BTreeSet<_> =
            DamageSource::ALL.into_iter().map(|s| s.key()).collect();
        assert_eq!(keys.len(), 8);
    }
}
