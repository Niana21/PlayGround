use emberfield_sim::{
    Balance, Game, V2,
    arsenal::{Loot, LootKind},
    combat_stats::DamageSource,
    vows::Vow,
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.invuln = 10000.0;
    g
}
#[test]
fn all_eight_real_attack_paths_credit_the_correct_source() {
    for source in DamageSource::ALL {
        let mut g = game();
        match source {
            DamageSource::Shots => g.player.shots = 1,
            DamageSource::Orbit => g.player.orbit = 1,
            DamageSource::Nova => g.player.nova = 1,
            DamageSource::Lightning => g.player.lightning = 1,
            DamageSource::Flame => g.player.flame = 1,
            DamageSource::Frost => g.player.frost = 1,
            DamageSource::Vanguard => {
                g.apply_vows([Some(Vow::Vanguard), None]).unwrap();
                assert!(g.dash());
            }
            DamageSource::Bomb => g.loot.push(Loot {
                id: 9000,
                pos: g.player.pos,
                kind: LootKind::Bomb,
            }),
        }
        let pos = if source == DamageSource::Orbit {
            g.orbit_positions()[0]
        } else {
            g.player.pos + V2::new(70.0, 0.0)
        };
        g.spawn_enemy(0, pos);
        // Isolated attack fixture, not terrain placement/pursuit validation.
        g.enemies[0].pos = pos;
        g.enemies[0].prev = pos;
        g.enemies[0].speed = 0.0;
        g.enemies[0].hp = 10000.0;
        g.enemies[0].max_hp = 10000.0;
        for _ in 0..120 {
            g.tick(V2::ZERO);
        }
        assert!(
            g.combat_stats.sources[source.index()].damage > 0.0,
            "missing {source:?}"
        );
        for other in DamageSource::ALL {
            if other != source {
                assert_eq!(
                    g.combat_stats.sources[other.index()].damage,
                    0.0,
                    "{source:?} credited {other:?}"
                );
            }
        }
        assert!((g.combat_stats.total_damage() - f64::from(g.metrics.damage_dealt)).abs() < 0.01);
    }
}
#[test]
fn evolved_weapons_are_grouped_with_their_base_source() {
    for source in [
        DamageSource::Shots,
        DamageSource::Orbit,
        DamageSource::Nova,
        DamageSource::Lightning,
        DamageSource::Flame,
        DamageSource::Frost,
    ] {
        let mut g = game();
        g.evolutions = [true; 6];
        match source {
            DamageSource::Shots => g.player.shots = 5,
            DamageSource::Orbit => g.player.orbit = 5,
            DamageSource::Nova => g.player.nova = 5,
            DamageSource::Lightning => g.player.lightning = 5,
            DamageSource::Flame => g.player.flame = 5,
            DamageSource::Frost => g.player.frost = 5,
            _ => unreachable!(),
        }
        let pos = if source == DamageSource::Orbit {
            g.orbit_positions()[0]
        } else {
            g.player.pos + V2::new(70.0, 0.0)
        };
        g.spawn_enemy(0, pos);
        let e = &mut g.enemies[0];
        e.pos = pos;
        e.prev = pos;
        e.speed = 0.0;
        e.hp = 100000.0;
        e.max_hp = e.hp;
        for _ in 0..120 {
            g.tick(V2::ZERO);
        }
        assert!(
            g.combat_stats.sources[source.index()].damage > 0.0,
            "evolved {source:?}"
        );
        assert_eq!(
            g.combat_stats
                .sources
                .iter()
                .filter(|s| s.damage > 0.0)
                .count(),
            1,
            "evolved {source:?} credited another source"
        );
    }
}
#[test]
fn ledger_stays_unchanged_during_choices_and_new_run_starts_empty() {
    let mut g = game();
    g.player.nova = 1;
    g.spawn_enemy(0, V2::new(50.0, 0.0));
    for _ in 0..120 {
        g.tick(V2::ZERO);
    }
    let snapshot = g.combat_stats.clone();
    assert!(snapshot.total_damage() > 0.0);
    g.phase = emberfield_sim::Phase::Choosing;
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    assert_eq!(snapshot, g.combat_stats);
    assert_eq!(game().combat_stats.total_damage(), 0.0);
}
