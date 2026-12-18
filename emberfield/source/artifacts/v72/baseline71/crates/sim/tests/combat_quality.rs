//! Reproducible pre-fix regressions; no renderer or wall-clock dependence.
use emberfield_sim::{
    Balance, Bolt, DT, Game, Hazard, Phase, Upgrade, V2,
    arsenal::{Loot, LootKind},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g
}
#[test]
fn expired_hostile_projectile_cannot_hit() {
    let mut g = game();
    let p = g.player.pos;
    g.hazards.push(Hazard {
        id: 9000,
        pos: p,
        prev: p,
        velocity: V2::ZERO,
        damage: 20.0,
        ttl: 0.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(
        g.player.hp, g.player.max_hp,
        "expired projectile inflicted phantom damage"
    );
    assert!(g.hazards.is_empty());
}
#[test]
fn hostile_projectile_only_travels_its_remaining_lifetime() {
    let mut g = game();
    let p = g.player.pos - V2::new(60.0, 0.0);
    g.hazards.push(Hazard {
        id: 9000,
        pos: p,
        prev: p,
        velocity: V2::new(1800.0, 0.0),
        damage: 20.0,
        ttl: DT * 0.1,
    });
    g.tick(V2::ZERO);
    assert_eq!(
        g.player.hp, g.player.max_hp,
        "projectile hit beyond its lifetime-limited segment"
    );
}
#[test]
fn friendly_projectile_only_travels_its_remaining_lifetime() {
    let mut g = game();
    let p = g.player.pos;
    g.spawn_enemy(0, p + V2::new(100.0, 0.0));
    g.enemies[0].speed = 0.0;
    let hp = g.enemies[0].hp;
    g.bolts.push(Bolt {
        id: 9000,
        pos: p + V2::new(60.0, 0.0),
        prev: p + V2::new(60.0, 0.0),
        velocity: V2::new(1200.0, 0.0),
        damage: 1.0,
        ttl: DT * 0.1,
    });
    g.tick(V2::ZERO);
    assert_eq!(
        g.enemies[0].hp, hp,
        "bolt hit beyond the live part of its trajectory"
    );
}
#[test]
fn expired_friendly_projectile_cannot_hit() {
    let mut g = game();
    let p = g.player.pos;
    g.spawn_enemy(0, p + V2::new(100.0, 0.0));
    g.enemies[0].speed = 0.0;
    let hp = g.enemies[0].hp;
    let pos = g.enemies[0].pos;
    g.bolts.push(Bolt {
        id: 9000,
        pos,
        prev: pos,
        velocity: V2::ZERO,
        damage: 1.0,
        ttl: 0.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].hp, hp);
}
#[test]
fn chest_healing_preserves_a_flask_regardless_of_storage_order() {
    for reverse in [false, true] {
        let mut g = game();
        g.player.hp -= 10.0;
        let p = g.player.pos;
        g.loot = vec![
            Loot {
                id: 9000,
                pos: p,
                kind: LootKind::Heal,
            },
            Loot {
                id: 9001,
                pos: p,
                kind: LootKind::Chest,
            },
        ];
        if reverse {
            g.loot.reverse();
        }
        g.tick(V2::ZERO);
        assert_eq!(g.player.hp, g.player.max_hp);
        assert_eq!(
            g.loot.iter().filter(|l| l.kind == LootKind::Heal).count(),
            1,
            "flask wasted before automatic chest healing"
        );
        assert_eq!(g.treasures, 1);
    }
}
#[test]
fn exhausted_reroll_does_not_spend_charge_on_the_same_pool() {
    let mut g = game();
    g.player.shots = 1;
    g.phase = Phase::Choosing;
    g.choices = vec![Upgrade::Damage, Upgrade::Orbit, Upgrade::Nova];
    g.banned = Upgrade::ALL
        .into_iter()
        .filter(|u| !g.choices.contains(u))
        .collect();
    let charges = g.rerolls;
    let choices = g.choices.clone();
    assert!(!g.reroll(), "spent charge despite no alternative item");
    assert_eq!(g.rerolls, charges);
    assert_eq!(g.choices, choices);
}
#[test]
fn viable_reroll_always_changes_at_least_one_item_not_just_card_order() {
    for seed in 1..=64 {
        let mut b = Balance::bundled().unwrap();
        b.spawn_interval = 10000.0;
        let mut g = Game::new(seed, b);
        g.phase = Phase::Choosing;
        let old = vec![Upgrade::Damage, Upgrade::Orbit, Upgrade::Nova];
        g.choices = old.clone();
        let allowed = [
            Upgrade::Damage,
            Upgrade::Orbit,
            Upgrade::Nova,
            Upgrade::Frost,
        ];
        g.banned = Upgrade::ALL
            .into_iter()
            .filter(|u| !allowed.contains(u))
            .collect();
        assert!(g.reroll());
        assert!(
            g.choices.iter().any(|u| !old.contains(u)),
            "reroll seed{seed} returned same set"
        );
    }
}
#[test]
fn live_final_projectile_segment_can_still_hit_before_expiry() {
    let mut g = game();
    let p = g.player.pos - V2::new(20.0, 0.0);
    g.hazards.push(Hazard {
        id: 9000,
        pos: p,
        prev: p,
        velocity: V2::new(1800.0, 0.0),
        damage: 20.0,
        ttl: DT * 0.2,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp - 20.0);
    assert!(g.hazards.is_empty());
}
#[test]
fn frozen_hostile_projectiles_do_not_age_or_move_but_expired_ones_are_removed() {
    let mut g = game();
    g.time_stop = 4.0;
    let p = g.player.pos;
    for (id, ttl) in [(9000, 1.0), (9001, 0.0)] {
        g.hazards.push(Hazard {
            id,
            pos: p,
            prev: p,
            velocity: V2::new(1800.0, 0.0),
            damage: 20.0,
            ttl,
        });
    }
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
    assert_eq!(g.hazards[0].ttl, 1.0);
    assert_eq!(g.hazards[0].pos, p);
}
#[test]
fn chest_healing_then_flasks_spends_only_remaining_deficit() {
    let mut g = game();
    g.player.hp = g.player.max_hp - 46.0;
    let p = g.player.pos;
    for id in 9000..9003 {
        g.loot.push(Loot {
            id,
            pos: p,
            kind: LootKind::Heal,
        });
    }
    g.loot.push(Loot {
        id: 9003,
        pos: p,
        kind: LootKind::Chest,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(
        g.loot.iter().filter(|l| l.kind == LootKind::Heal).count(),
        1
    );
}
#[test]
fn meaningful_reroll_preserves_even_level_owned_option_and_unique_choices() {
    for seed in 1..=96 {
        let mut g = Game::new(seed, Balance::bundled().unwrap());
        g.level = 2;
        g.phase = Phase::Choosing;
        g.choices = vec![Upgrade::Multishot, Upgrade::Orbit, Upgrade::Nova];
        g.banned = Upgrade::ALL
            .into_iter()
            .filter(|u| {
                ![
                    Upgrade::Multishot,
                    Upgrade::Orbit,
                    Upgrade::Nova,
                    Upgrade::Frost,
                ]
                .contains(u)
            })
            .collect();
        let ticks = g.ticks;
        assert!(g.can_reroll());
        assert!(g.reroll());
        assert_eq!(g.ticks, ticks);
        assert!(g.choices.iter().any(|u| g.upgrade_rank(*u) > 0));
        let unique: std::collections::BTreeSet<_> =
            g.choices.iter().map(|u| format!("{u:?}")).collect();
        assert_eq!(unique.len(), g.choices.len());
        assert!(g.choices.contains(&Upgrade::Frost));
    }
}
