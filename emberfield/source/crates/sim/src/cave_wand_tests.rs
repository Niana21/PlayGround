const LEGACY: [Rune; 7] = [
    Rune::Spark,
    Rune::Ember,
    Rune::Bomb,
    Rune::Twin,
    Rune::Focus,
    Rune::Power,
    Rune::Haste,
];
use super::*;
fn wand(deck: [Rune; 3]) -> Wand {
    Wand {
        deck,
        ..Wand::starter(0)
    }
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0001, "{a} != {b}");
}
#[test]
fn sequential_deck_has_a_real_recharge() {
    let mut w = Wand::starter(0);
    for i in 0..3 {
        assert!(w.cast().is_some());
        assert_eq!(w.recharging(), i == 2);
        w.tick(0.14);
    }
    assert!(w.cast().is_none());
    w.tick(0.5);
    assert!(w.cast().is_some());
}
#[test]
fn modifier_chain_consumes_cards_and_mana() {
    let mut w = wand([Rune::Twin, Rune::Focus, Rune::Spark]);
    let c = w.cast().unwrap();
    assert_eq!(c.count, 1);
    near(c.projectiles[0].speed, 222.75);
    near(w.mana, 91.);
    assert!(w.recharging());
}
#[test]
fn empty_mana_discards_and_recharges_without_spending() {
    let mut w = wand([Rune::Twin, Rune::Spark, Rune::Bomb]);
    w.mana = 1.;
    let old = w.clone();
    assert!(w.cast().is_none());
    near(old.mana, w.mana);
    assert!(w.recharging());
    w.tick(1.);
    w.mana = 100.;
    assert_eq!(w.cast().unwrap().count, 2);
}
#[test]
fn all_modifiers_cannot_loop_or_create_shots() {
    let mut w = wand([Rune::Twin, Rune::Focus, Rune::Twin]);
    assert!(!w.editable_projectile());
    assert!(w.cast().is_none());
    assert!(w.wait() > 0.);
    near(w.mana, 90.);
}
#[test]
fn edit_never_refills_mana() {
    let mut w = Wand::starter(0);
    w.mana = 12.;
    assert!(w.edit(2, Rune::Bomb));
    near(w.mana, 12.);
    assert!(w.wait() > 0.);
    assert!(!w.edit(9, Rune::Bomb));
}
#[test]
fn nested_multicast_does_not_duplicate_a_physical_card() {
    let mut w = wand([Rune::Twin, Rune::Twin, Rune::Spark]);
    let c = w.cast().unwrap();
    assert_eq!(c.count, 1);
    near(c.cost, 11.);
    assert_eq!(c.reads, 3);
}
#[test]
fn regen_is_bounded() {
    let mut w = Wand::starter(2);
    w.tick(100.);
    near(w.mana, w.maximum);
}
#[test]
fn preview_does_not_modify_state() {
    let w = Wand::starter(1);
    let old = w.clone();
    near(w.next_cost().unwrap(), 10.);
    assert_eq!(old, w);
}
#[test]
fn preview_tracks_twin_focus_cost() {
    let w = wand([Rune::Twin, Rune::Focus, Rune::Bomb]);
    near(w.next_cost().unwrap(), 30.);
}
#[test]
fn preview_survives_wait_and_empty_mana() {
    let mut w = Wand::starter(2);
    w.mana = 0.;
    w.cast_wait = 4.;
    near(w.next_cost().unwrap(), 24.);
    assert!(w.cast().is_none());
}
#[test]
fn modifier_only_preview_is_none() {
    assert_eq!(wand([Rune::Twin; 3]).next_cost(), None);
}
#[test]
fn mixed_multicast_has_distinct_projectiles() {
    let mut w = wand([Rune::Twin, Rune::Spark, Rune::Ember]);
    let c = w.cast().unwrap();
    assert_eq!(c.count, 2);
    assert_eq!(c.projectiles[0].kind, 0);
    assert_eq!(c.projectiles[1].kind, 1);
    near(c.cost, 15.);
    near(c.projectiles[0].speed, 165.);
    near(c.projectiles[1].speed, 105.);
}
#[test]
fn focus_after_first_projectile_affects_whole_group() {
    let mut w = wand([Rune::Spark, Rune::Twin, Rune::Focus]);
    w.cast().unwrap();
    w.tick(1.);
    let c = w.cast().unwrap();
    assert!(c.wrapped);
    assert_eq!(&c.slots[..c.reads], &[1, 2, 0]);
    near(c.projectiles[0].speed, 222.75);
    near(c.spread, 0.035);
}
#[test]
fn focus_does_not_cross_separate_casts() {
    let mut w = wand([Rune::Focus, Rune::Spark, Rune::Ember]);
    let a = w.cast().unwrap();
    w.tick(1.);
    let b = w.cast().unwrap();
    near(a.projectiles[0].speed, 222.75);
    near(b.projectiles[0].speed, 105.);
}
#[test]
fn wrap_reads_only_prior_discard_not_current_block() {
    let mut w = wand([Rune::Spark, Rune::Twin, Rune::Ember]);
    w.cast().unwrap();
    w.tick(1.);
    let c = w.cast().unwrap();
    assert!(c.wrapped && c.ends_cycle);
    assert_eq!(c.count, 2);
    assert_eq!(&c.slots[..c.reads], &[1, 2, 0]);
    assert_eq!(c.projectiles[0].kind, 1);
    assert_eq!(c.projectiles[1].kind, 0);
    assert_eq!(w.cursor, 0);
}
#[test]
fn end_modifier_wraps_to_prior_projectile() {
    let mut w = wand([Rune::Spark, Rune::Ember, Rune::Focus]);
    w.cast();
    w.tick(1.);
    w.cast();
    w.tick(1.);
    let c = w.cast().unwrap();
    assert!(c.wrapped);
    assert_eq!(&c.slots[..c.reads], &[2, 0]);
    near(c.cost, 5.);
    near(c.projectiles[0].speed, 222.75);
}
#[test]
fn no_discard_means_no_wrap_or_phantom_projectile() {
    let mut w = wand([Rune::Twin, Rune::Focus, Rune::Spark]);
    let c = w.cast().unwrap();
    assert!(!c.wrapped);
    assert_eq!(c.count, 1);
}
#[test]
fn both_timers_run_in_parallel_not_sum() {
    let mut w = wand([Rune::Spark; 3]);
    w.cursor = 2;
    let c = w.cast().unwrap();
    near(w.wait(), 0.3);
    near(c.wait_after(), 0.3);
    w.tick(0.14);
    assert!(w.cast_wait <= 0.);
    assert!(w.recharging());
    w.tick(0.17);
    assert!(w.cast().is_some());
}
#[test]
fn cast_delay_can_outlast_recharge() {
    let mut w = Wand {
        delay: 0.8,
        recharge: 0.1,
        ..wand([Rune::Spark; 3])
    };
    w.cursor = 2;
    w.cast();
    w.tick(0.2);
    assert!(!w.recharging());
    assert!(w.cast().is_none());
    w.tick(0.61);
    assert!(w.cast().is_some());
}
#[test]
fn recharge_modifiers_accumulate_over_cycle() {
    let mut w = wand([Rune::Haste, Rune::Spark, Rune::Ember]);
    let a = w.cast().unwrap();
    assert!(!a.ends_cycle);
    near(w.cycle_recharge, -0.16);
    w.tick(1.);
    let b = w.cast().unwrap();
    near(b.recharge_time, 0.17);
    near(w.cycle_recharge, 0.);
}
#[test]
fn wrap_reapplies_prior_modifiers_and_charges_them_again() {
    let mut w = wand([Rune::Haste, Rune::Spark, Rune::Twin]);
    let a = w.cast().unwrap();
    near(a.cost, 8.);
    w.tick(1.);
    let b = w.cast().unwrap();
    assert!(b.wrapped);
    near(b.cost, 12.);
    near(b.recharge_time, MIN_WAIT);
}
#[test]
fn haste_trades_mana_for_tempo_not_free_projectiles() {
    let mut w = wand([Rune::Haste, Rune::Twin, Rune::Spark]);
    let c = w.cast().unwrap();
    near(c.cost, 12.);
    near(c.cast_delay, 0.07);
    near(c.recharge_time, 0.14);
    assert_eq!(c.count, 1);
}
#[test]
fn power_affects_damage_speed_and_timings() {
    let mut w = wand([Rune::Power, Rune::Twin, Rune::Bomb]);
    let c = w.cast().unwrap();
    near(c.cost, 35.);
    near(c.projectiles[0].damage, 38.);
    near(c.projectiles[0].speed, 56.);
    near(c.cast_delay, 0.34);
    near(c.recharge_time, 0.58);
}
#[test]
fn stacked_modifiers_are_charged_individually() {
    let mut w = wand([Rune::Power, Rune::Power, Rune::Spark]);
    let c = w.cast().unwrap();
    near(c.cost, 17.);
    near(c.projectiles[0].damage, 21.);
    near(c.projectiles[0].speed, 105.6);
}
#[test]
fn full_projectile_pool_does_not_commit_partial_multicast() {
    let mut w = wand([Rune::Twin, Rune::Spark, Rune::Bomb]);
    let before = w.clone();
    assert!(w.cast_with_capacity(1).is_none());
    assert_eq!(w, before);
    assert_eq!(w.cast_with_capacity(2).unwrap().count, 2);
}
#[test]
fn exact_mana_is_sufficient_no_epsilon_free_cast() {
    let mut w = wand([Rune::Spark; 3]);
    w.mana = 2.999;
    let p = w.preview_available();
    assert_eq!(p.count, 0);
    near(p.cost, 0.);
    assert!(w.cast().is_none());
    near(w.mana, 2.999);
    w.tick(1.);
    w.mana = 3.;
    w.cast().unwrap();
    near(w.mana, 0.);
}

