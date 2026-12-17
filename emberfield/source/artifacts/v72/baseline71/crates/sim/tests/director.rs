use emberfield_sim::{
    Balance, DT, Game, Phase, V2,
    director::{self, Formation, Incursion},
    world::Biome,
};
fn quiet(biome: Biome) -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 1_000_000.0;
    b.boss_at = 1_000_000.0;
    let mut g = Game::in_biome(77, b, biome);
    g.player.damage = 0.0;
    g.player.max_hp = 1_000_000.0;
    g.player.hp = g.player.max_hp;
    g.tick(V2::ZERO);
    g.enemies.clear();
    g
}
fn at(g: &mut Game, t: f32) {
    g.ticks = (t / DT).round() as u64;
    g.elapsed = g.ticks as f32 * DT;
}
fn tick_cleanup(g: &mut Game) {
    g.ticks = (g.ticks / director::CLEANUP_TICKS + 1) * director::CLEANUP_TICKS - 1;
    g.tick(V2::ZERO);
}
#[test]
fn five_acts_have_explicit_increasing_budgets() {
    let mut last = (0, 0);
    for act in 0..5 {
        let p = director::pressure(act as f32 * 60.0, 0.85, 900);
        assert_eq!(p.act, act);
        assert!(p.floor > last.0 && p.ceiling > last.1);
        assert!(p.floor < p.ceiling && p.ceiling < 900);
        last = (p.floor, p.ceiling);
    }
}
#[test]
fn easing_slows_refill_without_erasing_enemies() {
    let a = director::pressure(1.0, 0.85, 900);
    let b = director::pressure(15.0, 0.85, 900);
    assert!(!a.easing && b.easing);
    assert_eq!(b.floor, a.floor / 2);
    assert_eq!(b.ceiling, a.ceiling);
    assert_eq!(b.interval, a.interval * 2.0);
}
#[test]
fn deficit_never_causes_an_unbounded_spawn_burst() {
    for time in [0.0, 60.0, 120.0, 180.0, 240.0, 1e6] {
        let p = director::pressure(time, 0.85, 900);
        assert!(p.request(0, 0, 900) <= director::MAX_REFILL);
        assert_eq!(p.request(p.ceiling, p.ceiling, 900), 0);
        assert_eq!(p.request(0, 898, 900), 0);
    }
}
#[test]
fn tiny_caps_cannot_underflow_and_keep_priority_headroom() {
    for cap in 1..10 {
        let p = director::pressure(240.0, 0.85, cap);
        assert!(p.ceiling <= cap.saturating_sub(2));
        assert!(p.request(0, 0, cap) <= cap.saturating_sub(2));
    }
}
#[test]
fn invalid_or_late_times_have_finite_bounded_profiles() {
    for time in [f32::NAN, f32::INFINITY, -100.0, 99999.0] {
        let p = director::pressure(time, 0.85, 900);
        assert!(p.interval.is_finite() && p.interval > 0.0);
        assert!(p.act <= 4 && p.ceiling <= 190);
    }
}
#[test]
fn ordinary_population_does_not_fill_the_old_900_pool() {
    let mut balance = Balance::bundled().unwrap();
    balance.spawn_interval = 0.01;
    let mut g = Game::new(77, balance);
    g.player.damage = 0.0;
    g.player.hp = 1_000_000.0;
    g.player.max_hp = g.player.hp;
    for _ in 0..600 {
        g.tick(V2::ZERO);
    }
    assert!(g.enemies.len() <= 50);
    assert!(g.enemies.len() >= 8);
}
#[test]
fn events_are_five_scheduled_incursions_not_endless_catchup() {
    for b in Biome::ALL {
        for i in 0..5 {
            let e = Incursion::at(b, i).unwrap();
            assert_eq!(e.starts_at, 45.0 + i as f32 * 60.0);
            assert_eq!(e.total, 8 + i * 4);
            assert_eq!(e.total % 4, 0);
            assert!(e.side < 4);
        }
        assert!(Incursion::at(b, 5).is_none());
    }
}
#[test]
fn corridors_preserve_their_pressure_axes() {
    for i in 0..5 {
        assert!(Incursion::at(Biome::Crypt, i).unwrap().side < 2);
        assert!(Incursion::at(Biome::Storm, i).unwrap().side >= 2);
    }
}
#[test]
fn pincers_keep_two_other_sides_open_and_flanks_one_side() {
    for b in Biome::ALL {
        for i in 0..5 {
            let e = Incursion::at(b, i).unwrap();
            let sides: std::collections::HashSet<_> = (0..e.total).map(|n| e.side_for(n)).collect();
            assert_eq!(
                sides.len(),
                if e.formation == Formation::Flank {
                    1
                } else {
                    2
                }
            );
            if sides.len() == 2 {
                assert!(sides.contains(&(e.side ^ 1)));
            }
            assert!((0..e.total).all(|n| e.lane(n).abs() < 0.75));
        }
    }
}
#[test]
fn warnings_have_three_seconds_and_pause_with_simulation() {
    let mut g = quiet(Biome::Forest);
    at(&mut g, 42.0);
    let warning = g.incursion().unwrap();
    assert!((warning.1 - 3.0).abs() < 0.001);
    g.phase = Phase::Choosing;
    for _ in 0..120 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.incursion().unwrap(), warning);
    assert!((g.elapsed - 42.0).abs() < 0.0001);
    at(&mut g, 41.0);
    assert!(g.incursion().is_none());
    at(&mut g, 48.1);
    assert!(g.incursion().is_none());
    at(&mut g, 345.0);
    assert!(g.incursion().is_none());
}
#[test]
fn all_five_events_emit_exact_totals_once_in_four_bursts() {
    for i in 0..5 {
        let mut g = quiet(Biome::Forest);
        at(&mut g, 44.0 + i as f32 * 60.0);
        for _ in 0..150 {
            g.tick(V2::ZERO);
        }
        assert_eq!(g.metrics.event_spawns, (8 + i * 4) as u64, "event {i}");
        let before = g.metrics.event_spawns;
        for _ in 0..60 {
            g.tick(V2::ZERO);
        }
        assert_eq!(g.metrics.event_spawns, before);
    }
}
#[test]
fn event_and_ordinary_spawns_remain_outside_all_supported_views() {
    for b in Biome::ALL {
        for half in [
            V2::new(480.0, 270.0),
            V2::new(1066.0, 360.0),
            V2::new(640.0, 480.0),
        ] {
            let mut g = quiet(b);
            g.set_view_half(half);
            at(&mut g, 44.0);
            for _ in 0..105 {
                let old: std::collections::HashSet<_> = g.enemies.iter().map(|e| e.id).collect();
                g.tick(V2::ZERO);
                for e in &g.enemies {
                    if old.contains(&e.id) {
                        continue;
                    }
                    let d = e.prev - g.player.pos;
                    assert!(
                        d.x.abs() > half.x + e.radius || d.y.abs() > half.y + e.radius,
                        "{b:?}: {d:?}"
                    );
                    assert_ne!(
                        emberfield_sim::stage::region(
                            g.seed,
                            b,
                            (e.prev.x / emberfield_sim::stage::CELL).floor() as i32,
                            (e.prev.y / emberfield_sim::stage::CELL).floor() as i32
                        ),
                        emberfield_sim::stage::Region::Wall
                    );
                }
            }
        }
    }
}
#[test]
fn events_leave_boss_capacity_at_a_full_pool() {
    let mut g = quiet(Biome::Forest);
    g.balance.max_enemies = 3;
    g.balance.boss_at = 45.0;
    g.spawn_enemy(18, V2::new(100.0, 100.0));
    g.spawn_enemy(18, V2::new(200.0, 100.0));
    at(&mut g, 44.0);
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    assert!(g.enemies.iter().any(|e| e.kind == g.biome.boss()));
    assert!(g.enemies.len() <= 3);
}
#[test]
fn distant_ordinary_cull_is_not_a_death_or_reward() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(24, V2::new(20000.0, 20000.0)); // splitter must not split on a cull
    let before = (g.kills, g.xp, g.gems.len(), g.remains.len(), g.loot.len());
    tick_cleanup(&mut g);
    assert!(g.enemies.is_empty());
    assert_eq!(g.metrics.distant_culls, 1);
    assert_eq!(
        (g.kills, g.xp, g.gems.len(), g.remains.len(), g.loot.len()),
        before
    );
}
#[test]
fn culling_uses_both_axes_and_keeps_near_offscreen_enemies() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(18, V2::new(900.0, 0.0));
    g.spawn_enemy(18, V2::new(0.0, 20000.0));
    let id = g.enemies[0].id;
    tick_cleanup(&mut g);
    assert_eq!(g.enemies.len(), 1);
    assert_eq!(g.enemies[0].id, id);
}
#[test]
fn bosses_return_without_healing_new_ids_or_rewards() {
    for b in Biome::ALL {
        let mut g = quiet(b);
        g.spawn_enemy(b.boss(), V2::new(20000.0, -20000.0));
        let e = &mut g.enemies[0];
        e.hp = 123.0;
        e.windup = 0.5;
        e.dash_left = 1.0;
        e.attack_clock = -2.0;
        let id = e.id;
        let max = e.max_hp;
        tick_cleanup(&mut g);
        let e = &g.enemies[0];
        assert_eq!((e.id, e.hp, e.max_hp), (id, 123.0, max));
        assert_eq!(e.dash_left, 0.0);
        assert_eq!(e.windup, 0.0);
        assert!(e.attack_clock > 1.0);
        let d = e.prev - g.player.pos;
        assert!(d.x.abs() > g.view_half.x + e.radius || d.y.abs() > g.view_half.y + e.radius);
        assert!((e.pos - g.player.pos).length() < 5000.0);
        assert_eq!(g.metrics.priority_returns, 1);
        assert_eq!(g.metrics.distant_culls, 0);
        assert_eq!((g.kills, g.gems.len(), g.remains.len()), (0, 0, 0));
    }
}
#[test]
fn elites_return_with_chest_identity_and_damage_preserved() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(18, V2::new(-20000.0, 0.0));
    let e = &mut g.enemies[0];
    e.elite = true;
    e.hp = 7.0;
    let id = e.id;
    tick_cleanup(&mut g);
    assert_eq!(
        (g.enemies[0].id, g.enemies[0].hp, g.enemies[0].elite),
        (id, 7.0, true)
    );
    assert_eq!(g.metrics.priority_returns, 1);
}
#[test]
fn already_dead_far_enemies_still_leave_the_promised_remains() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(18, V2::new(20000.0, 0.0));
    g.enemies[0].hp = 0.0;
    tick_cleanup(&mut g);
    assert_eq!(g.metrics.distant_culls, 0);
    assert_eq!(g.kills, 1);
    assert!((3..=4).contains(&g.remains.len()));
}
#[test]
fn distance_recycling_works_at_negative_world_coordinates() {
    let mut g = quiet(Biome::Storm);
    g.player.pos = V2::new(-12000.0, -18000.0);
    g.player.prev = g.player.pos;
    g.spawn_enemy(18, V2::new(20000.0, 20000.0));
    g.spawn_enemy(g.biome.boss(), V2::ZERO);
    tick_cleanup(&mut g);
    assert_eq!(g.enemies.len(), 1);
    assert_eq!(g.metrics.distant_culls, 1);
    assert_eq!(g.metrics.priority_returns, 1);
}
#[test]
fn distant_cleanup_is_bounded_to_two_hz_not_every_tick() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(18, V2::new(20000.0, 0.0));
    g.tick(V2::ZERO);
    assert_eq!(g.enemies.len(), 1);
    tick_cleanup(&mut g);
    assert!(g.enemies.is_empty());
}
#[test]
fn forward_clock_jump_does_not_replay_all_missed_events() {
    let mut g = quiet(Biome::Forest);
    at(&mut g, 299.0);
    g.tick(V2::ZERO);
    assert_eq!(g.metrics.event_spawns, 0);
    assert!(g.enemies.len() <= 1); // at most the one due elite
}
#[test]
fn necromancer_summons_stop_at_ordinary_ceiling() {
    let mut g = quiet(Biome::Crypt);
    for i in 0..49 {
        g.spawn_enemy(9, V2::new(300.0, i as f32));
    }
    for e in &mut g.enemies {
        e.attack_clock = 0.0;
    }
    g.tick(V2::ZERO);
    assert_eq!(g.enemies.len(), 49); // all summoners are preparing, not instant-casting
    for _ in 0..28 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.enemies.len(), 50);
}
#[test]
fn identical_seed_and_script_repeat_the_entire_pressure_timeline() {
    let mut a = quiet(Biome::Storm);
    let mut b = quiet(Biome::Storm);
    at(&mut a, 41.0);
    at(&mut b, 41.0);
    for _ in 0..300 {
        a.tick(V2::new(1.0, 0.0));
        b.tick(V2::new(1.0, 0.0));
    }
    assert_eq!(a.metrics.event_spawns, b.metrics.event_spawns);
    assert_eq!(a.enemies.len(), b.enemies.len());
    for (a, b) in a.enemies.iter().zip(&b.enemies) {
        assert_eq!((a.id, a.kind, a.pos, a.hp), (b.id, b.kind, b.pos, b.hp));
    }
}

