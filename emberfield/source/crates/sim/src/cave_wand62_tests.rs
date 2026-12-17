use super::*;
#[path = "cave_wand62_oracle.rs"]
mod oracle;
fn w(deck: [Rune; 3], mana: f32) -> Wand {
    Wand {
        deck,
        mana,
        ..Wand::starter(0)
    }
}
#[test]
fn costly_modifier_skips_and_basic_shot_survives() {
    let mut w = w([Rune::Power, Rune::Spark, Rune::Ember], 3.);
    let p = w.cast().unwrap();
    assert_eq!(p.count, 1);
    assert_eq!(p.projectiles[0].damage, 9.);
    assert_eq!(&p.skipped[..p.reads], &[true, false]);
    assert_eq!(w.mana, 0.);
    assert_eq!(w.cursor, 2);
}
#[test]
fn affordable_modifier_can_spend_mana_without_a_projectile() {
    let mut w = w([Rune::Power, Rune::Spark, Rune::Ember], 7.);
    let p = w.preview_available();
    assert_eq!(p.count, 0);
    assert_eq!(p.cost, 7.);
    assert!(w.cast().is_none());
    assert_eq!(w.mana, 0.);
    assert!(w.recharging());
}
#[test]
fn partial_multicast_keeps_affordable_shot_not_expensive_bomb() {
    let mut w = w([Rune::Twin, Rune::Spark, Rune::Bomb], 7.);
    let p = w.cast().unwrap();
    assert_eq!(p.count, 1);
    assert_eq!(p.cost, 7.);
    assert_eq!(p.projectiles[0].kind, 0);
    assert!(p.skipped[2]);
}
#[test]
fn unaffordable_multicast_does_not_draw_two() {
    let mut w = w([Rune::Twin, Rune::Spark, Rune::Spark], 3.);
    let p = w.cast().unwrap();
    assert_eq!(p.count, 1);
    assert_eq!(w.cursor, 2);
    assert_eq!(p.cost, 3.);
}
#[test]
fn mana_skip_retry_cannot_wrap_prior_projectile() {
    let mut w = w([Rune::Spark, Rune::Ember, Rune::Power], 3.);
    w.cursor = 2;
    let p = w.preview_available();
    assert_eq!(p.count, 0);
    assert!(!p.wrapped);
    assert_eq!(&p.slots[..p.reads], &[2]);
    assert!(w.cast().is_none());
    assert_eq!(w.mana, 3.);
    assert!(w.recharging());
}
#[test]
fn multicast_sibling_can_wrap_after_failed_retry_at_end() {
    let mut w = w([Rune::Spark, Rune::Twin, Rune::Bomb], 7.);
    w.cursor = 1;
    let p = w.cast().unwrap();
    assert!(p.wrapped);
    assert_eq!(&p.slots[..p.reads], &[1, 2, 0]);
    assert_eq!(p.count, 1);
    assert_eq!(p.cost, 7.);
}
#[test]
fn early_discard_is_visible_to_later_explicit_draw() {
    let w = w([Rune::Bomb, Rune::Twin, Rune::Focus], 6.);
    let p = w.preview_available();
    assert!(p.wrapped);
    assert_eq!(&p.slots[..p.reads], &[0, 1, 2, 0, 0]);
    assert_eq!(&p.skipped[..p.reads], &[true, false, false, true, true]);
    assert_eq!(p.accepted_mask, 6);
}
#[test]
fn repeated_skipped_cards_never_charge_or_enter_hand() {
    let p = w([Rune::Bomb, Rune::Twin, Rune::Power], 4.).preview_available();
    assert_eq!(p.accepted_mask, 2);
    assert_eq!(p.cost, 4.);
    assert!(p.reads > 3);
    assert_eq!(p.count, 0);
}
#[test]
fn rejected_focus_does_not_narrow_or_speed_the_group() {
    let p = w([Rune::Focus, Rune::Spark, Rune::Spark], 3.).preview_available();
    assert_eq!(p.projectiles[0].speed, 0.);
    let p = w([Rune::Power, Rune::Spark, Rune::Focus], 3.).preview_available();
    assert_eq!(p.spread, 0.13);
    assert_eq!(p.projectiles[0].speed, 165.);
}
#[test]
fn skipped_power_has_no_recharge_contribution() {
    let p = w([Rune::Power, Rune::Spark, Rune::Spark], 3.).preview_available();
    assert_eq!(p.cycle_delta, 0.);
    assert!((p.cast_delay - 0.13).abs() < 0.00001);
}
#[test]
fn empty_mana_cannot_create_free_modifier_reduction() {
    let mut w = w([Rune::Haste; 3], 0.);
    assert!(w.cast().is_none());
    assert_eq!(w.recharge_wait, 0.3);
    assert_eq!(w.cycle_recharge, 0.);
    assert_eq!(w.mana, 0.);
}
#[test]
fn zero_shot_paid_plan_is_not_refunded_by_api_none() {
    let mut w = w([Rune::Focus; 3], 6.);
    assert!(w.cast().is_none());
    assert_eq!(w.mana, 0.);
    assert!(w.wait() > 0.);
}
#[test]
fn saturated_pool_rolls_back_actual_affordable_plan() {
    let mut w = w([Rune::Twin, Rune::Spark, Rune::Bomb], 7.);
    let old = w.clone();
    assert!(w.cast_with_capacity(0).is_none());
    assert_eq!(w, old);
    assert_eq!(w.cast_with_capacity(1).unwrap().count, 1);
}
#[test]
fn pending_timers_prevent_even_paid_empty_attempt() {
    let mut w = w([Rune::Focus; 3], 6.);
    w.cast_wait = 0.2;
    let old = w.clone();
    assert!(w.cast().is_none());
    assert_eq!(w, old);
}
#[test]
fn invalid_mana_does_not_corrupt_or_advance() {
    for v in [f32::NAN, f32::INFINITY, -1.] {
        let mut w = w([Rune::Spark; 3], v);
        assert!(w.cast().is_none());
        assert_eq!(w.cursor, 0);
        assert_eq!(w.wait(), 0.);
    }
}
#[test]
fn exact_card_cost_boundaries_have_no_epsilon_subsidy() {
    for r in Rune::ALL.into_iter().filter(|r| r.mana_cost() > 0.) {
        let cost = r.mana_cost();
        let a = w([r, Rune::Spark, Rune::Spark], cost - 0.001).preview_available();
        assert!(a.skipped[0]);
        let b = w([r, Rune::Spark, Rune::Spark], cost).preview_available();
        assert!(!b.skipped[0]);
    }
}
#[test]
fn available_preview_is_pure_and_distinct_from_ideal() {
    let w = w([Rune::Power, Rune::Spark, Rune::Spark], 3.);
    let old = w.clone();
    assert_eq!(w.preview().cost, 10.);
    assert_eq!(w.preview_available().cost, 3.);
    assert_eq!(w, old);
}
#[test]
fn every_deck_cursor_and_half_mana_agrees_with_recursive_queue_oracle() {
    for a in Rune::ALL {
        for b in Rune::ALL {
            for c in Rune::ALL {
                for cursor in 0..3 {
                    for half in 0..=160 {
                        let w = Wand {
                            cursor,
                            ..w([a, b, c], half as f32 * 0.5)
                        };
                        let p = w.preview_available();
                        assert_eq!(
                            p,
                            oracle::evaluate(&w),
                            "{:?}cursor{cursor}mana{}",
                            w.deck,
                            w.mana
                        );
                        assert!(p.reads <= MAX_READS && p.count <= 3 && p.cost <= w.mana);
                    }
                }
            }
        }
    }
}
#[test]
fn exhaustive_available_preview_commits_or_capacity_rolls_back() {
    for a in Rune::ALL {
        for b in Rune::ALL {
            for c in Rune::ALL {
                for cursor in 0..3 {
                    for mana in [
                        0., 2.999, 3., 4., 6.999, 7., 8., 10., 14.999, 15., 24., 31., 100.,
                    ] {
                        let mut w = Wand {
                            cursor,
                            ..w([a, b, c], mana)
                        };
                        let before = w.clone();
                        let p = w.preview_available();
                        let actual = w.cast();
                        assert_eq!(actual, if p.count > 0 { Some(p) } else { None });
                        assert_eq!(w.mana, mana - p.cost);
                        assert_eq!(w.cursor, p.next_cursor);
                        assert_eq!(w.wait(), p.wait_after());
                        if p.count > 0 {
                            let mut q = before.clone();
                            assert!(q.cast_with_capacity(p.count - 1).is_none());
                            assert_eq!(q, before);
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn bounded_state_through_sustained_mana_starvation() {
    let mut w = w([Rune::Twin, Rune::Power, Rune::Bomb], 0.);
    for _ in 0..10000 {
        let p = w.preview_available();
        assert!(p.reads <= MAX_READS);
        w.cast();
        w.tick(1. / 30.);
        assert!(w.mana >= 0. && w.mana <= w.maximum);
    }
}
#[test]
#[ignore = "Run alone: fixed-array interpreter CPU microbenchmark, not frame/FPS"]
fn interpreter_cpu_benchmark62() {
    for (name, deck, mana, cursor) in [
        ("funded", [Rune::Twin, Rune::Power, Rune::Bomb], 100., 0),
        ("skip", [Rune::Power, Rune::Spark, Rune::Ember], 3., 0),
        (
            "early-discard",
            [Rune::Bomb, Rune::Twin, Rune::Focus],
            6.,
            0,
        ),
        ("no-wrap", [Rune::Spark, Rune::Ember, Rune::Power], 3., 2),
    ] {
        let w = Wand {
            cursor,
            ..w(deck, mana)
        };
        let mut samples = Vec::new();
        for i in 0..220 {
            let t = std::time::Instant::now();
            for _ in 0..1000 {
                std::hint::black_box(std::hint::black_box(&w).preview_available());
            }
            let ns = t.elapsed().as_nanos() as f64 / 1000.;
            if i >= 20 {
                samples.push(ns);
            }
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "WAND62_CPU scene={name} batch=1000 samples=200 per_plan_ns_p50={:.3} p95={:.3} p99={:.3} reads={} plan_bytes={}",
            samples[99],
            samples[189],
            samples[197],
            w.preview_available().reads,
            std::mem::size_of::<Cast>()
        );
    }
}