#[test]
fn editing_cannot_shorten_pending_cast_or_recharge() {
    let mut w = Wand::starter(2);
    w.cast_wait = 2.;
    w.recharge_wait = 3.;
    w.cycle_recharge = 0.2;
    w.edit(0, Rune::Haste);
    near(w.cast_wait, 2.);
    near(w.recharge_wait, 3.);
    near(w.cycle_recharge, 0.);
    near(w.mana, 140.);
}
#[test]
fn invalid_edit_is_a_complete_noop() {
    let mut w = Wand::starter(2);
    let old = w.clone();
    assert!(!w.edit(usize::MAX, Rune::Haste));
    assert_eq!(w, old);
}
#[test]
fn invalid_dt_does_not_corrupt_timers_or_mana() {
    for dt in [f32::NAN, f32::INFINITY, -1., 0.] {
        let mut w = Wand::starter(2);
        let old = w.clone();
        w.tick(dt);
        assert_eq!(w, old);
    }
}
#[test]
fn modifiers_only_pay_and_apply_timing_without_banking() {
    let mut w = wand([Rune::Haste; 3]);
    assert!(w.cast().is_none());
    near(w.recharge_wait, MIN_WAIT);
    near(w.mana, 85.);
    near(w.cycle_recharge, 0.);
}
#[test]
fn rune_cycle_contains_every_rune_once() {
    let mut r = Rune::Spark;
    for want in Rune::ALL {
        assert_eq!(r, want);
        assert!(!r.hint().is_empty());
        r = r.next();
    }
    assert_eq!(r, Rune::Spark);
}
#[test]
fn oversized_cursor_recovers_without_indexing_panic() {
    let mut w = Wand::starter(0);
    w.cursor = usize::MAX;
    assert!(w.cast().is_none());
    assert_eq!(w.cursor, 0);
    w.tick(1.);
    assert!(w.cast().is_some());
}