#[test]
fn failed_boss_spawn_is_retried_after_capacity_is_freed() {
    let mut g = quiet(Biome::Forest);
    g.balance.max_enemies = 2;
    // Fill the hard limit with priority actors; ordinary spawn API reserves one slot.
    g.spawn_enemy(16, V2::new(400.0, 300.0));
    g.spawn_enemy(17, V2::new(-400.0, 300.0));
    g.balance.boss_at = DT;
    g.tick(V2::ZERO);
    assert!(!g.enemies.iter().any(|e| e.kind == g.biome.boss()));
    g.enemies.pop();
    g.tick(V2::ZERO);
    assert!(g.enemies.iter().any(|e| e.kind == g.biome.boss()));
    let spawned = g.metrics.spawned;
    for _ in 0..5 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.metrics.spawned, spawned);
}
#[test]
fn distance_cleanup_does_not_erase_persistent_remains() {
    let mut g = quiet(Biome::Forest);
    g.spawn_enemy(18, V2::new(100.0, 0.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    let ids: Vec<_> = g.remains.iter().map(|r| r.id).collect();
    assert!((3..=4).contains(&ids.len()));
    g.spawn_enemy(18, V2::new(20000.0, 0.0));
    tick_cleanup(&mut g);
    assert_eq!(g.metrics.distant_culls, 1);
    assert_eq!(g.remains.iter().map(|r| r.id).collect::<Vec<_>>(), ids);
}
