use emberfield_sim::{
    Balance, Game, Hazard, Phase, V2,
    arsenal::{Loot, LootKind},
};
fn game() -> Game {
    Game::new(505, Balance::bundled().unwrap())
}
fn enemy(g: &mut Game, p: V2) {
    g.spawn_enemy(2, p);
    let e = g.enemies.last_mut().unwrap();
    e.hp = 10000.0;
    e.max_hp = 10000.0;
}
fn loot(g: &mut Game, kind: LootKind) {
    g.loot.push(Loot {
        id: 9999,
        pos: g.player.pos,
        kind,
    });
}
fn steps(g: &mut Game, n: usize) {
    for _ in 0..n {
        while g.phase == Phase::Choosing {
            g.choose(0);
        }
        g.tick(V2::ZERO);
    }
}
#[test]
fn frost_evolution_requires_current_recipe_and_a_new_chest() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    assert!(g.evolution_ready(emberfield_sim::builds::Evolution::Winter));
    assert!(!g.frost_evolved());
    g.player.frost = 4;
    assert!(!g.evolution_ready(emberfield_sim::builds::Evolution::Winter));
    g.player.frost = 5;
    g.player.regen = 0.4;
    assert!(!g.evolution_ready(emberfield_sim::builds::Evolution::Winter));
    g.player.regen = 0.5;
    loot(&mut g, LootKind::Chest);
    g.tick(V2::ZERO);
    assert!(g.frost_evolved());
}
#[test]
fn inferno_requires_current_recipe_and_a_new_chest() {
    let mut g = game();
    g.player.flame = 5;
    g.player.critical = 0.15;
    assert!(g.evolution_ready(emberfield_sim::builds::Evolution::Inferno));
    assert!(!g.flame_evolved());
    g.player.critical = 0.1;
    assert!(!g.evolution_ready(emberfield_sim::builds::Evolution::Inferno));
    g.player.critical = 0.15;
    g.player.flame = 4;
    assert!(!g.evolution_ready(emberfield_sim::builds::Evolution::Inferno));
    g.player.flame = 5;
    loot(&mut g, LootKind::Chest);
    g.tick(V2::ZERO);
    assert!(g.flame_evolved());
}
#[test]
fn collecting_chests_evolves_one_weapon_at_a_time() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    g.player.flame = 5;
    g.player.critical = 0.15;
    loot(&mut g, LootKind::Chest);
    g.tick(V2::ZERO);
    assert!(g.frost_evolved());
    assert!(!g.flame_evolved());
    loot(&mut g, LootKind::Chest);
    g.tick(V2::ZERO);
    assert!(g.flame_evolved());
}
#[test]
fn eternal_winter_heals_only_when_it_hits() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    g.evolutions[2] = true;
    g.player.hp = 40.0;
    enemy(&mut g, V2::new(100.0, 0.0));
    steps(&mut g, 31);
    assert!(g.player.hp > 42.0);
    assert!(g.enemies[0].chill > 2.5);
}
#[test]
fn winter_does_not_heal_two_hp_without_a_target() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    g.evolutions[2] = true;
    g.player.hp = 40.0;
    steps(&mut g, 31);
    assert!(g.player.hp < 41.0);
}
#[test]
fn winter_has_larger_hit_radius() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    g.evolutions[2] = true;
    enemy(&mut g, V2::new(215.0, 0.0));
    steps(&mut g, 31);
    assert!(g.enemies[0].chill > 0.0);
}
#[test]
fn winter_healing_caps_at_max_hp() {
    let mut g = game();
    g.player.frost = 5;
    g.player.regen = 0.5;
    g.evolutions[2] = true;
    enemy(&mut g, V2::new(100.0, 0.0));
    steps(&mut g, 31);
    assert_eq!(g.player.hp, g.player.max_hp);
}
#[test]
fn inferno_zones_have_larger_radius_and_damage() {
    let mut a = game();
    let mut b = game();
    for g in [&mut a, &mut b] {
        g.player.flame = 5;
        g.player.critical = 0.15;
        enemy(g, V2::new(200.0, 0.0));
    }
    a.evolutions[3] = true;
    steps(&mut a, 31);
    steps(&mut b, 31);
    assert!(a.zones[0].radius > b.zones[0].radius);
    assert!(a.zones[0].damage > b.zones[0].damage);
    assert_eq!(a.flame_duration(), 4.0);
    assert_eq!(b.flame_duration(), 2.6);
}
#[test]
fn hourglass_is_consumed_and_stops_time_for_four_seconds() {
    let mut g = game();
    loot(&mut g, LootKind::Hourglass);
    g.tick(V2::ZERO);
    assert_eq!(g.time_stop, 4.0);
    assert!(g.loot.is_empty());
}
#[test]
fn hourglass_stops_enemy_movement_and_windup() {
    let mut g = game();
    enemy(&mut g, V2::new(280.0, 0.0));
    loot(&mut g, LootKind::Hourglass);
    g.tick(V2::ZERO);
    let p = g.enemies[0].pos;
    let clock = g.enemies[0].attack_clock;
    steps(&mut g, 30);
    assert_eq!(g.enemies[0].pos, p);
    assert_eq!(g.enemies[0].attack_clock, clock);
}
#[test]
fn hourglass_stops_hostile_but_not_player_projectiles() {
    let mut g = game();
    enemy(&mut g, V2::new(200.0, 0.0));
    loot(&mut g, LootKind::Hourglass);
    g.tick(V2::ZERO);
    g.hazards.push(Hazard {
        id: 900,
        pos: V2::new(400.0, 0.0),
        prev: V2::new(400.0, 0.0),
        velocity: V2::new(-100.0, 0.0),
        damage: 8.0,
        ttl: 5.0,
    });
    let hp = g.enemies[0].hp;
    steps(&mut g, 90);
    assert_eq!(g.hazards[0].pos, V2::new(400.0, 0.0));
    assert_eq!(g.hazards[0].ttl, 5.0);
    assert!(g.enemies[0].hp < hp);
}
#[test]
fn time_stop_expires_and_enemy_moves_again() {
    let mut g = game();
    enemy(&mut g, V2::new(280.0, 0.0));
    loot(&mut g, LootKind::Hourglass);
    g.tick(V2::ZERO);
    let p = g.enemies[0].pos;
    steps(&mut g, 125);
    assert_eq!(g.time_stop, 0.0);
    assert_ne!(g.enemies[0].pos, p);
}
#[test]
fn choosing_freezes_time_stop_and_bomb_visual() {
    let mut g = game();
    g.time_stop = 4.0;
    g.bomb_pulse = 0.45;
    g.phase = Phase::Choosing;
    g.tick(V2::ZERO);
    assert_eq!(g.time_stop, 4.0);
    assert_eq!(g.bomb_pulse, 0.45);
}
#[test]
fn hourglasses_refresh_instead_of_stacking_duration() {
    let mut g = game();
    g.time_stop = 2.0;
    loot(&mut g, LootKind::Hourglass);
    g.tick(V2::ZERO);
    assert_eq!(g.time_stop, 4.0);
}
#[test]
fn bomb_damages_nearby_enemies_but_not_distant_ones() {
    let mut g = game();
    enemy(&mut g, V2::new(200.0, 0.0));
    enemy(&mut g, V2::new(800.0, 0.0));
    loot(&mut g, LootKind::Bomb);
    g.tick(V2::ZERO);
    assert!((g.enemies[0].hp - 9820.0).abs() < 0.01);
    assert_eq!(g.enemies[1].hp, 10000.0);
    assert!(g.bomb_pulse > 0.0);
}
#[test]
fn bomb_clears_only_nearby_hostile_projectiles() {
    let mut g = game();
    for (id, x) in [(700, 200.0), (701, 800.0)] {
        g.hazards.push(Hazard {
            id,
            pos: V2::new(x, 0.0),
            prev: V2::new(x, 0.0),
            velocity: V2::ZERO,
            damage: 1.0,
            ttl: 5.0,
        });
    }
    loot(&mut g, LootKind::Bomb);
    g.tick(V2::ZERO);
    assert_eq!(g.hazards.len(), 1);
    assert_eq!(g.hazards[0].id, 701);
}
#[test]
fn rare_pickups_drop_on_designated_kills() {
    for (count, kind) in [(112, LootKind::Hourglass), (156, LootKind::Bomb)] {
        let mut g = game();
        g.kills = count;
        g.spawn_enemy(0, V2::new(200.0, 0.0));
        g.enemies[0].hp = 0.0;
        g.tick(V2::ZERO);
        assert!(g.loot.iter().any(|l| l.kind == kind));
    }
}
#[test]
fn new_drop_effects_are_not_applied_at_a_distance() {
    let mut g = game();
    g.loot.push(Loot {
        id: 999,
        pos: V2::new(200.0, 0.0),
        kind: LootKind::Hourglass,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.time_stop, 0.0);
    assert_eq!(g.loot.len(), 1);
}

#[test]
fn frozen_enemy_contact_is_harmless() {
    let mut g = game();
    enemy(&mut g, V2::ZERO);
    g.time_stop = 4.0;
    g.player.invuln = 0.0;
    let hp = g.player.hp;
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, hp);
}

