//! Prepared full fixed-tick damage scenes, not render/FPS tests.
use emberfield_sim::{Balance, DamageNumber, Game, Hazard, V2};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.max_enemies = 1;
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.regen = 0.0;
    g
}
fn fill(g: &mut Game, critical: bool, player: bool) {
    for n in 0..96 {
        g.numbers.push(DamageNumber {
            id: 90000 + n,
            pos: g.player.pos,
            amount: 4.0,
            age: n as f32 * 0.004,
            critical,
            player,
        });
    }
}
fn hit(g: &mut Game) {
    g.hazards.push(Hazard {
        id: 80000,
        pos: g.player.pos,
        prev: g.player.pos,
        velocity: V2::ZERO,
        damage: 20.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
}
#[test]
fn player_hit_is_not_silenced_by_96_enemy_damage_events() {
    for critical in [false, true] {
        let mut g = game();
        fill(&mut g, critical, false);
        hit(&mut g);
        assert_eq!(g.player.hp, g.player.max_hp - 20.0);
        assert_eq!(g.numbers.len(), 96);
        let n = g
            .numbers
            .iter()
            .find(|n| n.player)
            .expect("real HP loss needs a visible event even at capacity");
        assert_eq!(n.amount, 20.0);
        assert_eq!(n.age, 0.0);
        assert!(!n.critical);
    }
}
#[test]
fn oldest_ordinary_event_is_replaced_before_critical_or_player_events() {
    let mut g = game();
    fill(&mut g, false, false);
    g.numbers[95].critical = true;
    g.numbers[94].player = true;
    hit(&mut g);
    assert!(g.numbers.iter().any(|n| n.id == 90095));
    assert!(g.numbers.iter().any(|n| n.id == 90094));
    assert!(!g.numbers.iter().any(|n| n.id == 90093));
    assert_eq!(g.numbers.iter().filter(|n| n.player).count(), 2);
}
#[test]
fn saturated_player_events_still_keep_the_latest_hit_without_growing() {
    let mut g = game();
    fill(&mut g, false, true);
    hit(&mut g);
    assert_eq!(g.numbers.len(), 96);
    assert!(!g.numbers.iter().any(|n| n.id == 90095));
    assert_eq!(g.numbers.last().unwrap().amount, 20.0);
    assert_eq!(g.numbers.last().unwrap().age, 0.0);
}

#[test]
fn safe_dash_grants_immunity_but_never_starts_a_hurt_clip() {
    let mut g = game();
    assert!(g.dash());
    hit(&mut g);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert!(g.player.invuln > 0.0);
    assert_eq!(g.player.hurt_left, 0.0);
    assert!(!g.numbers.iter().any(|n| n.player));
}
#[test]
fn real_hit_starts_one_short_clip_that_does_not_repeat_during_immunity() {
    let mut g = game();
    hit(&mut g);
    assert_eq!(g.player.hurt_left, 0.24);
    let hp = g.player.hp;
    for _ in 0..8 {
        hit(&mut g);
        assert_eq!(g.player.hp, hp);
    }
    assert_eq!(g.player.hurt_left, 0.0);
    assert!(g.player.invuln > 0.0);
    assert_eq!(g.numbers.iter().filter(|n| n.player).count(), 1);
}
#[test]
fn choosing_freezes_the_hit_clip_and_does_not_create_events() {
    let mut g = game();
    hit(&mut g);
    g.phase = emberfield_sim::Phase::Choosing;
    for _ in 0..50 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.player.hurt_left, 0.24);
    assert_eq!(g.numbers.len(), 1);
    assert_eq!(g.numbers[0].age, 0.0);
}
#[test]
fn no_damage_or_dead_player_cannot_start_a_hurt_clip() {
    for hp in [0.0, 100.0] {
        let mut g = game();
        g.player.hp = hp;
        g.hazards.push(Hazard {
            id: 80000,
            pos: g.player.pos,
            prev: g.player.pos,
            velocity: V2::ZERO,
            damage: 0.0,
            ttl: 1.0,
        });
        g.tick(V2::ZERO);
        assert_eq!(g.player.hurt_left, 0.0);
        assert!(!g.numbers.iter().any(|n| n.player));
    }
}
#[test]
fn renewed_damage_after_iframes_starts_a_fresh_clip_and_keeps_capacity() {
    let mut g = game();
    fill(&mut g, false, false);
    hit(&mut g);
    for _ in 0..20 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.player.hurt_left, 0.0);
    assert_eq!(g.player.invuln, 0.0);
    hit(&mut g);
    assert_eq!(g.player.hurt_left, 0.24);
    assert!(g.numbers.len() <= 96);
    assert_eq!(g.player.hp, g.player.max_hp - 40.0);
}
#[test]
fn eviction_ties_use_id_not_vector_order() {
    for reverse in [false, true] {
        let mut g = game();
        fill(&mut g, false, false);
        for n in &mut g.numbers {
            n.age = 0.1;
        }
        if reverse {
            g.numbers.reverse();
        }
        hit(&mut g);
        assert!(!g.numbers.iter().any(|n| n.id == 90000));
        assert!(g.numbers.last().unwrap().player);
    }
}
#[test]
fn ordinary_hits_below_capacity_preserve_all_existing_events_and_order() {
    let mut g = game();
    fill(&mut g, false, false);
    g.numbers.truncate(80);
    let ids: Vec<_> = g.numbers.iter().map(|n| n.id).collect();
    hit(&mut g);
    assert_eq!(g.numbers.len(), 81);
    assert_eq!(
        g.numbers[..80].iter().map(|n| n.id).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(g.numbers.last().unwrap().amount, 20.0);
}
#[test]
fn saturated_hits_keep_a_fixed_buffer_across_512_damage_cycles() {
    let mut g = game();
    fill(&mut g, false, false);
    let capacity = g.numbers.capacity();
    let ptr = g.numbers.as_ptr();
    for _ in 0..512 {
        g.player.hp = g.player.max_hp;
        g.player.invuln = 0.0;
        for n in &mut g.numbers {
            n.age = 0.0;
        }
        hit(&mut g);
        assert_eq!(g.numbers.len(), 96);
        assert_eq!(g.numbers.capacity(), capacity);
        assert_eq!(g.numbers.as_ptr(), ptr);
        assert!(g.numbers.last().unwrap().player);
        let mut ids: Vec<_> = g.numbers.iter().map(|n| n.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 96);
    }
}
#[test]
fn contact_and_projectile_hits_report_actual_post_armor_damage_in_all_districts() {
    use emberfield_sim::world::Biome;
    let mut cases = 0;
    for biome in Biome::ALL {
        for seed in [1, 42, 981, u64::MAX] {
            for contact in [false, true] {
                let mut b = Balance::bundled().unwrap();
                b.max_enemies = 2;
                b.spawn_interval = 10000.0;
                b.boss_at = 10000.0;
                let mut g = Game::in_biome(seed, b, biome);
                g.player.shots = 0;
                g.player.regen = 0.0;
                g.tick(V2::ZERO);
                g.enemies.clear();
                g.hazards.clear();
                g.numbers.clear();
                g.player.invuln = 0.0;
                g.player.hurt_left = 0.0;
                g.player.hp = g.player.max_hp;
                g.player.armor = 7.0;
                fill(&mut g, true, false);
                if contact {
                    g.spawn_enemy(0, g.player.pos);
                    let p = g.player.pos;
                    let e = &mut g.enemies[0];
                    e.pos = p;
                    e.prev = p;
                    e.speed = 0.0;
                    e.damage = 20.0;
                    g.tick(V2::ZERO);
                } else {
                    hit(&mut g);
                }
                assert_eq!(
                    g.player.hp,
                    g.player.max_hp - 13.0,
                    "{biome:?}/{seed}/{contact}"
                );
                assert_eq!(g.player.hurt_left, 0.24);
                assert_eq!(g.numbers.len(), 96);
                let n = g.numbers.last().unwrap();
                assert!(n.player);
                assert_eq!(n.amount, 13.0);
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 64);
}

#[test]
fn real_nova_crowd_fills_feedback_then_actual_player_hit_remains_visible() {
    let mut g = game();
    // The nova's real initial cooldown must elapse before the crowd arrives.
    for _ in 0..91 {
        g.tick(V2::ZERO);
    }
    g.balance.max_enemies = 300;
    g.enemies.clear();
    g.numbers.clear();
    for n in 0..200 {
        let a = n as f32 * 2.39996;
        let p = g.player.pos + V2::new(a.cos(), a.sin()) * 72.0;
        g.spawn_enemy(0, p);
        let e = g.enemies.last_mut().unwrap();
        e.pos = p;
        e.prev = p;
        e.speed = 0.0;
        e.hp = 10000.0;
        e.max_hp = 10000.0;
    }
    g.player.nova = 5;
    let hp = g.player.hp;
    hit(&mut g);
    assert!(
        g.combat_stats.sources[emberfield_sim::combat_stats::DamageSource::Nova.index()].hits
            >= 100
    );
    assert!(g.player.hp < hp);
    assert_eq!(g.numbers.len(), 96);
    assert_eq!(g.numbers.iter().filter(|n| n.player).count(), 1);
    assert!(g.numbers.last().unwrap().player);
    assert_eq!(g.player.hurt_left, 0.24);
}