// Independent allocating/recursive draw oracle: unlike production's pending
// counter, each card recursively resolves its own children from two queues.
fn oracle(deck: [Rune; 3], start: usize) -> (Vec<usize>, bool) {
    use std::collections::VecDeque;
    fn draw(
        deck: &[Rune; 3],
        queue: &mut VecDeque<usize>,
        discard: &mut VecDeque<usize>,
        read: &mut Vec<usize>,
        wrapped: &mut bool,
    ) {
        if queue.is_empty() && !discard.is_empty() {
            std::mem::swap(queue, discard);
            *wrapped = true;
        }
        let Some(i) = queue.pop_front() else { return };
        read.push(i);
        let children = match deck[i] {
            Rune::Twin => 2,
            r if !r.projectile() => 1,
            _ => 0,
        };
        for _ in 0..children {
            draw(deck, queue, discard, read, wrapped);
        }
    }
    let mut queue = (start..3).collect();
    let mut discard = (0..start).collect();
    let mut read = Vec::new();
    let mut wrapped = false;
    draw(&deck, &mut queue, &mut discard, &mut read, &mut wrapped);
    (read, wrapped)
}
#[test]
fn every_deck_and_cursor_agrees_with_independent_draw_oracle() {
    for a in LEGACY {
        for b in LEGACY {
            for c in LEGACY {
                for cursor in 0..3 {
                    let w = Wand {
                        cursor,
                        ..wand([a, b, c])
                    };
                    let p = w.preview();
                    let (slots, wrapped) = oracle(w.deck, cursor);
                    assert_eq!(&p.slots[..p.reads], slots, "{:?}/{cursor}", w.deck);
                    assert_eq!(p.wrapped, wrapped);
                    assert!(p.reads <= 3 && p.count <= 3);
                    let unique: std::collections::BTreeSet<_> = slots.iter().collect();
                    assert_eq!(unique.len(), slots.len());
                }
            }
        }
    }
}
#[test]
fn all_343_decks_preview_commit_and_capacity_are_consistent() {
    for a in LEGACY {
        for b in LEGACY {
            for c in LEGACY {
                for cursor in 0..3 {
                    let mut w = Wand {
                        cursor,
                        ..wand([a, b, c])
                    };
                    let p = w.preview();
                    let before = w.clone();
                    let receipt = w.cast();
                    if p.count > 0 {
                        assert_eq!(receipt, Some(p));
                        near(before.mana - w.mana, p.cost);
                        near(w.wait(), p.wait_after());
                        assert_eq!(w.cursor, p.next_cursor);
                        let mut poor = before.clone();
                        poor.mana = p.cost - 0.01;
                        let available = poor.preview_available();
                        let mana = poor.mana;
                        let r = poor.cast();
                        assert_eq!(r.is_some(), available.count > 0);
                        near(poor.mana, mana - available.cost);
                        let mut full = before.clone();
                        assert!(full.cast_with_capacity(p.count - 1).is_none());
                        assert_eq!(before, full);
                    } else {
                        assert!(receipt.is_none());
                        near(w.mana, before.mana - p.cost);
                        assert!(w.recharging());
                    }
                    assert_eq!(w.preview(), w.preview());
                    assert!(w.wait().is_finite());
                }
            }
        }
    }
}
#[test]
fn all_decks_remain_bounded_through_100_cycles() {
    for a in LEGACY {
        for b in LEGACY {
            for c in LEGACY {
                let mut w = wand([a, b, c]);
                for _ in 0..100 {
                    let mana = w.mana;
                    if let Some(p) = w.cast() {
                        assert!(p.count > 0 && p.count <= 3);
                        assert!(w.mana <= mana);
                    }
                    assert!(w.mana >= 0. && w.mana <= w.maximum);
                    assert!(w.cursor < 3);
                    w.tick(1.);
                }
            }
        }
    }
}