#[test]
fn floor_loot_cannot_resurrect_a_dead_player() {
    let mut g = game();
    g.player.hp = 0.0;
    loot(&mut g, LootKind::Heal);
    g.tick(V2::ZERO);
    assert_eq!(g.phase, Phase::Lost);
    assert_eq!(g.player.hp, 0.0);
}

#[test]
fn bomb_does_not_instantly_delete_a_healthy_boss() {
    let mut g = game();
    g.spawn_enemy(3, V2::new(200.0, 0.0));
    let id = g.enemies[0].id;
    g.enemies[0].hp = 2000.0;
    g.enemies[0].max_hp = 2000.0;
    loot(&mut g, LootKind::Bomb);
    g.tick(V2::ZERO);
    let boss = g.enemies.iter().find(|e| e.id == id).unwrap();
    assert!((boss.hp - 1820.0).abs() < 0.01);
    assert_eq!(g.kills, 0);
}

#[test]
fn bomb_uses_shared_critical_and_sentinel_armor_rules() {
    let mut g = game();
    g.player.critical = 1.0;
    g.spawn_enemy(10, V2::new(200.0, 0.0));
    g.enemies[0].hp = 2000.0;
    let id = g.enemies[0].id;
    loot(&mut g, LootKind::Bomb);
    g.tick(V2::ZERO);
    let sentinel = g.enemies.iter().find(|e| e.id == id).unwrap();
    assert!((sentinel.hp - (2000.0 - 180.0 * 1.7 * 0.55)).abs() < 0.01);
    assert_eq!(g.metrics.critical_hits, 1);
}

#[test]
fn bomb_deaths_award_kills_and_gems_once_in_the_pickup_tick() {
    let mut g = game();
    g.spawn_enemy(0, V2::new(200.0, 0.0));
    g.enemies[0].hp = 100.0;
    let id = g.enemies[0].id;
    loot(&mut g, LootKind::Bomb);
    g.tick(V2::ZERO);
    assert!(!g.enemies.iter().any(|e| e.id == id));
    assert_eq!(g.kills, 1);
    assert_eq!(g.gems.len(), 1);
    g.tick(V2::ZERO);
    assert_eq!(g.kills, 1);
    assert_eq!(g.gems.len(), 1);
}
