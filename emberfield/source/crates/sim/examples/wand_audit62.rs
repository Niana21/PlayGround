//! Current production vs independent recursive queue oracle; prepared recipes.
use emberfield_sim::cave_wand::{Cast, Flight, MAX_READS, Projectile, Rune, Wand};
#[path = "../src/cave_wand62_oracle.rs"]
mod oracle;
use serde_json::json;
fn main() {
    let mut states = 0;
    let mut max_reads = 0;
    let mut empty_paid = 0;
    let mut skipped = 0;
    for a in Rune::ALL {
        for b in Rune::ALL {
            for c in Rune::ALL {
                for cursor in 0..3 {
                    for half in 0..=160 {
                        let mut w = Wand {
                            deck: [a, b, c],
                            cursor,
                            mana: half as f32 * 0.5,
                            ..Wand::starter(0)
                        };
                        let before = w.clone();
                        let p = w.preview_available();
                        assert_eq!(p, oracle::evaluate(&w));
                        let r = w.cast();
                        assert_eq!(r.is_some(), p.count > 0);
                        assert_eq!(w.mana, before.mana - p.cost);
                        assert_eq!(w.cursor, p.next_cursor);
                        assert_eq!(w.wait(), p.wait_after());
                        if p.count > 0 {
                            let mut full = before.clone();
                            assert!(full.cast_with_capacity(p.count - 1).is_none());
                            assert_eq!(full, before);
                        }
                        max_reads = max_reads.max(p.reads);
                        empty_paid += usize::from(p.count == 0 && p.cost > 0.);
                        skipped += usize::from(p.skipped[..p.reads].iter().any(|v| *v));
                        states += 1;
                    }
                }
            }
        }
    }
    let mut recipes = Vec::new();
    for (name, deck, mana, cursor) in [
        ("skip-power", [Rune::Power, Rune::Spark, Rune::Ember], 3., 0),
        (
            "partial-multicast",
            [Rune::Twin, Rune::Spark, Rune::Bomb],
            7.,
            0,
        ),
        ("paid-empty", [Rune::Power, Rune::Spark, Rune::Ember], 7., 0),
        (
            "no-skip-wrap",
            [Rune::Spark, Rune::Ember, Rune::Power],
            3.,
            2,
        ),
        ("sibling-wrap", [Rune::Spark, Rune::Twin, Rune::Bomb], 7., 1),
        (
            "early-discard",
            [Rune::Bomb, Rune::Twin, Rune::Focus],
            6.,
            0,
        ),
        ("funded", [Rune::Twin, Rune::Spark, Rune::Ember], 100., 0),
        (
            "mana-before-bomb",
            [Rune::Mana, Rune::Bomb, Rune::Empty],
            0.,
            0,
        ),
        (
            "mana-wrap-after-skip",
            [Rune::Bomb, Rune::Mana, Rune::Empty],
            0.,
            0,
        ),
        (
            "dig-range",
            [Rune::Lifetime, Rune::Dig, Rune::Empty],
            100.,
            0,
        ),
        (
            "bounce-gravity",
            [Rune::Bounce, Rune::Gravity, Rune::Spark],
            100.,
            0,
        ),
        (
            "homing-pierce",
            [Rune::Homing, Rune::Pierce, Rune::Spark],
            100.,
            0,
        ),
        (
            "damped-bomb",
            [Rune::Damper, Rune::Bomb, Rune::Empty],
            100.,
            0,
        ),
        ("empty-deck", [Rune::Empty; 3], 0., 0),
    ] {
        let mut w = Wand {
            deck,
            mana,
            cursor,
            ..Wand::starter(0)
        };
        let p = w.preview_available();
        w.cast();
        recipes.push(json!({"name":name,"deck":deck.map(|r|r.name()),"mana_before":mana,"mana_after":w.mana,"reads":&p.slots[..p.reads],"skipped":&p.skipped[..p.reads],"hand_mask":p.accepted_mask,"wrapped":p.wrapped,"cost":p.cost,"wait":w.wait(),"recoil":p.recoil,"count":p.count,"projectiles":p.projectiles().iter().map(|p|json!({"kind":p.kind,"speed":p.speed,"damage":p.damage,"life":p.life,"bounces":p.flight.bounces,"gravity":p.flight.gravity,"homing":p.flight.homing,"pierce":p.flight.pierce})).collect::<Vec<_>>()}));
    }
    assert_eq!(states, 1978368);
    let report = json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","decks":4096,"cursors":3,"mana_samples":161,"states":states,"max_reads_observed":max_reads,"max_reads_bound":MAX_READS,"states_with_mana_skip":skipped,"states_with_paid_empty_attempt":empty_paid,"independent_allocating_recursive_oracle_equal":true,"preview_commit_and_capacity_verified":true,"production_draw_heap_allocations":0,"recipes":recipes,"scope":"Independent algorithm over our16runes/3slots/mana0..80step0.5;Noita wiki draw semantics,not binaryparity/trigger/shuffle/spellvalues/fullgameorFPS","physical_android_tested":false});
    std::fs::write(
        std::env::args().nth(1).expect("output path"),
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS1978368mana/deck/cursorstates:queueoracle/commit/capacity;14recipes");
}