fn clear_cave() -> crate::cave::Cave {
    use crate::{
        V2,
        cave::{Cave, Field, Matter},
    };
    let mut c = Cave::new(41);
    c.field = Field::empty();
    // Isolated laboratory: do not retain plants from the generated surface.
    c.flora = Default::default();
    c.field.rect(4, 159, 880, 4, Matter::Bedrock);
    c.pos = V2::new(100., 150.);
    c.vel = V2::ZERO;
    c.foes.clear();
    c.offers.clear();
    c.world.caches.clear();
    c
}
#[test]
fn cave_spawns_mixed_projectiles_with_their_own_damage_and_velocity() {
    use crate::{V2, cave::Controls};
    let mut c = clear_cave();
    c.wands[0].deck = [Rune::Twin, Rune::Spark, Rune::Ember];
    c.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    assert_eq!(c.shots.len(), 2);
    assert_eq!(c.shots[0].kind, 0);
    assert_eq!(c.shots[1].kind, 1);
    near(c.shots[0].damage, 9.);
    near(c.shots[1].damage, 7.);
    near(c.shots[0].vel.length(), 165.);
    near(c.shots[1].vel.length(), 105.);
    near(c.wands[0].mana, 85.);
}
#[test]
fn cave_wrap_can_deliver_bomb_and_spark_without_cloning_bomb() {
    use crate::{V2, cave::Controls};
    let mut c = clear_cave();
    c.wands[0].deck = [Rune::Spark, Rune::Twin, Rune::Bomb];
    c.wands[0].cursor = 1;
    c.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    assert_eq!(c.shots.len(), 2);
    assert_eq!(c.shots[0].kind, 2);
    assert_eq!(c.shots[1].kind, 0);
    assert!(c.shots[0].life > 1.4 && c.shots[0].life < 1.45);
    near(c.wands[0].mana, 69.);
    assert_eq!(c.wands[0].cursor, 0);
}
#[test]
fn cave_wand_switch_keeps_cursor_timers_and_independent_mana() {
    use crate::cave::Controls;
    let mut c = clear_cave();
    c.wands[0].cursor = 1;
    c.wands[0].cast_wait = 2.;
    c.wands[0].recharge_wait = 3.;
    c.wands[0].mana = 10.;
    c.wands[1].mana = 60.;
    c.step(Controls {
        wand: 1,
        ..Default::default()
    });
    c.step(Controls {
        wand: 0,
        fire: true,
        ..Default::default()
    });
    assert_eq!(c.wands[0].cursor, 1);
    near(c.wands[0].cast_wait, 2. - 2. / 30.);
    near(c.wands[0].recharge_wait, 3. - 2. / 30.);
    assert!(c.shots.is_empty());
    assert!(c.wands[0].mana < 12. && c.wands[1].mana > 60.);
}
#[test]
fn cave_pool_saturation_does_not_charge_or_advance_pending_group() {
    use crate::{
        V2,
        cave::{Controls, SHOT_CAP, Shot},
    };
    let mut c = clear_cave();
    c.wands[0].deck = [Rune::Twin, Rune::Spark, Rune::Ember];
    c.shots = vec![
        Shot {
            pos: V2::new(300., 100.),
            vel: V2::ZERO,
            life: 1.,
            kind: 0,
            hostile: false,
            damage: 9.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        };
        SHOT_CAP - 1
    ];
    c.step(Controls {
        fire: true,
        ..Default::default()
    });
    assert_eq!(c.shots.len(), SHOT_CAP - 1);
    near(c.wands[0].mana, 100.);
    assert_eq!(c.wands[0].cursor, 0);
    near(c.wands[0].wait(), 0.);
}
#[test]
fn cave_low_mana_multicast_spawns_only_affordable_spark() {
    use crate::cave::Controls;
    let mut c = clear_cave();
    c.wands[0].deck = [Rune::Twin, Rune::Spark, Rune::Bomb];
    c.wands[0].mana = 10.;
    c.wands[0].regen = 0.;
    c.step(Controls {
        fire: true,
        ..Default::default()
    });
    assert_eq!(c.shots.len(), 1);
    assert_eq!(c.shots[0].kind, 0);
    assert_eq!(c.wands[0].cursor, 0);
    near(c.wands[0].mana, 3.);
}
